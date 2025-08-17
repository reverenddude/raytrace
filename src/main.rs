mod camera;
mod hittable;
mod hittables;
mod interval;
mod ray;
mod rtweekend;
mod sphere;
mod vec3;

use camera::Camera;
use hittables::HittableList;
use sphere::Sphere;
use std::rc::Rc;
/// https://raytracing.github.io/books/RayTracingInOneWeekend.html
use vec3::Point3;

fn main() {
    let mut world = HittableList::default();
    world.add(Rc::new(Sphere::new(Point3::new(0.0, 0.0, -1.0), 0.5)));
    world.add(Rc::new(Sphere::new(Point3::new(0.0, -100.5, -1.0), 100.0)));

    let mut cam: Camera = Camera::default();

    cam.render(&world);
}
