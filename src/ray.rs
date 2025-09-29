use crate::point3::Point3;
use crate::vec3::Vec3;

// A Ray in a 3D space, represented by an origin point and a direction vector
#[derive(Default)]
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

    // Returns a point along the ray at a given distance t
    pub fn at(&self, t: f64) -> Point3 {
        self.origin + t * self.direction
    }
}

