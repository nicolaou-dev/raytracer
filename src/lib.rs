pub mod vec3;
pub mod point3;
pub mod color;
pub mod ray;
pub mod camera;
pub mod viewport;
pub mod image;
pub mod hittable;
pub mod sphere;
pub mod hittable_list;
pub mod interval;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * std::f64::consts::PI / 180.0
}