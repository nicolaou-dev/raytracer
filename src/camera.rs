use crate::point3::Point3;

pub struct Camera {
    pub focal_length: f64,
    pub center: Point3,
}

impl Camera {
    pub fn new(focal_length: f64, center: Point3) -> Self {
        Self {
            focal_length,
            center,
        }
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            focal_length: 1.0,
            center: Point3::new(),
        }
    }
}