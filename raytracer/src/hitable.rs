use rand::Rng;
use crate::{ray::Ray, vector::Vector3};

#[derive(Clone, Copy)]
// Structure to record/save information about objects that a ray hits
pub struct HitRecord {
    pub t: f64,
    pub p: Vector3,
    pub normal: Vector3,
    pub mat: Material,
}

impl HitRecord {
    pub fn new() -> Self {
        HitRecord{
            t: 0.0, 
            p: Vector3::new(0.0, 0.0, 0.0), 
            normal: Vector3::new(0.0, 0.0, 0.0),
            mat: Material::Lambertian { albedo: Vector3::new(0.0, 0.0,0.0) },
        }
    }
}

// A trait for objects that are hitable by light rays
pub trait Hitable {
    // Function that returns true if the object is hit by the light ray
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool;
}

// Struct for the object type sphere
pub struct Sphere {
    pub center: Vector3, // Not actually a vector, a point and a vector have the same structure
    pub radius: f64,
    pub mat: Material,
}

impl Sphere {
    pub fn new(center: Vector3, radius: f64, mat: Material) -> Self {
        Sphere{center, radius, mat}
    }
}

impl Hitable for Sphere {

    // Checks if the sphere is hit by a light ray, and records where, if that is the case
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool{
        // This is math for a line intersecting with a sphere, using the quadratic formula and such
        let oc = r.point-self.center;
        let a = r.direction.dot(r.direction);
        let b = oc.dot(r.direction);
        let c = oc.dot(oc) - self.radius*self.radius;
        let disc = b*b - a*c;

        // if light hits the object
        if disc > 0.0 {
            let temp = (-b -disc.sqrt())/a;
            // check the front side of the sphere the ray hit
            if temp < t_max && temp > t_min {
                // Record
                rec.t = temp;
                rec.p = r.point_at(rec.t);
                rec.normal = (rec.p - self.center) / self.radius;
                rec.mat = self.mat;
                return true;
            }
            let temp = (-b + disc.sqrt())/a;
            // check the back side/inside of the sphere the ray hit
            if temp < t_max && temp > t_min {
                rec.t = temp;
                rec.p = r.point_at(rec.t);
                rec.normal = (rec.p - self.center) / self.radius;
                rec.mat = self.mat;
                return true;
            }
        }
        false
    }
}

// Structure for holding all object types with the Hitable trait, basically a list
pub struct HitableList {
    pub list: Vec<Box<dyn Hitable>>,
}

impl HitableList {
    pub fn new(list: Vec<Box<dyn Hitable>>) -> Self {
        HitableList{list}
    }
}

impl Hitable for HitableList {
    // Function for checking if any of the objects in the list got hit by an incoming ray of light and returns true if so
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool{
        let mut temp_record = HitRecord::new();
        let mut hit_anything = false;
        let mut closest_so_far = t_max;
        
        // Loops for each object in the list and narrows down the max range the closer a ray gets to an object
        for object in &self.list {
            if object.hit(r, t_min, closest_so_far, &mut temp_record) {
                hit_anything = true;
                closest_so_far = temp_record.t;
                *rec = temp_record.clone();
            }
        }

        hit_anything
    }
}

// Enum for each material a hitable object can have
#[derive(Clone, Copy)]
pub enum Material {
    Lambertian{albedo: Vector3}, // Tells light how to bounce off
    Metal{albedo: Vector3, f: f64}, // Tells light how to bounce off and reflect
    Glass{ri: f64}, // Tells light how to reflect/refract, it's an index value see through materials have
}

impl Material {
    // Function to tell light how to act depending on what material the hit object has on it's surface
    pub fn scatter(&self, r_in: &Ray, rec: &HitRecord, attenuation: &mut Vector3, scattered: &mut Ray) -> bool {
        match self {
            Material::Lambertian{albedo} => {
                // Light goes in a random direction on matte objects and partially absorbed
                let target = rec.p + rec.normal + random_in_unit_sphere();
                *scattered = Ray::new(rec.p, target-rec.p);
                *attenuation = *albedo;
                return true;
            }
            Material::Metal{albedo, f} => {
                // Light goes in a random direction after being reflected on metal objects
                let fuzz = if *f < 1.0 {*f} else {1.0};
                
                let reflected = reflect(&r_in.direction.norm(), &rec.normal);
                *scattered = Ray::new(rec.p, reflected + random_in_unit_sphere()*fuzz);
                *attenuation = *albedo;
                return rec.normal.dot(scattered.direction) > 0.0;
            }
            Material::Glass{ri} => {
                //  Light get refracted and reflected on glass objects, lots of complicated math
                let reflected = reflect(&r_in.direction, &rec.normal);
                *attenuation = Vector3::new(1.0, 1.0, 1.0);
                let mut refracted = Vector3::new(0.0,0.0,0.0);

                let mut rng = rand::rng();
                let outward_normal: Vector3;
                let ni_over_nt: f64;
                let cosine: f64;

                // Check if the light is entering or exiting a glass object
                if rec.normal.dot(r_in.direction) > 0.0 {
                    outward_normal = -rec.normal;
                    ni_over_nt = *ri;
                    cosine = *ri*r_in.direction.dot(rec.normal)/ r_in.direction.length();
                } else {
                    outward_normal = rec.normal;
                    ni_over_nt = 1.0 / *ri;
                    cosine = -r_in.direction.dot(rec.normal) / r_in.direction.length();
                }

                // The chance of the ray getting reflected
                let reflect_prob = if refract(&r_in.direction, &outward_normal, ni_over_nt, &mut refracted) {schlick(cosine, *ri)} else {1.0};

                if rng.random::<f64>() < reflect_prob {
                    *scattered = Ray::new(rec.p, reflected);
                } else {
                    *scattered = Ray::new(rec.p, refracted);
                }
                return true;
            }
        }
    }

    
}

// Function to simulate a a light ray bouncing in a random direction after hitting an object
fn random_in_unit_sphere() -> Vector3 {

    let mut rng = rand::rng();

    let mut p: Vector3 = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), rng.random::<f64>())*2.0 - Vector3::new(1.0, 1.0, 1.0);

    // Keep randomizing the vector until it is within bounds
    while p.length()*p.length() >= 1.0 {
        p = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), rng.random::<f64>())*2.0 - Vector3::new(1.0, 1.0, 1.0);
    }
    p
}

// Function for calculating how a light vector should reflect
fn reflect(v: &Vector3, n: &Vector3) -> Vector3 {
    *v-*n*v.dot(*n)*2.0
}

// Function for calculating how a light vector should refract when moving through different see through objects like air to glass
fn refract(v: &Vector3, n: &Vector3, ni_over_nt: f64, refracted: &mut Vector3) -> bool{
    let uv = v.norm(); // direction of vector v
    let dt = n.dot(uv);
    let discriminant = 1.0 - ni_over_nt*ni_over_nt*(1.0-dt*dt); // calculates if the light enters the glass surface or reflects

    // if the light goes into the glass, it refracts, if not, it reflects
    if discriminant > 0.0 {
        *refracted = (uv - *n*dt)*ni_over_nt - *n*discriminant.sqrt();
        true
    } else {
        false
    }
}

// Simplified math equation/appoximation on how light interacts with glass-like objects, made by a man named Moritz schlick
// Don't really know how it is simplified/approximated
fn schlick(cosine: f64, ref_idx: f64) -> f64 {
    let r0 = (1.0-ref_idx) / (1.0+ref_idx);
    r0*r0 + (1.0-r0*r0)*(1.0-cosine).powi(5)
}