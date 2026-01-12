use rand::Rng;

use crate::{ray::Ray, vector::Vector3};

pub struct Camera {
    origin: Vector3,
    lower_left: Vector3,
    horizontal: Vector3,
    vertical: Vector3,
    u: Vector3,
    v: Vector3,
    w: Vector3,
    lens_radius: f64,
}

impl Camera {
    pub fn new(lookfrom: Vector3, lookat: Vector3, vup: Vector3, vfov: f64, aspect: f64, aperture: f64, focus_dist: f64 ) -> Self {
        let lens_radius = aperture / 2.0;
        let theta = vfov*std::f64::consts::PI/180.0;
        let half_height = (theta/2.0).tan();
        let half_width = aspect*half_height;

        let w = (lookfrom-lookat).norm();
        let u = (vup.cross(w)).norm();
        let v = w.cross(u);

        Camera{
            origin: lookfrom,
            lower_left: lookfrom - u*half_width*focus_dist - v*half_height*focus_dist - w*focus_dist,
            horizontal: u*2.0*half_width*focus_dist,
            vertical: v*2.0*half_height*focus_dist,
            u,v,w,lens_radius,
        }
    }

    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let rd = random_in_unit_disk()*self.lens_radius;
        let offset = self.u*rd.x + self.v*rd.y; 
        Ray::new(self.origin + offset, self.lower_left + self.horizontal*s + self.vertical*t - self.origin - offset)
    }
}

fn random_in_unit_disk() -> Vector3 {
    let mut rng = rand::rng();

    let mut p = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), 0.0)*2.0 - Vector3::new(1.0, 1.0, 0.0);
    while p.dot(p) >= 1.0 {
        p = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), 0.0)*2.0 - Vector3::new(1.0, 1.0, 0.0);
    }
    p
}