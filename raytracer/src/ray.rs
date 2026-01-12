use crate::vector::Vector3;
#[derive(Debug)]
pub struct Ray {
    pub point: Vector3,
    pub direction: Vector3,
}

impl Ray {
    pub fn new(point: Vector3, direction: Vector3) -> Self {
        Ray{point,direction}
    }

    pub fn point_at(&self, t: f64) -> Vector3 {
       self.point + self.direction*t
    }
}