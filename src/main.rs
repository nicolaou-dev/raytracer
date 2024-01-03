use std::io::{self};
use std::rc::Rc;

use ray_tracer::camera::Camera;
use ray_tracer::hittable_list::HittableList;
use ray_tracer::point3::Point3;
use ray_tracer::sphere::Sphere;

fn main() -> io::Result<()> {
    let mut world = HittableList::new();
    world.add(Rc::new(Sphere::new(Point3::with_values(0.0, 0.0, -1.0), 0.5)));
    world.add(Rc::new(Sphere::new(Point3::with_values(0.0, -100.5, -1.0), 100.0)));

    let camera = Camera::new(16.0 / 9.0, 400, 100, 10);
    camera.render(&world)
}
