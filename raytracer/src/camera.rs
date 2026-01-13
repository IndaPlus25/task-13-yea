use rand::Rng;

use crate::{ray::Ray, vector::Vector3};

// Camera struct to define where the light rays come from, simulating a real camera with a lens and distance blur
#[allow(dead_code)]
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
        // I don't really know how cameras work, but alot of this is just setup for where the camera will be positioned
        // and getting a working lens
        let lens_radius = aperture / 2.0;
        let theta = vfov*std::f64::consts::PI/180.0;
        let half_height = (theta/2.0).tan();
        let half_width = aspect*half_height;

        // Variables for how the camera will be oriented
        let w = (lookfrom-lookat).norm(); // The direction the camera is pointing
        let u = (vup.cross(w)).norm(); // The right/east direction relative to the camera
        let v = w.cross(u); // The upwards direction relative to the camera

        Camera{
            origin: lookfrom,
            lower_left: lookfrom - u*half_width*focus_dist - v*half_height*focus_dist - w*focus_dist,
            horizontal: u*2.0*half_width*focus_dist,
            vertical: v*2.0*half_height*focus_dist,
            u,v,w,lens_radius,
        }
    }

    // Gets a random vector and offsets it for camera blur
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let rd = random_in_unit_disk()*self.lens_radius;
        let offset = self.u*rd.x + self.v*rd.y; 
        Ray::new(self.origin + offset, self.lower_left + self.horizontal*s + self.vertical*t - self.origin - offset)
    }
}

// Function to make a ray that goes into a random direction, which eventually is used in the color function to see where that ray goes
fn random_in_unit_disk() -> Vector3 {
    let mut rng = rand::rng();

    // Keep randomizing the vector until it goes into the pixel (it has a chance to miss it)
    let mut p = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), 0.0)*2.0 - Vector3::new(1.0, 1.0, 0.0);
    while p.dot(p) >= 1.0 {
        p = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), 0.0)*2.0 - Vector3::new(1.0, 1.0, 0.0);
    }
    p
}