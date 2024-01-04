use crate::color::Color;
use crate::hittable::{HitRecord, Material};
use crate::ray::Ray;
use crate::vec3::{dot, random_unit_vector, reflect, unit_vector};

pub struct Metal {
    albedo: Color,
    fuzz: f64,
}

impl Metal {
    pub fn new(albedo: Color, f: f64) -> Self {
        Self { albedo, fuzz: if f < 1.0 { f } else { 1.0 } }
    }
}


impl Material for Metal {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord, attenuation: &mut Color, scattered: &mut Ray) -> bool {
        let reflected = reflect(&unit_vector(r_in.direction), &rec.normal);
        *scattered = Ray::new(rec.p, reflected + self.fuzz * random_unit_vector());
        *attenuation = self.albedo;
        dot(&scattered.direction, &rec.normal) > 0.0
    }
}