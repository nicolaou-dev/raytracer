use rand::Rng;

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
pub mod lambertian;
pub mod metal;
pub mod dielectric;

pub fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * std::f64::consts::PI / 180.0
}

fn random_double() -> f64 {
    // Returns a random real in [0,1).
    let mut rng = rand::thread_rng();
    rng.gen::<f64>()
}

fn random_double_range(min: f64, max: f64) -> f64 {
    // Returns a random real in [min,max).
    let mut rng = rand::thread_rng();
    rng.gen_range(min..max)
}
