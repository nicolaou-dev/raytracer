use std::fs::File;
use std::io::{self, Write};
use std::rc::Rc;

use ray_tracer::camera::Camera;
use ray_tracer::color::write_color;
use ray_tracer::hittable_list::HittableList;
use ray_tracer::image::Image;
use ray_tracer::point3::Point3;
use ray_tracer::ray::Ray;
use ray_tracer::sphere::Sphere;
use ray_tracer::vec3::Vec3;
use ray_tracer::viewport::Viewport;

fn main() -> io::Result<()> {
    let mut file = File::create("image.ppm")?;

    let image = Image::default();

    let mut world = HittableList::new();
    world.add(Rc::new(Sphere::new(Point3::with_values(0.0, 0.0, -1.0), 0.5)));
    world.add(Rc::new(Sphere::new(Point3::with_values(0.0, -100.5, -1.0), 100.0)));

    let viewport = Viewport::new(2.0, &image);
    let camera = Camera::default();
    let pixel_delta_u = viewport.u / image.width as f64;
    let pixel_delta_v = viewport.v / image.height as f64;
    let viewport_upper_left = camera.center - Vec3::with_values(0.0, 0.0, camera.focal_length) - viewport.u / 2.0 - viewport.v / 2.0;
    let pixel00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    // Write PPM header
    writeln!(file, "P3\n{} {}\n255", image.width, image.height)?;

    for j in 0..image.height {
        println!("{}", format!("\rScan lines remaining: {}", image.height - j));
        for i in 0..image.width {
            let pixel_center = pixel00_loc + (i as f64 * pixel_delta_u) + (j as f64 * pixel_delta_v);
            let ray_direction = pixel_center - camera.center;
            let ray = Ray::new(camera.center, ray_direction);
            let pixel_color = ray.color(&world);
            write_color(&mut file, pixel_color).expect("Something went wrong");
        }
    }
    println!("Done.              \n");

    Ok(())
}
