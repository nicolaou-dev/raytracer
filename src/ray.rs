use crate::color::Color;
use crate::hittable::{HitRecord, Hittable};
use crate::interval::Interval;
use crate::point3::Point3;
use crate::vec3::{unit_vector, Vec3};

pub struct Ray {
    pub origin: Point3,
    pub direction: Vec3,
}

impl Ray {
    pub fn new(origin: Point3, direction: Vec3) -> Self {
        Self {
            origin,
            direction,
        }
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.origin + t * self.direction
    }


    pub fn color(&self, world: &dyn Hittable) -> Color {
        let mut rec = HitRecord::new();
        if world.hit(self, Interval::new(0.0, f64::INFINITY), &mut rec) {
            return 0.5 * (rec.normal + Color::with_values(1.0, 1.0, 1.0));
        }
        let unit_direction = unit_vector(self.direction);
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * Color::with_values(1.0, 1.0, 1.0) + a * Color::with_values(0.5, 0.7, 1.0)
    }
}

