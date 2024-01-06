use crate::color::Color;
use crate::hittable::HitRecord;
use crate::random_double;
use crate::ray::Ray;
use crate::vec3::{dot, random_unit_vector, reflect, reflectance, refract, unit_vector};

pub enum Material {
    Lambertian { albedo: Color },
    Metal { albedo: Color, fuzz: f64 },
    Dielectric { ir: f64 },
}

impl Scatter for Material {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord, attenuation: &mut Color, scattered: &mut Ray) -> bool {
        match self {
            Material::Lambertian { albedo } => {
                let mut scatter_direction = rec.normal + random_unit_vector();

                if scatter_direction.near_zero() {
                    scatter_direction = rec.normal;
                }

                *scattered = Ray::new(rec.p, scatter_direction);
                *attenuation = *albedo;
                true
            }
            Material::Dielectric { ir } => {
                *attenuation = Color::new(1.0, 1.0, 1.0);
                let refraction_ratio = if rec.front_face { 1.0 / *ir } else { *ir };
                let unit_direction = unit_vector(r_in.direction);

                let cos_theta = dot(&(-unit_direction), &rec.normal).min(1.0);
                let sin_theta = (1.0 - cos_theta.powi(2)).sqrt();
                let cannot_refract = refraction_ratio * sin_theta > 1.0;
                let direction;

                if cannot_refract || reflectance(cos_theta, refraction_ratio) > random_double() {
                    direction = reflect(&unit_direction, &rec.normal);
                } else {
                    direction = refract(unit_direction, rec.normal, refraction_ratio);
                }

                *scattered = Ray::new(rec.p, direction);
                true
            }
            Material::Metal { albedo, fuzz } => {
                let reflected = reflect(&unit_vector(r_in.direction), &rec.normal);
                *scattered = Ray::new(rec.p, reflected + *fuzz * random_unit_vector());
                *attenuation = *albedo;
                dot(&scattered.direction, &rec.normal) > 0.0
            }
        }
    }
}


pub trait Scatter {
    fn scatter(&self, r_in: &Ray, rec: &HitRecord, attenuation: &mut Color, scattered: &mut Ray) -> bool;
}