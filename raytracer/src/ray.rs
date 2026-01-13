use crate::vector::Vector3;
#[derive(Debug)]
pub struct Ray {
    pub point: Vector3,
    pub direction: Vector3,
}

// The struct for light rays, it's basically a line in paramter form, where a + t*v is expressed with a point and a direction vector
impl Ray {
    pub fn new(point: Vector3, direction: Vector3) -> Self {
        Ray{point,direction}
    }

    // Function to see where the ray is at after moving t*direction vector along the line
    pub fn point_at(&self, t: f64) -> Vector3 {
       self.point + self.direction*t
    }
}