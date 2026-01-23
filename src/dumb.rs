use rand::Rng;
use std::cell::RefCell;

use std::cmp::*;
use std::fmt;
use std::ops::*;

thread_local! {
    static RNG: RefCell<rand::rngs::ThreadRng> = RefCell::new(rand::rng());
}

#[derive(Clone, Copy)]
pub struct DumbNum(u16);

impl DumbNum {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);
    pub const INFINITY: Self = Self::from_parts(0, 0, 1000);

    const fn from_parts(sign: u16, exponent: u16, mantissa: u16) -> Self {
        Self((sign << 15) | (exponent << 10) | mantissa)
    }

    pub fn sign(self) -> u16 {
        self.0 >> 15
    }

    pub fn exponent(self) -> u16 {
        (self.0 >> 10) & 0b11111
    }

    pub fn mantissa(self) -> u16 {
        self.0 & 0b1111111111
    }

    pub fn is_negative(self) -> bool {
        self.sign() == 1
    }

    pub fn is_infinity(self) -> bool {
        self.mantissa() > 999
    }

    pub fn val(self) -> i128 {
        let sign = if self.is_negative() { -1 } else { 1 };
        sign * (self.mantissa() as i128) * 10i128.pow(self.exponent() as u32)
    }

    pub fn abs(self) -> DumbNum {
        Self(self.0 & !(1 << 15))
    }

    fn rand(self) -> i128 {
        let sign: i128 = if self.is_negative() { -1 } else { 1 };
        let mantissa = self.mantissa() as i128;
        let exponent = self.exponent() as u32;

        if exponent == 0 {
            sign * mantissa
        } else {
            let span = 10i128.pow(exponent);
            sign * mantissa * span + RNG.take().random_range(0..span)
        }
    }
}

impl PartialEq for DumbNum {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0 && self.mantissa() == 0
    }
}

impl PartialOrd for DumbNum {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        // todo: handle -0 and Infinity
        let result = match (self.is_negative(), other.is_negative()) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (true, true) => other.0.cmp(&self.0),
            (false, false) => self.0.cmp(&other.0),
        };

        if result == Ordering::Equal && self.mantissa() > 0 {
            None
        } else {
            Some(result)
        }
    }
}

impl Add for DumbNum {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::from(self.rand() + other.rand())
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
        Self::from(self.rand() - other.rand())
    }
}

impl SubAssign for DumbNum {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl Mul for DumbNum {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self::from(self.rand() * other.rand())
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
        Self::from(self.rand() / other.rand())
    }
}

impl DivAssign for DumbNum {
    fn div_assign(&mut self, other: Self) {
        *self = *self / other;
    }
}

impl Neg for DumbNum {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self(self.0 ^ (1 << 15))
    }
}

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
        let mut exponent = 0;
        let mut mantissa = value.abs();

        while mantissa > 999 {
            mantissa /= 10;
            exponent += 1;
        }

        Self::from_parts(sign, exponent, mantissa as u16)
    }
}

impl fmt::Display for DumbNum {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.is_negative() { "-" } else { "" };
        let exponent = self.exponent();
        let mantissa = self.mantissa();

        // comma insertion could be better
        let mut digits = format!("{mantissa}{}", "0".repeat(exponent as usize));
        let max_index = digits.len().max(2) - 2;
        for i in (1..max_index).rev().step_by(3) {
            digits.insert(i, ',');
        }
        write!(f, "{sign}{}", digits)
    }
}

impl fmt::Debug for DumbNum {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = self.sign();
        let exponent = self.exponent();
        let mantissa = self.mantissa();
        write!(f, "{sign:01b}|{exponent:05b}|{mantissa:010b}")
    }
}
