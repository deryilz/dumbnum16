use rand::{Rng, rng, rngs::ThreadRng};
use std::cell::RefCell;

use std::cmp::*;
use std::fmt;
use std::ops::*;

// rand shared by all instances
thread_local! {
    static RNG: RefCell<ThreadRng> = RefCell::new(rng());
}

// precompute table of pow10s
const POW10: [i128; 32] = const {
    let mut arr = [1i128; 32];
    let mut i = 1;
    while i < 32 {
        arr[i] = arr[i - 1] * 10;
        i += 1;
    }
    arr
};

#[derive(Clone, Copy)]
pub struct DumbNum(u16);

impl DumbNum {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);

    pub const INFINITY: Self = Self::from_parts(0, 31, 1000);
    pub const NEG_INFINITY: Self = Self::from_parts(1, 31, 1000);

    pub const NAN: Self = Self(!0);

    const fn from_parts(sign: u16, exponent: u16, mantissa: u16) -> Self {
        Self((sign << 15) | (exponent << 10) | mantissa)
    }

    fn sign(self) -> u16 {
        self.0 >> 15
    }

    fn exponent(self) -> u16 {
        (self.0 >> 10) & 0b11111
    }

    fn mantissa(self) -> u16 {
        self.0 & 0b1111111111
    }

    pub fn is_negative(self) -> bool {
        self.sign() == 1 && !self.is_nan()
    }

    pub fn is_normal(self) -> bool {
        self.mantissa() < 1000
    }

    pub fn is_infinite(self) -> bool {
        self.abs().0 == Self::INFINITY.0
    }

    pub fn is_nan(self) -> bool {
        !self.is_normal() && !self.is_infinite()
    }

    pub fn abs(self) -> DumbNum {
        Self(self.0 & !(1 << 15))
    }

    pub fn val(self) -> Option<i128> {
        if !self.is_normal() {
            return None;
        }

        let sign = if self.is_negative() { -1 } else { 1 };
        let exponent = self.exponent() as usize;
        let mantissa = self.mantissa() as i128;
        Some(sign * mantissa * POW10[exponent])
    }

    pub fn to_bits(self) -> u16 {
        self.0
    }
}

// for 8-bit unsigned integers, a cast is enough
impl From<u8> for DumbNum {
    fn from(value: u8) -> Self {
        Self(value as u16)
    }
}

impl From<i32> for DumbNum {
    fn from(value: i32) -> Self {
        Self::from(value as i128)
    }
}

impl From<i128> for DumbNum {
    fn from(value: i128) -> Self {
        let sign = if value < 0 { 1 } else { 0 };
        let value = value.abs();

        if value < 1000 {
            return Self::from_parts(sign, 0, value as u16);
        }

        let exponent = (value.ilog10() - 2) as u16;
        if exponent > 31 {
            return if sign == 0 {
                Self::INFINITY
            } else {
                Self::NEG_INFINITY
            };
        }

        let pow = POW10[exponent as usize];
        let mantissa = (value / pow) as u16;

        if RNG.take().random_range(0..pow) < value % pow {
            if mantissa < 999 {
                Self::from_parts(sign, exponent, mantissa + 1)
            } else if exponent < 31 {
                Self::from_parts(sign, exponent + 1, 100)
            } else if sign == 0 {
                Self::INFINITY
            } else {
                Self::NEG_INFINITY
            }
        } else {
            Self::from_parts(sign, exponent, mantissa)
        }
    }
}

impl PartialEq for DumbNum {
    fn eq(&self, other: &Self) -> bool {
        if self.is_nan() || other.is_nan() {
            return false;
        }

        // -0 == 0
        if self.mantissa() == 0 && other.mantissa() == 0 {
            return true;
        }

        self.0 == other.0
    }
}

impl PartialOrd for DumbNum {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self.is_nan() || other.is_nan() {
            return None;
        }

        // -0 == 0
        if self.mantissa() == 0 && other.mantissa() == 0 {
            return Some(Ordering::Equal);
        }

        Some(match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => other.0.cmp(&self.0),
            (false, false) => self.0.cmp(&other.0),
        })
    }
}

impl Neg for DumbNum {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self(self.0 ^ (1 << 15))
    }
}

impl Add for DumbNum {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return Self::NAN;
        }

        match (self.val(), other.val()) {
            (Some(v1), Some(v2)) => Self::from(v1 + v2),
            (Some(_), None) => other,
            (None, Some(_)) => self,
            (None, None) if self.0 == other.0 => self,
            (None, None) => Self::NAN
        }
    }
}

impl AddAssign for DumbNum {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl Sub for DumbNum {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        self + -other
    }
}

impl SubAssign for DumbNum {
    fn sub_assign(&mut self, other: Self) {
        *self = *self + -other;
    }
}

impl Mul for DumbNum {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return Self::NAN;
        }

        let abs = match (self.abs().val(), other.abs().val()) {
            (Some(v1), Some(v2)) => match v1.checked_mul(v2) {
                Some(val) => Self::from(val),
                None => Self::INFINITY,
            },
            (Some(0), None) => Self::NAN,
            (None, Some(0)) => Self::NAN,
            _ => Self::INFINITY,
        };

        if self.is_negative() != other.is_negative() {
            -abs
        } else {
            abs
        }
    }
}

impl MulAssign for DumbNum {
    fn mul_assign(&mut self, other: Self) {
        *self = *self * other;
    }
}

impl Div for DumbNum {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        if self.is_nan() || other.is_nan() {
            return Self::NAN;
        }

        let abs = match (self.abs().val(), other.abs().val()) {
            (Some(0), Some(0)) => Self::NAN,
            (Some(_), Some(0)) => Self::INFINITY,
            (Some(v1), Some(v2)) => Self::from(v1 / v2),
            (Some(_), None) => Self::INFINITY,
            (None, Some(_)) => Self::INFINITY,
            (None, None) => Self::NAN,
        };

        if self.is_negative() != other.is_negative() {
            -abs
        } else {
            abs
        }
    }
}

impl DivAssign for DumbNum {
    fn div_assign(&mut self, other: Self) {
        *self = *self / other;
    }
}

impl fmt::Display for DumbNum {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.is_negative() { "-" } else { "" };
        let exponent = self.exponent();
        let mantissa = self.mantissa();

        if self.is_nan() {
            return write!(f, "NaN");
        }

        if self.is_infinite() {
            return write!(f, "{sign}Infinity");
        }

        let zeroes = "0".repeat(exponent as usize);
        write!(f, "{sign}{mantissa}{zeroes}")
    }
}

impl fmt::Debug for DumbNum {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self)
    }
}
