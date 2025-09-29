use std::f32::consts::PI;
use std::io::{self};
use std::rc::Rc;

use ray_tracer::camera::Camera;
use ray_tracer::color::Color;
use ray_tracer::hittable_list::HittableList;
use ray_tracer::material::Material;
use ray_tracer::point3::Point3;
use ray_tracer::sphere::Sphere;

fn main() -> io::Result<()> {
    let mut world = HittableList::default();
    let r = (PI / 4.0).cos() as f64;

    let material_left = Rc::new(Material::Lambertian { albedo: Color::new(0.0, 0.0, 1.0) });
    let material_right = Rc::new(Material::Lambertian { albedo: Color::new(1.0, 0.0, 0.0) });

    world.add(Rc::new(Sphere::new(Point3::new(-r, 0.0, -1.0), r, material_left)));
    world.add(Rc::new(Sphere::new(Point3::new(r, 0.0, -1.0), r, material_right)));


    // let material_ground = Rc::new(Material::Lambertian { albedo: (Color::new(0.8, 0.8, 0.0)) });
    // let material_center = Rc::new(Material::Lambertian { albedo: (Color::new(0.1, 0.2, 0.5)) });
    // let material_left = Rc::new(Material::Dielectric { ir: 1.5 });
    // let material_right = Rc::new(Material::Metal { albedo: Color::new(0.8, 0.6, 0.2), fuzz: 0.0 });
    //
    // world.add(Rc::new(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0, material_ground)));
    // world.add(Rc::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5, material_center)));
    // world.add(Rc::new(Sphere::new(Point3::new(-1.0, 0.0, -1.0), 0.5, material_left.clone())));
    // world.add(Rc::new(Sphere::new(Point3::new(-1.0, 0.0, -1.0), -0.4, material_left.clone())));
    // world.add(Rc::new(Sphere::new(Point3::new(1.0, 0.0, -1.0), 0.5, material_right)));


    let camera = Camera::new(16.0 / 9.0, 400, 100, 50, 90.0);
    camera.render(&world)
}
