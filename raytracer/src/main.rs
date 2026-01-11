mod vector;
mod ray;
mod hitable;
mod camera;

use std::fs::File;
use std::io::{Write, BufWriter};
use rand::Rng;
use crate::{ray::Ray, vector::Vector3, hitable::*, camera::Camera};
// use std::path::Path;

fn color(r: &Ray, world: &dyn Hitable) -> Vector3{
    let mut rec = HitRecord::new();

    if world.hit(r, 0.001, f64::MAX, &mut rec) {
        let target = rec.p + rec.normal + random_in_unit_sphere();
        return color(&Ray::new(rec.p, target-rec.p), world)*0.5;
    }
    else {
        let direction = r.direction.norm();

        let t = 0.5*(direction.y + 1.0);
        Vector3::new(1.0, 1.0, 1.0)*(1.0-t) + Vector3::new(0.5, 0.7, 1.0)*t
    }    
}

fn random_in_unit_sphere() -> Vector3 {

    let mut rng = rand::rng();

    let mut random1: f64 = rng.random();
    let mut random2: f64 = rng.random();
    let mut random3: f64 = rng.random();

    let mut p: Vector3 = Vector3::new(random1, random2, random3)*2.0 - Vector3::new(1.0, 1.0, 1.0);

    while p.length()*p.length() >= 1.0 {
        random1 = rng.random();
        random2 = rng.random();
        random3 = rng.random();

        p = Vector3::new(random1, random2, random3)*2.0 - Vector3::new(1.0, 1.0, 1.0);
    }
    p
}

fn hit_sphere(center: &Vector3, radius: f64, r: &Ray) -> f64 {
    let oc = r.point-*center;
    let a = r.direction.dot(r.direction);
    let b = 2.0 * oc.dot(r.direction);
    let c = oc.dot(oc) - radius*radius;
    let disc = b*b - 4.0*a*c;

    if disc < 0.0 {
        -1.0
    } else {
        (-b -disc.sqrt()) / (2.0*a)
    }
}

fn main() {
    let nx = 200;
    let ny = 100;
    let ns = 100;
    
    let file = File::create("image.ppm").unwrap();
    let mut f = BufWriter::new(file);
    writeln!(f, "P3\n{} {}\n255", nx, ny).unwrap();

    let mut list:  Vec<Box<dyn Hitable>> = Vec::new();

    list.push(Box::new(Sphere::new(Vector3::new(0.0,0.0, -1.0),0.5)));
    list.push(Box::new(Sphere::new(Vector3::new(0.0,-100.5, -1.0),100.0)));

    let world = HitableList::new(list, 2);

    let cam = Camera::new();
    let mut rng = rand::rng();

    for j in (0..ny).rev() {
        for i in 0..nx {
            let mut col = Vector3::new(0.0,0.0,0.0);

            for s in 0..ns {
                let random1: f64 = rng.random();
                let random2: f64 = rng.random();
                let u = (i as f64 + random1) / nx as f64;
                let v = (j as f64 + random2) / ny as f64;
                let r = cam.get_ray(u, v);
                let p = r.point_at(2.0);
                col += color(&r, &world);
            }
            
            col /= ns as f64;
            col = Vector3::new(col.x.sqrt(), col.y.sqrt(), col.z.sqrt());
            let ir = (255.99*col.x) as i32;
            let ig = (255.99*col.y) as i32;
            let ib = (255.99*col.z) as i32;

            writeln!(f, "{} {} {}", ir, ig, ib).unwrap();
        }
    }
}
