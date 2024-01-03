use std::io::{self, Write};

use crate::interval::Interval;
use crate::vec3::Vec3;

pub type Color = Vec3;

pub fn write_color<W: Write>(out: &mut W, pixel_color: Color, samples_per_pixel: u64) -> io::Result<()> {
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();

    let scale = 1.0 / samples_per_pixel as f64;
    let r = r * scale;
    let g = g * scale;
    let b = b * scale;

    let r = linear_to_gamma(r);
    let g = linear_to_gamma(g);
    let b = linear_to_gamma(b);

    let intensity = Interval::new(0.000, 0.999);

    writeln!(
        out,
        "{} {} {}",
        (255.999 * intensity.clamp(r)) as i32,
        (255.999 * intensity.clamp(g)) as i32,
        (255.999 * intensity.clamp(b)) as i32
    )
}

pub fn linear_to_gamma(linear_component: f64) -> f64 {
    linear_component.sqrt()
}