use rand::Rng;
use crate::{ray::Ray, vector::Vector3};

#[derive(Clone, Copy)]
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
pub trait Hitable {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool;
}

pub struct Sphere {
    pub center: Vector3,
    pub radius: f64,
    pub mat: Material,
}

impl Sphere {
    pub fn new(center: Vector3, radius: f64, mat: Material) -> Self {
        Sphere{center, radius, mat}
    }
}

impl Hitable for Sphere {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool{    
        let oc = r.point-self.center;
        let a = r.direction.dot(r.direction);
        let b = oc.dot(r.direction);
        let c = oc.dot(oc) - self.radius*self.radius;
        let disc = b*b - a*c;

        if disc > 0.0 {
            let temp = (-b -disc.sqrt())/a;
            if temp < t_max && temp > t_min {
                rec.t = temp;
                rec.p = r.point_at(rec.t);
                rec.normal = (rec.p - self.center) / self.radius;
                rec.mat = self.mat;
                return true;
            }
            let temp = (-b + disc.sqrt())/a;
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

pub struct HitableList {
    pub list: Vec<Box<dyn Hitable>>,
}

impl HitableList {
    pub fn new(list: Vec<Box<dyn Hitable>>) -> Self {
        HitableList{list}
    }
}

impl Hitable for HitableList {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool{
        let mut temp_record = HitRecord::new();
        let mut hit_anything = false;
        let mut closest_so_far = t_max;
        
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

#[derive(Clone, Copy)]
pub enum Material {
    Lambertian{albedo: Vector3},
    Metal{albedo: Vector3, f: f64},
    Glass{ri: f64},
}

impl Material {
    pub fn scatter(&self, r_in: &Ray, rec: &HitRecord, attenuation: &mut Vector3, scattered: &mut Ray) -> bool {
        match self {
            Material::Lambertian{albedo} => {
                let target = rec.p + rec.normal + random_in_unit_sphere();
                *scattered = Ray::new(rec.p, target-rec.p);
                *attenuation = *albedo;
                return true;
            }
            Material::Metal{albedo, f} => {
                let fuzz = if *f < 1.0 {*f} else {1.0};
                
                let reflected = reflect(&r_in.direction.norm(), &rec.normal);
                *scattered = Ray::new(rec.p, reflected + random_in_unit_sphere()*fuzz);
                *attenuation = *albedo;
                return rec.normal.dot(scattered.direction) > 0.0;
            }
            Material::Glass{ri} => {
                let reflected = reflect(&r_in.direction, &rec.normal);
                *attenuation = Vector3::new(1.0, 1.0, 1.0); // maybe change to 1.0,1.0,1.0 TODO
                let mut refracted = Vector3::new(0.0,0.0,0.0);

                let mut rng = rand::rng();
                let outward_normal: Vector3;
                let ni_over_nt: f64;
                let cosine: f64;

                if rec.normal.dot(r_in.direction) > 0.0 {
                    outward_normal = -rec.normal;
                    ni_over_nt = *ri;
                    cosine = *ri*r_in.direction.dot(rec.normal)/ r_in.direction.length();
                } else {
                    outward_normal = rec.normal;
                    ni_over_nt = 1.0 / *ri;
                    cosine = -r_in.direction.dot(rec.normal) / r_in.direction.length();
                }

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

fn random_in_unit_sphere() -> Vector3 {

    let mut rng = rand::rng();

    let mut p: Vector3 = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), rng.random::<f64>())*2.0 - Vector3::new(1.0, 1.0, 1.0);

    while p.length()*p.length() >= 1.0 {
        p = Vector3::new(rng.random::<f64>(), rng.random::<f64>(), rng.random::<f64>())*2.0 - Vector3::new(1.0, 1.0, 1.0);
    }
    p
}

fn reflect(v: &Vector3, n: &Vector3) -> Vector3 {
    *v-*n*v.dot(*n)*2.0
}

fn refract(v: &Vector3, n: &Vector3, ni_over_nt: f64, refracted: &mut Vector3) -> bool{
    let uv = v.norm();
    let dt = n.dot(uv);
    let discriminant = 1.0 - ni_over_nt*ni_over_nt*(1.0-dt*dt);

    if discriminant > 0.0 {
        *refracted = (uv - *n*dt)*ni_over_nt - *n*discriminant.sqrt();
        true
    } else {
        false
    }
}

fn schlick(cosine: f64, ref_idx: f64) -> f64 {
    let r0 = (1.0-ref_idx) / (1.0+ref_idx);
    r0*r0 + (1.0-r0*r0)*(1.0-cosine).powi(5)
}