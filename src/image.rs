use std::cmp::max;

pub struct Image {
    pub aspect_ratio: f64,
    pub width: u64,
    pub height: u64,
}

impl Image {
    pub fn new(aspect_ratio: f64, width: u64) -> Self {
        let height = (width as f64 / aspect_ratio) as u64;
        let height = max(height, 1);

        Self {
            aspect_ratio,
            width,
            height,
        }
    }
}

impl Default for Image {
    fn default() -> Self {
        let aspect_ratio = 16.0 / 9.0;
        let width = 400;
        let height = (width as f64 / aspect_ratio) as u64;
        let height = max(height, 1);

        Self {
            aspect_ratio,
            width,
            height,
        }
    }
}