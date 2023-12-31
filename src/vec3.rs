use std::fmt;
use std::ops::{Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub};

struct Vec3 {
    e: [f64; 3],
}

// Create an alias for Vec3
type Point3 = Vec3;

impl Vec3 {
    // Default constructor
    fn new() -> Vec3 {
        Vec3 { e: [0.0, 0.0, 0.0] }
    }

    // Parameterized constructor
    fn with_values(e0: f64, e1: f64, e2: f64) -> Vec3 {
        Vec3 { e: [e0, e1, e2] }
    }

    fn x(&self) -> f64 { self.e[0] }

    fn y(&self) -> f64 { self.e[1] }

    fn z(&self) -> f64 { self.e[2] }

    fn len(&self) -> f64 {
        self.len_squared().sqrt()
    }

    fn len_squared(&self) -> f64 {
        self.e[0] * self.e[0] + self.e[1] * self.e[1] + self.e[2] * self.e[2]
    }

    #[inline]
    fn dot(&self, v: &Vec3) -> f64 {
        self.e[0] * v.e[0] + self.e[1] * v.e[1] + self.e[2] * v.e[2]
    }

    #[inline]
    fn cross(&self, v: &Vec3) -> Vec3 {
        Vec3 {
            e: [
                self.e[1] * v.e[2] - self.e[2] * v.e[1],
                self.e[2] * v.e[0] - self.e[0] * v.e[2],
                self.e[0] * v.e[1] - self.e[1] * v.e[0]
            ]
        }
    }
    
    #[inline]
    fn unit(&self) -> Vec3 {
        self / self.len()
    }
}

impl Neg for Vec3 {
    type Output = Vec3;

    fn neg(self) -> Vec3 {
        Vec3 {
            e: [-self.e[0], -self.e[1], -self.e[2]],
        }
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
        // self.e[0] /= t;
        // self.e[1] /= t;
        // self.e[2] /= t;
    }
}


impl fmt::Display for Vec3 {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.e[0], self.e[1], self.e[2])
    }
}

impl Add for Vec3 {
    type Output = Vec3;

    #[inline]
    fn add(self, v: Vec3) -> Vec3 {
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
    type Output = Vec3;
    #[inline]
    fn sub(self, v: Vec3) -> Vec3 {
        Vec3 {
            e: [
                self.e[0] - v.e[0],
                self.e[1] - v.e[1],
                self.e[2] - v.e[2],
            ],
        }
    }
}


impl Mul for Vec3 {
    type Output = Vec3;

    #[inline]
    fn mul(self, v: Vec3) -> Vec3 {
        Vec3 {
            e: [
                self.e[0] * v.e[0],
                self.e[1] * v.e[1],
                self.e[2] * v.e[2],
            ],
        }
    }
}

impl Mul<f64> for Vec3 {
    type Output = Vec3;

    #[inline]
    fn mul(self, t: f64) -> Vec3 {
        Vec3 {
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
    type Output = Vec3;

    #[inline]
    fn div(self, t: f64) -> Vec3 {
        self * (1.0 / t)
        // Vec3 {
        //     e: [self.e[0] / t,
        //         self.e[1] / t,
        //         self.e[2] / t]
        // }
    }
}