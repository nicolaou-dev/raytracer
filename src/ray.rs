use crate::color::Color;
use crate::point3::Point3;
use crate::vec3::{unit_vector, Vec3};

pub struct Ray {
    orig: Point3,
    dir: Vec3,
    color: Color,
}

impl Ray {
    pub fn new(orig: Point3, dir: Vec3) -> Self {
        Self {
            orig,
            dir,
            color: Color::new(),
        }
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.orig + t * self.dir
    }

    pub fn origin(&self) -> Point3 {
        self.orig
    }

    pub fn direction(&self) -> Point3 {
        self.dir
    }

    pub fn color(&self) -> Color {
        let unit_direction = unit_vector(&self.direction());
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * Color::with_values(1.0, 1.0, 1.0) + a * Color::with_values(0.5, 0.7, 1.0)
    }
}