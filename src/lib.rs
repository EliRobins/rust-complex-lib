use std::{fmt, ops};

#[derive(Default, PartialEq, Debug, Copy, Clone)]
pub struct Complex {
    pub x: f64,
    pub y: f64,
}

#[allow(dead_code)]
impl Complex {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const fn new_re(x: f64) -> Self {
        Self::new(x, 0f64)
    }

    pub const fn new_im(y: f64) -> Self {
        Self::new(0f64, y)
    }

    pub const fn re(&self) -> f64 {
        self.x
    }

    pub const fn im(&self) -> f64 {
        self.y
    }

    pub const fn conjugate(&self) -> Self {
        Self::new(self.x, -self.y)
    }

    pub const fn square_distance(z: Self, w: Self) -> f64 {
        (z.x - w.x) * (z.x - w.x) + (z.y - w.y) * (z.y - w.y)
    }

    pub fn distance(z: Self, w: Self) -> f64 {
        f64::sqrt(Self::square_distance(z, w))
    }
    
    pub const fn square_magnitude(&self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    pub fn magnitude(&self) -> f64 {
        f64::sqrt(self.square_magnitude())
    }

    pub fn arg(&self) -> f64 {
        f64::atan2(self.y, self.x)
    }

    pub fn exp(z: Self) -> Self {
        Self::new(f64::cos(z.y), f64::sin(z.y)) * f64::exp(z.x)
    }

    pub fn log(z: Self) -> Self {
        Self::new(f64::ln(z.magnitude()), f64::atan2(z.y, z.x))
    }

    pub fn pow(base: Self, exponent: Self) -> Self {
        Self::exp(exponent * Self::log(base))
    }

    pub fn sqrt(z: Self) -> Self {
        Self::exp(Self::log(z) / Self::new_re(2f64))
    }

    pub fn cbrt(z: Self) -> Self {
        Self::exp(Self::log(z) / Self::new_re(3f64))
    }

    pub fn cos(z: Self) -> Self {
        (Self::exp(z * Self::new_im(1f64)) + Self::exp(z * Self::new_im(-1f64))) / Self::new_re(2f64)
    }

    pub fn sin(z: Self) -> Self {
        (Self::exp(z * Self::new_im(1f64)) - Self::exp(z * Self::new_im(-1f64))) / Self::new_im(2f64)
    }

    pub fn tan(z: Self) -> Self {
        Self::sin(z) / Self::cos(z)
    }

    pub fn sec(z: Self) -> Self {
        Self::from(1f64) / Self::cos(z)
    }

    pub fn csc(z: Self) -> Self {
        Self::from(1f64) / Self::sin(z)
    }

    pub fn cot(z: Self) -> Self {
        Self::cos(z) / Self::sin(z)
    }

    pub fn acos(z: Self) -> Self {
        Self::log(z + Self::sqrt(z * z - Self::new_re(1f64))) / Self::new_im(1f64)
    }

    pub fn asin(z: Self) -> Self {
        Self::log(Self::new_im(1f64) * z + Self::sqrt(Self::new_re(1f64) - z * z)) / Self::new_im(1f64)
    }

    pub fn atan(z: Self) -> Self {
        Self::log((Self::new_re(1f64) + Self::new_im(1f64) * z) / (Self::new_re(1f64) - Self::new_im(1f64) * z)) / Self::new_im(2f64)
    }

    pub fn asec(z: Self) -> Self {
        Self::acos(Self::new_re(1f64) / z)
    }

    pub fn acsc(z: Self) -> Self {
        Self::asin(Self::new_re(1f64) / z)
    }

    pub fn acot(z: Self) -> Self {
        Self::atan(Self::new_re(1f64) / z)
    }

    pub fn cosh(z: Self) -> Self {
        (Self::exp(z) + Self::exp(-z)) / Self::new_re(2f64)
    }

    pub fn sinh(z: Self) -> Self {
        (Self::exp(z) - Self::exp(-z)) / Self::new_re(2f64)
    }

    pub fn tanh(z: Self) -> Self {
        Self::sinh(z) / Self::cosh(z)
    }

    pub fn sech(z: Self) -> Self {
        Self::new_re(1f64) / Self::cosh(z)
    }

    pub fn csch(z: Self) -> Self {
        Self::new_re(1f64) / Self::sinh(z)
    }

    pub fn coth(z: Self) -> Self {
        Self::cosh(z) / Self::sinh(z)
    }

    pub fn acosh(z: Self) -> Self {
        Self::log(z + Self::sqrt(z * z - Self::new_re(1f64)))
    }

    pub fn asinh(z: Self) -> Self {
        Self::log(z + Self::sqrt(z * z + Self::new_re(1f64)))
    }

    pub fn atanh(z: Self) -> Self {
        Self::log((Self::new_re(1f64) + z) / (Self::new_re(1f64) + z)) / Self::new_re(2f64)
    }

    pub fn asech(z: Self) -> Self {
        Self::acosh(Self::new_re(1f64) / z)
    }

    pub fn acsch(z: Self) -> Self {
        Self::asinh(Self::new_re(1f64) / z)
    }

    pub fn acoth(z: Self) -> Self {
        Self::atanh(Self::new_re(1f64) / z)
    }
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.3} + {:.3}i", self.x, self.y)
    }
}

impl ops::Neg for Complex {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl ops::Add for Complex {
    type Output = Self;
    fn add(self, other: Self) -> Self::Output {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl ops::AddAssign for Complex {
    fn add_assign(&mut self, other: Self) {
        *self = Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl ops::Sub for Complex {
    type Output = Self;
    fn sub(self, other: Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl ops::SubAssign for Complex {
    fn sub_assign(&mut self, other: Self) {
        *self = Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl ops::Mul<Complex> for Complex {
    type Output = Self;
    fn mul(self, other: Self) -> Self::Output {
        Self {
            x: self.x * other.x - self.y * other.y,
            y: self.x * other.y + self.y * other.x,
        }
    }
}

impl ops::MulAssign<Complex> for Complex {
    fn mul_assign(&mut self, other: Self) {
        *self = Self {
            x: self.x * other.x - self.y * other.y,
            y: self.x * other.y + self.y * other.x,
        }
    }
}

impl ops::Div<Complex> for Complex {
    type Output = Self;
    fn div(self, other: Self) -> Self::Output {
        let denominator = other.square_magnitude();
        Self {
            x: (self.x * other.x + self.y * other.y) / denominator,
            y: (self.x * other.y - self.y * other.x) / denominator,
        }
    }
}

impl ops::DivAssign<Complex> for Complex {
    fn div_assign(&mut self, other: Self) {
        let denominator = other.square_magnitude();
        *self = Self {
            x: (self.x * other.x + self.y * other.y) / denominator,
            y: (self.x * other.y - self.y * other.x) / denominator,
        }
    }
}

impl ops::Mul<f64> for Complex {
    type Output = Self;
    fn mul(self, other: f64) -> Self::Output {
        Self {
            x: self.x * other,
            y: self.y * other,
        }
    }
}

impl ops::MulAssign<f64> for Complex {
    fn mul_assign(&mut self, other: f64) {
        *self = Self {
            x: self.x * other,
            y: self.y * other,
        }
    }
}

impl ops::Div<f64> for Complex {
    type Output = Self;
    fn div(self, other: f64) -> Self::Output {
        Self {
            x: self.x / other,
            y: self.y / other,
        }
    }
}

impl ops::DivAssign<f64> for Complex {
    fn div_assign(&mut self, other: f64) {
        *self = Self {
            x: self.x / other,
            y: self.y / other,
        }
    }
}

impl From<f64> for Complex {
    fn from(x: f64) -> Self {
        Self::new_re(x)
    }
}

impl From<(f64, f64)> for Complex {
    fn from((x, y): (f64, f64)) -> Self {
        Self::new(x, y)
    }
}

impl Into<(f64, f64)> for Complex {
    fn into(self) -> (f64, f64) {
        (self.x, self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conjugate() {
        let z = Complex::new(4f64, 2f64);
        assert_eq!(z.conjugate(), Complex::new(4f64, -2f64));
    }
}
