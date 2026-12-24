use std::{fmt, ops};

#[derive(Default, PartialEq, Debug, Copy, Clone)]
pub struct Complex {
    pub x: f64,
    pub y: f64,
}

impl Complex {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub const fn new_re(x: f64) -> Self {
        Self::new(x, 0.0)
    }

    pub const fn new_im(y: f64) -> Self {
        Self::new(0.0, y)
    }

    pub fn new_polar(r: f64, theta: f64) -> Self {
        Self::new(f64::cos(theta), f64::sin(theta)) * r
    }

    pub const fn zero() -> Self {
        Self::new(0.0, 0.0)
    }

    pub const fn re(&self) -> f64 {
        self.x
    }

    pub const fn im(&self) -> f64 {
        self.y
    }

    pub const fn conjugate(self) -> Self {
        Self::new(self.x, -self.y)
    }

    pub const fn is_nan(&self) -> bool {
        self.x.is_nan() || self.y.is_nan()
    }

    pub const fn is_infinite(&self) -> bool {
        self.x.is_infinite() || self.y.is_infinite()
    }

    pub const fn is_finite(&self) -> bool {
        self.x.is_finite() || self.y.is_finite()
    }

    pub const fn is_zero(&self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }

    pub const fn square_distance(self, z: Self) -> f64 {
        (self.x - z.x) * (self.x - z.x) + (self.y - z.y) * (self.y - z.y)
    }

    pub fn distance(self, z: Self) -> f64 {
        f64::sqrt(Self::square_distance(self, z))
    }
    
    pub const fn square_magnitude(&self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    pub fn magnitude(&self) -> f64 {
        f64::sqrt(self.square_magnitude())
    }

    pub fn arg(&self) -> f64 {
        if self.x == 0.0 && self.y == 0.0 {
            return 0.0;
        }

        f64::atan2(self.y, self.x)
    }

    pub fn exp(self) -> Self {
        Self::new_polar(f64::exp(self.x), self.y)
    }

    pub fn log(self) -> Self {
        Self::new(f64::ln(self.magnitude()), self.arg())
    }

    pub fn pow(self, exponent: Self) -> Self {
        if self == Self::new(0.0, 0.0) && exponent.x > 0.0 { return Self::new(0.0, 0.0); }
        Self::exp(exponent * Self::log(self))
    }

    pub fn sqrt(self) -> Self {
        Self::pow(self, Complex::new_re(1.0) / Complex::new_re(2.0))
    }

    pub fn cbrt(self) -> Self {
        Self::pow(self, Complex::new_re(1.0) / Complex::new_re(3.0))
    }

    pub fn cos(self) -> Self {
        (Self::exp(self * Self::new_im(1.0)) + Self::exp(self * Self::new_im(-1.0))) / Self::new_re(2.0)
    }

    pub fn sin(self) -> Self {
        (Self::exp(self * Self::new_im(1.0)) - Self::exp(self * Self::new_im(-1.0))) / Self::new_im(2.0)
    }

    pub fn tan(self) -> Self {
        Self::sin(self) / Self::cos(self)
    }

    pub fn sec(self) -> Self {
        Self::from(1.0) / Self::cos(self)
    }

    pub fn csc(self) -> Self {
        Self::from(1.0) / Self::sin(self)
    }

    pub fn cot(self) -> Self {
        Self::cos(self) / Self::sin(self)
    }

    pub fn acos(self) -> Self {
        Self::log(self + Self::sqrt(self * self - Self::new_re(1.0))) / Self::new_im(1.0)
    }

    pub fn asin(self) -> Self {
        Self::log(Self::new_im(1.0) * self + Self::sqrt(Self::new_re(1.0) - self * self)) / Self::new_im(1.0)
    }

    pub fn atan(self) -> Self {
        Self::log((Self::new_re(1.0) + Self::new_im(1.0) * self) / (Self::new_re(1.0) - Self::new_im(1.0) * self)) / Self::new_im(2.0)
    }

    pub fn asec(self) -> Self {
        Self::acos(Self::new_re(1.0) / self)
    }

    pub fn acsc(self) -> Self {
        Self::asin(Self::new_re(1.0) / self)
    }

    pub fn acot(self) -> Self {
        Self::atan(Self::new_re(1.0) / self)
    }

    pub fn cosh(self) -> Self {
        (Self::exp(self) + Self::exp(-self)) / Self::new_re(2.0)
    }

    pub fn sinh(self) -> Self {
        (Self::exp(self) - Self::exp(-self)) / Self::new_re(2.0)
    }

    pub fn tanh(self) -> Self {
        Self::sinh(self) / Self::cosh(self)
    }

    pub fn sech(self) -> Self {
        Self::new_re(1.0) / Self::cosh(self)
    }

    pub fn csch(self) -> Self {
        Self::new_re(1.0) / Self::sinh(self)
    }

    pub fn coth(self) -> Self {
        Self::cosh(self) / Self::sinh(self)
    }

    pub fn acosh(self) -> Self {
        Self::log(self + Self::sqrt(self * self - Self::new_re(1.0)))
    }

    pub fn asinh(self) -> Self {
        Self::log(self + Self::sqrt(self * self + Self::new_re(1.0)))
    }

    pub fn atanh(self) -> Self {
        Self::log((Self::new_re(1.0) + self) / (Self::new_re(1.0) - self)) / Self::new_re(2.0)
    }

    pub fn asech(self) -> Self {
        Self::acosh(Self::new_re(1.0) / self)
    }

    pub fn acsch(self) -> Self {
        Self::asinh(Self::new_re(1.0) / self)
    }

    pub fn acoth(self) -> Self {
        Self::atanh(Self::new_re(1.0) / self)
    }
}

impl fmt::Display for Complex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.y >= 0.0 {
            write!(f, "{:.3} + {:.3}i", self.x, self.y.abs())
        } else {
            write!(f, "{:.3} - {:.3}i", self.x, self.y.abs())
        }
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
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }

        Self {
            x: self.x * other.x - self.y * other.y,
            y: self.x * other.y + self.y * other.x,
        }
    }
}

impl ops::MulAssign<Complex> for Complex {
    fn mul_assign(&mut self, other: Self) {
        if other.is_zero() {
            *self = Self::zero();
        }

        *self = Self {
            x: self.x * other.x - self.y * other.y,
            y: self.x * other.y + self.y * other.x,
        }
    }
}

impl ops::Div<Complex> for Complex {
    type Output = Self;
    fn div(self, other: Self) -> Self::Output {
        if self.is_infinite() || other.is_infinite() {
            return Self::zero();
        }

        let denominator = other.square_magnitude();
        Self {
            x: (self.x * other.x + self.y * other.y) / denominator,
            y: (self.y * other.x - self.x * other.y) / denominator,
        }
    }
}

impl ops::DivAssign<Complex> for Complex {
    fn div_assign(&mut self, other: Self) {
        if other.is_infinite() {
            *self = Self::zero();
        }

        let denominator = other.square_magnitude();
        *self = Self {
            x: (self.x * other.x + self.y * other.y) / denominator,
            y: (self.y * other.x - self.x * other.y) / denominator,
        }
    }
}

impl ops::Mul<f64> for Complex {
    type Output = Self;
    fn mul(self, other: f64) -> Self::Output {
        if self.is_zero() || other == 0.0 {
            return Self::zero();
        }

        Self {
            x: self.x * other,
            y: self.y * other,
        }
    }
}

impl ops::MulAssign<f64> for Complex {
    fn mul_assign(&mut self, other: f64) {
        if other == 0.0 {
            *self = Self::zero();
        }

        *self = Self {
            x: self.x * other,
            y: self.y * other,
        }
    }
}

impl ops::Div<f64> for Complex {
    type Output = Self;
    fn div(self, other: f64) -> Self::Output {
        if self.is_infinite() || other.is_infinite() {
            return Self::zero();
        }

        Self {
            x: self.x / other,
            y: self.y / other,
        }
    }
}

impl ops::DivAssign<f64> for Complex {
    fn div_assign(&mut self, other: f64) {
        if other.is_infinite() {
            *self = Self::zero();
        }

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
    use std::f64::consts;

    fn assert_float_eq(x: f64, y: f64) {
        assert!((x - y).abs() < f64::EPSILON);
    }

    fn assert_complex_eq(z: Complex, w: Complex) {
        assert!((z.x - w.x).abs() < 5.0 * f64::EPSILON);
        assert!((z.y - w.y).abs() < 5.0 * f64::EPSILON);
    }

    #[test]
    fn conjugate() {
        let z = Complex::new(4.0, 2.0);
        assert_eq!(z.conjugate(), Complex::new(4.0, -2.0));
        let w = Complex::new(1.0, 18.0);
        assert_eq!(w.conjugate(), Complex::new(1.0, -18.0));
        assert_eq!(Complex::zero().conjugate(), Complex::zero());
    }

    #[test]
    fn infinity() {
        let z = Complex::new(4.0, 2.0);
        assert!(!z.is_nan());
        assert!(!z.is_infinite());
        assert!(z.is_finite());
        let w = Complex::new(f64::INFINITY, f64::INFINITY);
        assert!(!w.is_nan());
        assert!(w.is_infinite());
        assert!(!w.is_finite());
        let s = Complex::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
        assert!(!s.is_nan());
        assert!(s.is_infinite());
        assert!(!s.is_finite());
        let r = Complex::new(f64::NAN, f64::NAN);
        assert!(r.is_nan());
        assert!(!r.is_infinite());
        assert!(!r.is_finite());
    }

    #[test]
    fn new() {
        let z = Complex::new(4.0, 2.0);
        assert_eq!(z, Complex { x: 4.0, y: 2.0 });
        assert_eq!(z.re(), 4.0);
        assert_eq!(z.im(), 2.0);
        let w = Complex::new_re(-7.0);
        assert_eq!(w, Complex { x: -7.0, y: 0.0 });
        assert_eq!(w.re(), -7.0);
        assert_eq!(w.im(), 0.0);
        let s = Complex::new_im(6.0);
        assert_eq!(s, Complex { x: 0.0, y: 6.0 });
        assert_eq!(s.re(), 0.0);
        assert_eq!(s.im(), 6.0);
        let r = Complex::zero();
        assert_eq!(r, Complex { x: 0.0, y: 0.0 });
        assert_eq!(r.re(), 0.0);
        assert_eq!(r.im(), 0.0);
        let p = Complex::new_polar(f64::sqrt(8.0), consts::PI / 4.0);
        assert_complex_eq(p, Complex { x: 2.0, y: 2.0 });
    }

    #[test]
    fn magnitude_and_arg() {
        let z = Complex::new(3.0, 4.0);
        assert_eq!(z.square_magnitude(), 25.0);
        assert_float_eq(z.magnitude(), 5.0);
        let w = Complex::new(-3.0, 4.0);
        assert_eq!(w.square_magnitude(), 25.0);
        assert_float_eq(w.magnitude(), 5.0);
        let s = Complex::new(-6.0, 2.0);
        assert_eq!(s.square_magnitude(), 40.0);
        let r = Complex::new(9.0, -3.0);
        assert_eq!(r.square_magnitude(), 90.0);
        let t = Complex::new_re(1.0);
        assert_eq!(t.arg(), 0.0);
        let q = Complex::new_im(1.0);
        assert_eq!(q.arg(), consts::PI / 2.0);
        let c = Complex::new_re(-1.0);
        assert_eq!(c.arg(), consts::PI);
        let p = Complex::new_im(-1.0);
        assert_eq!(p.arg(), -consts::PI / 2.0);
        let a = Complex::new(1.0, -1.0);
        assert_eq!(a.arg(), -consts::PI / 4.0);
        let b = Complex::new(1.0, 1.0);
        assert_eq!(b.arg(), consts::PI / 4.0);
    }

    #[test]
    fn exponents_and_logs() {
        let z = Complex::new(3.0, 4.0);
        assert_complex_eq(Complex::exp(z), Complex::new(-13.128783081462158, -15.200784463067954));
        let w = Complex::new(-6.0, -1.0);
        assert_complex_eq(Complex::exp(w), Complex::new(0.001339275516728504, -0.0020857980351941577));
        let s = Complex::new_re(-1.0);
        assert_eq!(Complex::log(s), Complex::new_im(consts::PI));
        let r = Complex::new(7.0, -9.0);
        assert_eq!(Complex::log(r), Complex::new(2.433767225227791, -0.9097531579442097));
    }
}
