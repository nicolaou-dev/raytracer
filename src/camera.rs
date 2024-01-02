use std::fs::File;
use std::io::{self, Write};

use crate::color::{Color, write_color};
use crate::hittable::{HitRecord, Hittable};
use crate::image::Image;
use crate::interval::Interval;
use crate::point3::Point3;
use crate::ray::Ray;
use crate::vec3::{unit_vector, Vec3};
use crate::viewport::Viewport;

pub struct Camera {
    pub aspect_ratio: f64,
    pub image: Image,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
}

impl Camera {
    pub fn new(aspect_ratio: f64, image_width: u64) -> Self {
        Self::initialize(aspect_ratio, image_width)
    }

    pub fn with_defaults() -> Self {
        Self::initialize(1.0, 100)
    }

    pub fn initialize(aspect_ratio: f64, image_width: u64) -> Self {
        let image = Image::new(aspect_ratio, image_width);

        let center = Point3::new();
        let focal_length = 1.0;
        let viewport = Viewport::new(2.0, &image);


        let pixel_delta_u = viewport.u / image.width as f64;
        let pixel_delta_v = viewport.v / image.height as f64;
        let viewport_upper_left = center - Vec3::with_values(0.0, 0.0, focal_length) - viewport.u / 2.0 - viewport.v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        Self {
            aspect_ratio,
            image,
            center,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
        }
    }

    pub fn render(&self, world: &dyn Hittable) -> io::Result<()> {
        let mut file = File::create("image.ppm")?;

        writeln!(file, "P3\n{} {}\n255", self.image.width, self.image.height)?;

        for j in 0..self.image.height {
            println!("{}", format!("\rScan lines remaining: {}", self.image.height - j));
            for i in 0..self.image.width {
                let pixel_center = self.pixel00_loc + (i as f64 * self.pixel_delta_u) + (j as f64 * self.pixel_delta_v);
                let ray_direction = pixel_center - self.center;
                let ray = Ray::new(self.center, ray_direction);
                let pixel_color = self.color(&ray, world);
                write_color(&mut file, pixel_color).expect("Something went wrong");
            }
        }
        println!("Done.              \n");
        Ok(())
    }


    pub fn color(&self, r: &Ray, world: &dyn Hittable) -> Color {
        let mut rec = HitRecord::new();
        if world.hit(r, Interval::new(0.0, f64::INFINITY), &mut rec) {
            return 0.5 * (rec.normal + Color::with_values(1.0, 1.0, 1.0));
        }
        let unit_direction = unit_vector(r.direction);
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * Color::with_values(1.0, 1.0, 1.0) + a * Color::with_values(0.5, 0.7, 1.0)
    }
}
