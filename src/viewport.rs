use crate::image::Image;
use crate::vec3::Vec3;

pub struct Viewport {
    pub u: Vec3,
    pub v: Vec3,
}

impl Viewport {
    pub fn new(height: f64, image: &Image) -> Self {
        let width = height * (image.width as f64 / image.height as f64);
        Self {
            u: Vec3::with_values(width, 0.0, 0.0),
            v: Vec3::with_values(0.0, -height, 0.0),
        }
    }
}