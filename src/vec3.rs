use std::fmt;
use std::ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub};

#[derive(Clone, Copy, Debug)]
pub struct Vec3 {
    e: [f64; 3],
}

impl Vec3 {
    // Default constructor
    pub fn new() -> Self {
        Self { e: [0.0, 0.0, 0.0] }
    }

    // Parameterized constructor
    pub fn with_values(e0: f64, e1: f64, e2: f64) -> Self {
        Self { e: [e0, e1, e2] }
    }

    pub fn x(&self) -> f64 { self.e[0] }

    pub fn y(&self) -> f64 { self.e[1] }

    pub fn z(&self) -> f64 { self.e[2] }

    pub fn len(&self) -> f64 {
        self.len_squared().sqrt()
    }

    pub fn len_squared(&self) -> f64 {
        self.e[0].powi(2) + self.e[1].powi(2) + self.e[2].powi(2)
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            e: [-self.e[0], -self.e[1], -self.e[2]],
        }
    }
}

impl Add for Vec3 {
    type Output = Self;

    #[inline]
    fn add(self, v: Self) -> Self::Output {
        Vec3 {
            e: [
                self.e[0] + v.e[0],
                self.e[1] + v.e[1],
                self.e[2] + v.e[2],
            ],
        }
    }
}


impl Sub for Vec3 {
    type Output = Self;
    #[inline]
    fn sub(self, v: Self) -> Self::Output {
        Self {
            e: [
                self.e[0] - v.e[0],
                self.e[1] - v.e[1],
                self.e[2] - v.e[2],
            ],
        }
    }
}


impl Mul for Vec3 {
    type Output = Self;

    #[inline]
    fn mul(self, v: Self) -> Self::Output {
        Self {
            e: [
                self.e[0] * v.e[0],
                self.e[1] * v.e[1],
                self.e[2] * v.e[2],
            ],
        }
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;

    #[inline]
    fn mul(self, t: f64) -> Self::Output {
        Self {
            e: [t * self.e[0], t * self.e[1], t * self.e[2]],
        }
    }
}

impl Mul<Vec3> for f64 {
    type Output = Vec3;

    #[inline]
    fn mul(self, v: Vec3) -> Vec3 {
        Vec3 {
            e: [self * v.e[0], self * v.e[1], self * v.e[2]],
        }
    }
}

impl Div<f64> for Vec3 {
    type Output = Self;

    #[inline]
    fn div(self, t: f64) -> Self::Output {
        self * (1.0 / t)
    }
}

impl AddAssign<&Vec3> for Vec3 {
    fn add_assign(&mut self, v: &Vec3) {
        self.e[0] += v.e[0];
        self.e[1] += v.e[1];
        self.e[2] += v.e[2];
    }
}

impl MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, t: f64) {
        self.e[0] *= t;
        self.e[1] *= t;
        self.e[2] *= t;
    }
}

impl DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, t: f64) {
        *self *= 1.0 / t;
    }
}

impl Index<usize> for Vec3 {
    type Output = f64;

    fn index(&self, index: usize) -> &Self::Output {
        &self.e[index]
    }
}

impl IndexMut<usize> for Vec3 {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.e[index]
    }
}


impl fmt::Display for Vec3 {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.e[0], self.e[1], self.e[2])
    }
}


#[inline]
pub fn dot(u: &Vec3, v: &Vec3) -> f64 {
    u.e[0] * v.e[0] + u.e[1] * v.e[1] + u.e[2] * v.e[2]
}

#[inline]
pub fn cross(u: &Vec3, v: &Vec3) -> Vec3 {
    Vec3 {
        e: [
            u.e[1] * v.e[2] - u.e[2] * v.e[1],
            u.e[2] * v.e[0] - u.e[0] * v.e[2],
            u.e[0] * v.e[1] - u.e[1] * v.e[0],
        ]
    }
}

#[inline]
pub fn unit_vector(v: &Vec3) -> Vec3 {
    let len = v.len();
    *v / len
}




