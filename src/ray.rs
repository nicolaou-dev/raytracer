use crate::color::Color;
use crate::point3::Point3;
use crate::vec3::{dot, unit_vector, Vec3};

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


    pub fn color(&self) -> Color {
        let t = hit_sphere(Point3::with_values(0.0, 0.0, -1.0), 0.5, self);

        if t > 0.0 {
            let n = unit_vector(self.at(t) - Vec3::with_values(0.0, 0.0, -1.0));
            // Add 1 and times by 0.5 to adjust n's x,y,z from [-1, 1], to [0, 1].
            return 0.5 * Color::with_values(n.x() + 1.0, n.y() + 1.0, n.z() + 1.0);
        }

        let unit_direction = unit_vector(self.direction);
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * Color::with_values(1.0, 1.0, 1.0) + a * Color::with_values(0.5, 0.7, 1.0)
    }
}

pub fn hit_sphere(center: Point3, radius: f64, r: &Ray) -> f64 {
    let oc = r.origin - center;
    let a = r.direction.len_squared();
    let half_b = dot(&oc, &r.direction);
    let c = oc.len_squared() - radius.powi(2);
    let discriminant = half_b.powi(2) - a * c;

    if discriminant < 0.0 {
        -1.0
    } else {
        (-half_b - discriminant.sqrt()) / a
    }
}