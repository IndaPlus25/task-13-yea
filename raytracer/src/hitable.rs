use crate::{ray::Ray, vector::Vector3};

#[derive(Clone, Copy)]
pub struct HitRecord {
    pub t: f64,
    pub p: Vector3,
    pub normal: Vector3,
}

impl HitRecord {
    pub fn new() -> Self {
        HitRecord{
            t: 0.0, 
            p: Vector3::new(0.0, 0.0, 0.0), 
            normal: Vector3::new(0.0, 0.0, 0.0) }
    }
}
pub trait Hitable {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool;
}

pub struct Sphere {
    pub center: Vector3,
    pub radius: f64,
}

impl Sphere {
    pub fn new(center: Vector3, radius: f64) -> Self {
        Sphere{center, radius}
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
            if (temp < t_max && temp > t_min) {
                rec.t = temp;
                rec.p = r.point_at(rec.t);
                rec.normal = (rec.p - self.center) / self.radius;
                return true;
            }
            let temp = (-b + disc.sqrt())/a;
            if (temp < t_max && temp > t_min) {
                rec.t = temp;
                rec.p = r.point_at(rec.t);
                rec.normal = (rec.p - self.center) / self.radius;
                return true;
            }
        }
        false
    }
}

pub struct HitableList {
    pub list: Vec<Box<dyn Hitable>>,
    pub size: i32,
}

impl HitableList {
    pub fn new(list: Vec<Box<dyn Hitable>>, size: i32) -> Self {
        HitableList{list, size}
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