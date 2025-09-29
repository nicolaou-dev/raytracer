use std::fs::File;
use std::io::{self, Write};

use crate::{degrees_to_radians, random_double};
use crate::color::{Color, write_color};
use crate::hittable::{HitRecord, Hittable};
use crate::image::Image;
use crate::interval::Interval;
use crate::material::Scatter;
use crate::point3::Point3;
use crate::ray::Ray;
use crate::vec3::{unit_vector, Vec3};

pub struct Camera {
    pub aspect_ratio: f64,
    pub image: Image,
    pub samples_per_pixel: u64,
    pub max_depth: u64,
    pub vfov: f64,

    // A point in 3D space from which all scene rays will originate. aka the eye point
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
}

impl Camera {
    pub fn new(aspect_ratio: f64, image_width: u64, samples_per_pixel: u64, max_depth: u64, vfov: f64) -> Self {
        Self::initialize(aspect_ratio, image_width, samples_per_pixel, max_depth, vfov)
    }

    pub fn initialize(aspect_ratio: f64, image_width: u64, samples_per_pixel: u64, max_depth: u64, vfov: f64) -> Self {
        let image = Image::new(aspect_ratio, image_width);

        let center = Point3::default();
        // The distance between the camera and the viewport center
        let focal_length = 1.0;
        let theta = degrees_to_radians(vfov);
        let h = (theta / 2.0).tan();
        let viewport_height = 2.0 * h * focal_length;
        let viewport_width = viewport_height * (image.width as f64 / image.height as f64);

        // From the left edge to the right edge
        let viewport_u = Vec3::new(viewport_width, 0.0, 0.0);
        // From the upper edge to lower edge
        let viewport_v = Vec3::new(0.0, -viewport_height, 0.0);

        let pixel_delta_u = viewport_u / image.width as f64;
        let pixel_delta_v = viewport_v / image.height as f64;
        let viewport_upper_left = center - Vec3::new(0.0, 0.0, focal_length) - viewport_u / 2.0 - viewport_v / 2.0;
        let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

        Self {
            aspect_ratio,
            image,
            center,
            pixel00_loc,
            pixel_delta_u,
            pixel_delta_v,
            samples_per_pixel,
            max_depth,
            vfov,
        }
    }

    pub fn render(&self, world: &dyn Hittable) -> io::Result<()> {
        let mut file = File::create("image.ppm")?;

        writeln!(file, "P3\n{} {}\n255", self.image.width, self.image.height)?;

        for j in 0..self.image.height {
            println!("{}", format!("\rScan lines remaining: {}", self.image.height - j));
            for i in 0..self.image.width {
                let mut pixel_color = Color::default();
                for _sample in 0..self.samples_per_pixel {
                    let r = self.get_ray(i, j);
                    pixel_color = pixel_color + self.color(&r, self.max_depth, world);
                }
                write_color(&mut file, pixel_color, self.samples_per_pixel).expect("Something went wrong");
            }
        }
        println!("Done.              \n");
        Ok(())
    }


    pub fn color(&self, r: &Ray, depth: u64, world: &dyn Hittable) -> Color {
        if depth <= 0 {
            return Color::default();
        }

        let mut rec = HitRecord::default();

        if world.hit(r, Interval::new(0.001, f64::INFINITY), &mut rec) {
            if let Some(material) = rec.mat.clone() {
                let mut scattered = Ray::default();
                let mut attenuation = Color::default();

                if material.scatter(r, &rec, &mut attenuation, &mut scattered) {
                    return attenuation * self.color(&scattered, depth - 1, world);
                }
                return Color::default();
            }
        }
        let unit_direction = unit_vector(r.direction);
        // Convert y to a value of 0 to 1
        let a = 0.5 * (unit_direction.y() + 1.0);
        // When a = 0 we need white, when a = 1 we need blue. Otherwise we need a blend between white and blue
        (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
    }

    fn get_ray(&self, i: u64, j: u64) -> Ray {
        let pixel_center = self.pixel00_loc + (i as f64 * self.pixel_delta_u) + (j as f64 * self.pixel_delta_v);
        let pixel_sample = pixel_center + self.pixel_sample_square();
        let ray_origin = self.center;
        let ray_direction = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_direction)
    }

    fn pixel_sample_square(&self) -> Vec3 {
        let px = -0.5 + random_double();
        let py = -0.5 + random_double();
        (px * self.pixel_delta_u) + (py * self.pixel_delta_v)
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::initialize(1.0, 100, 10, 10, 90.0)
    }
}