use crate::interval::Interval;
use crate::point3::Point3;
use crate::ray::Ray;
use crate::vec3::{dot, Vec3};

#[derive(Copy, Clone)]
pub struct HitRecord {
    pub p: Point3,
    pub t: f64,
    pub front_face: bool,
    pub normal: Vec3,
}

impl HitRecord {
    pub fn new() -> Self {
        Self {
            p: Point3::new(),
            normal: Vec3::new(),
            t: 0.0,
            front_face: false,
        }
    }

    pub fn set_face_normal(&mut self, r: &Ray, outward_normal: Vec3) {
        self.front_face = dot(&r.direction, &outward_normal) < 0.0;
        self.normal = if self.front_face { outward_normal } else { -outward_normal };
    }
}


pub trait Hittable {
    fn hit(&self, r: &Ray, t: Interval, rec: &mut HitRecord) -> bool;
}