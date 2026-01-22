use rand::Rng;
use std::cell::RefCell;

use std::ops::*;
use std::cmp::*;
use std::fmt;

thread_local! {
    static RNG: RefCell<rand::rngs::ThreadRng> =
    RefCell::new(rand::rng());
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
        if self.is_negative() || other.is_negative() {
            unimplemented!("No negative adds yet.");
        }

        let mut smaller = self;
        let mut bigger = other;

        if smaller > bigger {
            std::mem::swap(&mut smaller, &mut bigger);
        }

        let d = bigger.exponent() - smaller.exponent();

        let denom = 10u128.pow(d as u32);
        let numer = smaller.mantissa() as u128;

        let mut mantissa = bigger.mantissa();
        mantissa += (numer / denom) as u16;

        let r_numer = numer % denom;
        if RNG.take().random_range(0..denom) < r_numer {
            mantissa += 1;
        }

        let mut exponent = bigger.exponent();

        while mantissa > 999 {
            exponent += 1;
            mantissa /= 10;
        }

        Self::from_parts(0, exponent, mantissa)
    }
}

impl AddAssign for DumbNum {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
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
        for i in (1..(digits.len() - 2)).rev().step_by(3) {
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
