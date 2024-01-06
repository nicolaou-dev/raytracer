use std::io::{self};
use std::rc::Rc;

use ray_tracer::camera::Camera;
use ray_tracer::color::Color;
use ray_tracer::dielectric::Dielectric;
use ray_tracer::hittable_list::HittableList;
use ray_tracer::lambertian::Lambertian;
use ray_tracer::metal::Metal;
use ray_tracer::point3::Point3;
use ray_tracer::sphere::Sphere;

fn main() -> io::Result<()> {
    let mut world = HittableList::default();
    let material_ground = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.0)));
    let material_center = Rc::new(Lambertian::new(Color::new(0.1, 0.2, 0.5)));
    let material_left = Rc::new(Dielectric::new(1.5));
    let material_right = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2), 0.0));

    world.add(Rc::new(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, material_ground)));
    world.add(Rc::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, material_center)));
    world.add(Rc::new(Sphere::new(Point3::new(-1.0, 0.0, -1.0), 0.5, material_left.clone())));
    world.add(Rc::new(Sphere::new(Point3::new(-1.0, 0.0, -1.0), -0.4, material_left.clone())));
    world.add(Rc::new(Sphere::new(Point3::new(1.0, 0.0, -1.0), 0.5, material_right)));


    let camera = Camera::new(16.0 / 9.0, 400, 100, 50);
    camera.render(&world)
}
