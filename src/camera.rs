use crate::{
    hittable::{HitRecord, Hittable},
    interval::Interval,
    ray::Ray,
    vec3::{Color, Point3, Vec3},
};
use std::fs::File;
use std::io::prelude::*;

pub struct Camera {
    pub aspect_ratio: f64,
    pub image_width: usize,
    image_height: usize,
    center: Point3,
    pixel00_loc: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
}

impl Camera {
    pub fn render(&mut self, world: &impl Hittable) {
        self.initalize();

        let header: String = String::from(format!(
            "P3\n{} {}\n255\n",
            self.image_width, self.image_height
        ));
        let mut file = File::create("image.ppm").unwrap();

        file.write_fmt(format_args!("{header}")).unwrap();
        for j in 0..self.image_height {
            eprint!("\rScanlines remaining: {} ", self.image_height - j);
            for i in 0..self.image_width {
                let pixel_center = self.pixel00_loc
                    + (i as f64 * self.pixel_delta_u)
                    + (j as f64 * self.pixel_delta_v);

                let ray_direction = pixel_center - self.center;
                let r: Ray = Ray::new(self.center, ray_direction);

                let pixel_color: Color = self.ray_color(&r, world);
                write!(file, "{}", pixel_color.write_color()).unwrap();
            }
        }
        eprintln!("\nDone!");
    }

    fn initalize(&mut self) {
        self.image_height = ((self.image_width as f64 / self.aspect_ratio) as usize).max(1);

        let focal_length: f64 = 1.0;
        let viewport_height: f64 = 2.0;
        let viewport_width: f64 =
            viewport_height * (self.image_width as f64 / self.image_height as f64);
        self.center = Point3::default();

        // Calculate the vectors across the horizontal and down the vertical viewport edges
        let viewport_u: Vec3 = Vec3::new(viewport_width, 0.0, 0.0);
        let viewport_v: Vec3 = Vec3::new(0.0, -viewport_height, 0.0);

        //Calculate the horizontal and vertical delta vectors from pixel to pixel
        self.pixel_delta_u = viewport_u / self.image_width as f64;
        self.pixel_delta_v = viewport_v / self.image_height as f64;

        // Calculate the location of the upper left pixel
        let viewport_upper_left = self.center
            - Vec3::new(0.0, 0.0, focal_length)
            - viewport_u / 2 as f64
            - viewport_v / 2 as f64;

        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);
    }

    fn ray_color(&self, r: &Ray, world: &impl Hittable) -> Color {
        let mut rec: HitRecord = HitRecord::new();

        if world.hit(&r, Interval::new(0.0, f64::INFINITY), &mut rec) {
            return 0.5 * (rec.normal + Color::new(1.0, 1.0, 1.0));
        }

        let unit_direction = Vec3::unit_vector(&r.direction());
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
    }
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            aspect_ratio: 16.0 / 9.0,
            image_width: 400,
            image_height: 1,
            center: Point3::default(),
            pixel00_loc: Point3::default(),
            pixel_delta_u: Vec3::default(),
            pixel_delta_v: Vec3::default(),
        }
    }
}
