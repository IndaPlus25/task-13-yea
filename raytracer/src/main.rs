mod vector;
mod ray;
mod hitable;
mod camera;

use std::fs::File;
use std::io::{Write, BufWriter};
use rand::Rng;
use crate::{ray::Ray, vector::Vector3, hitable::*, camera::Camera};

// Just want to say, I am no physicist, so I would not have been able to make this myself, so some of the code is a little hard to explain
fn main() {
    // Amount of pixels in x and y axis, and rays per pixel
    let nx = 1920;
    let ny = 960;
    let ns = 500;
    
    // Create a file called fastimage.ppm, basically a text file that tells each pixel what colour it should be
    let file = File::create("fastimage.ppm").unwrap();
    let mut f = BufWriter::new(file);
    writeln!(f, "P3\n{} {}\n255", nx, ny).unwrap();

    let mut list:  Vec<Box<dyn Hitable>> = Vec::new(); // List of all objects in the "scene"
    let mut rng = rand::rng(); 

    let v = Vector3::new(4.0, 0.2, 0.0);

    // putting the giant "ground" sphere into the list
    list.push(Box::new(Sphere::new(Vector3::new(0.0, -1000.0, 0.0), 1000.0, Material::Lambertian { albedo: Vector3::new(0.5, 0.5, 0.5) })));

    // Nested for loop, using a and b for more randomness for the positions of the spheres
    // Makes around 400 spheres with random coordinates and materials, all same size
    for a in -11..11 {
        for b in -11..11{
            let choose_mat: f64 = rng.random(); // Random variable between 0.0 and 1.0 [0.0,1.0)
            // Position of the random shere
            let center = Vector3::new(a as f64 + 0.9*rng.random::<f64>(), 0.2, b as f64 + 0.9*rng.random::<f64>());

            // choosing material based on a random variable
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

    // Adding three big spheres into the "center" of the scene, each with different materials
    list.push(Box::new(Sphere::new(Vector3::new(0.0, 1.0, 0.0), 1.0, Material::Glass { ri: 1.5 })));
    list.push(Box::new(Sphere::new(Vector3::new(-4.0, 1.0, 0.0), 1.0, Material::Lambertian { albedo: Vector3::new(0.4, 0.2, 0.1) })));
    list.push(Box::new(Sphere::new(Vector3::new(4.0, 1.0, 0.0), 1.0, Material::Metal { albedo: Vector3::new(0.7, 0.6, 0.5), f: 0.0 })));

    // Custom struct, basically a glorified list of all of the objects, with a function to check what gets hit by rays
    let world = HitableList::new(list);

    // The positions of the camera and where it is looking at
    let lookfrom = Vector3::new(13.0, 2.0, 3.0);
    let lookat = Vector3::new(0.0, 0.0, 0.0);

    // The "camera" of the picture
    let cam = Camera::new(lookfrom, lookat,
    Vector3::new(0.0, 1.0, 0.0), 20.0, nx as f64 / ny as f64, 0.05, (lookfrom-lookat).length());

    // Nested for loops for each pixel, going row by row downwards
    for j in (0..ny).rev() {
        for i in 0..nx {
            let mut col = Vector3::new(0.0,0.0,0.0);
            if j % 10 == 0 {println!("Rows left: {}", j);}

            // Sends a ray randomly through the current pixel ns amount of times
            for _s in 0..ns {
                let u = (i as f64 + rng.random::<f64>()) / nx as f64;
                let v = (j as f64 + rng.random::<f64>()) / ny as f64;

                let r = cam.get_ray(u, v);
                col += color(&r, &world, 0);
            }
            
            col /= ns as f64; // gets the average of all of the rays by dividing with the amount of rays
            col = Vector3::new(col.x.sqrt(), col.y.sqrt(), col.z.sqrt()); // supposed to help with gamma/contrast? 

            // How much of each rgb color a pixel should have
            let ir = (255.99*col.x) as i32;
            let ig = (255.99*col.y) as i32;
            let ib = (255.99*col.z) as i32;

            // writes the color of the pixel to imagefast.ppm
            writeln!(f, "{} {} {}", ir, ig, ib).unwrap();
        }
    }
}

// Function for calculating what color a pixel should have
fn color(r: &Ray, world: &dyn Hitable, depth: i32) -> Vector3{
    // records alot of values of what the ray hits
    let mut rec = HitRecord::new();

    // Recursive function to simulate light bouncing after hitting objects
    if world.hit(r, 0.001, f64::MAX, &mut rec) {
        let mut attenuation = Vector3::new(0.0, 0.0, 0.0); // how much light the material absorbs/reflects
        // New direction of a ray after bouncing
        let mut scattered = Ray::new(Vector3::new(0.0, 0.0, 0.0), Vector3::new(0.0, 0.0, 0.0));
        // If it has bounced less than 50 times and bounces, call the function again
        if depth < 50 && rec.mat.scatter(r, &rec, &mut attenuation, &mut scattered){
            return attenuation*color(&scattered, world, depth+1);
        } else {
            return Vector3::new(0.0, 0.0, 0.0);
        }
    }
    // The light goes into the sky
    else {
        let direction = r.direction.norm();

        let t = 0.5*(direction.y + 1.0);
        Vector3::new(1.0, 1.0, 1.0)*(1.0-t) + Vector3::new(0.5, 0.7, 1.0)*t
    }    
}