use crate::hittable::{HitRecord, Hittable};
use crate::point3::Point3;
use crate::ray::Ray;
use crate::vec3::dot;

pub struct Sphere {
    center: Point3,
    radius: f64,
}

impl Sphere {
    pub fn new(center: Point3, radius: f64) -> Self {
        Self {
            center,
            radius,
        }
    }
}


impl Hittable for Sphere {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let oc = r.origin - self.center;
        let a = r.direction.len_squared();
        let half_b = dot(&oc, &r.direction);
        let c = oc.len_squared() - self.radius.powi(2);
        let discriminant = half_b.powi(2) - a * c;

        if discriminant < 0.0 { return false; }

        let sqrt_d = discriminant.sqrt();
        let root = (-half_b - sqrt_d) / a;

        if root <= t_min || t_max <= root {
            let root = (-half_b + sqrt_d) / a;
            if root <= t_min || t_max <= root { return false; }
        }

        rec.t = root;
        rec.p = r.at(rec.t);

        let outward_normal = (rec.p - self.center) / self.radius;
        rec.set_face_normal(r, outward_normal);

        true
    }
}