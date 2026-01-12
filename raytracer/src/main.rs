mod vector;
mod ray;
mod hitable;
mod camera;

use std::fs::File;
use std::io::{Write, BufWriter};
use rand::Rng;
use crate::{ray::Ray, vector::Vector3, hitable::*, camera::Camera};
// use std::path::Path;

fn color(r: &Ray, world: &dyn Hitable, depth: i32) -> Vector3{
    let mut rec = HitRecord::new();

    if world.hit(r, 0.001, f64::MAX, &mut rec) {
        let mut attenuation = Vector3::new(0.0, 0.0, 0.0);
        let mut scattered = Ray::new(Vector3::new(0.0, 0.0, 0.0), Vector3::new(0.0, 0.0, 0.0));
        if depth < 50 && rec.mat.scatter(r, &rec, &mut attenuation, &mut scattered){
            // println!("Attenuation: {:?}\nScattered: {:?}", attenuation, scattered);
            return attenuation*color(&scattered, world, depth+1);
        } else {
            return Vector3::new(0.0, 0.0, 0.0);
        }
    }
    else {
        let direction = r.direction.norm();

        let t = 0.5*(direction.y + 1.0);
        Vector3::new(1.0, 1.0, 1.0)*(1.0-t) + Vector3::new(0.5, 0.7, 1.0)*t
    }    
}

fn main() {
    let nx = 1920;
    let ny = 960;
    let ns = 500;
    
    let file = File::create("fastimage.ppm").unwrap();
    let mut f = BufWriter::new(file);
    writeln!(f, "P3\n{} {}\n255", nx, ny).unwrap();

    // let rad = (std::f64::consts::PI/4.0).cos();
    // list.push(Box::new(Sphere::new(Vector3::new(-rad,0.0, -1.0),rad, Material::Lambertian { albedo: Vector3::new(0.0, 0.0, 1.0) })));
    // list.push(Box::new(Sphere::new(Vector3::new(rad,0.0, -1.0),rad, Material::Lambertian { albedo: Vector3::new(1.0, 0.0, 0.0) })));

    // list.push(Box::new(Sphere::new(Vector3::new(0.0,0.0, -1.0),0.5, Material::Lambertian { albedo: Vector3::new(0.1, 0.2, 0.5) })));
    // list.push(Box::new(Sphere::new(Vector3::new(0.0,-100.5, -1.0),100.0, Material::Lambertian { albedo: Vector3::new(0.8, 0.8, 0.0) })));
    // list.push(Box::new(Sphere::new(Vector3::new(1.0,0.0, -1.0),0.5, Material::Metal { albedo: Vector3::new(0.8, 0.6, 0.2), f: 0.3 })));
    // list.push(Box::new(Sphere::new(Vector3::new(-1.0,0.0, -1.0),0.5, Material::Glass { ri: 1.5 })));
    // list.push(Box::new(Sphere::new(Vector3::new(-1.0,0.0, -1.0),-0.45, Material::Glass { ri: 1.5 })));
    let mut list:  Vec<Box<dyn Hitable>> = Vec::new();
    let mut rng = rand::rng();

    let v = Vector3::new(4.0, 0.2, 0.0);
    list.push(Box::new(Sphere::new(Vector3::new(0.0, -1000.0, 0.0), 1000.0, Material::Lambertian { albedo: Vector3::new(0.5, 0.5, 0.5) })));

    for a in -11..11 {
        for b in -11..11{
            let choose_mat: f64 = rng.random();
            let center = Vector3::new(a as f64 + 0.9*rng.random::<f64>(), 0.2, b as f64 + 0.9*rng.random::<f64>());

            if (center - v).length() > 0.9 {
                if choose_mat < 0.8 {
                    list.push(Box::new(Sphere::new(center, 0.2, Material::Lambertian { albedo: Vector3::new(rng.random::<f64>()*rng.random::<f64>(), rng.random::<f64>()*rng.random::<f64>(), rng.random::<f64>()*rng.random::<f64>()) })));
                } else if choose_mat < 0.95{
                    list.push(Box::new(Sphere::new(center, 0.2, Material::Metal { albedo: Vector3::new(0.5*(1.0 + rng.random::<f64>()), 0.5*(1.0 + rng.random::<f64>()), 0.5*(1.0 + rng.random::<f64>())), f: 0.5*rng.random::<f64>() })));
                } else {
                    list.push(Box::new(Sphere::new(center, 0.2, Material::Glass { ri: 1.5 })));
                }
            }
        }
    }

    list.push(Box::new(Sphere::new(Vector3::new(0.0, 1.0, 0.0), 1.0, Material::Glass { ri: 1.5 })));
    list.push(Box::new(Sphere::new(Vector3::new(-4.0, 1.0, 0.0), 1.0, Material::Lambertian { albedo: Vector3::new(0.4, 0.2, 0.1) })));
    list.push(Box::new(Sphere::new(Vector3::new(4.0, 1.0, 0.0), 1.0, Material::Metal { albedo: Vector3::new(0.7, 0.6, 0.5), f: 0.0 })));

    let world = HitableList::new(list);

    let lookfrom = Vector3::new(13.0, 2.0, 3.0);
    let lookat = Vector3::new(0.0, 0.0, 0.0);

    let cam = Camera::new(lookfrom, lookat,
    Vector3::new(0.0, 1.0, 0.0), 20.0, nx as f64 / ny as f64, 0.05, (lookfrom-lookat).length());

    for j in (0..ny).rev() {
        for i in 0..nx {
            let mut col = Vector3::new(0.0,0.0,0.0);
            if j % 10 == 0 {println!("Rows left: {}", j);}

            for _s in 0..ns {
                let u = (i as f64 + rng.random::<f64>()) / nx as f64;
                let v = (j as f64 + rng.random::<f64>()) / ny as f64;

                let r = cam.get_ray(u, v);
                col += color(&r, &world, 0);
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
