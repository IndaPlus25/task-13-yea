#[derive(Copy, Clone)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3 {
    pub fn new(x:f64, y:f64, z:f64) -> Self {
        Vector3{x,y,z}
    }

    pub fn length(&self) -> f64 {
        (self.x*self.x + self.y*self.y + self.z*self.z).sqrt()
    }

    pub fn norm(&self) -> Vector3 {
        self.clone() / self.length()
    }

    pub fn dot(&self, vec2: Vector3) -> f64{
        self.x * vec2.x + self.y*vec2.y + self.z*vec2.z
    }

    pub fn cross(&self, vec2:Vector3) -> Vector3 {
        type Output = Vector3;
        Self {
            x: self.y*vec2.z - self.z*vec2.y,
            y: self.z*vec2.x - self.x*vec2.z,
            z: self.x*vec2.y - self.y*vec2.x,
        }
    }

    pub fn distance(vec1: &Vector3, vec2: &Vector3) -> f64 {
        (*vec1-*vec2).length()
    }
}

impl std::ops::Sub for Vector3 {
    type Output = Self;
    
    fn sub(self, vec2: Vector3) -> Self::Output {
        Self {
            x: self.x - vec2.x,
            y: self.y - vec2.y,
            z: self.z - vec2.z,
        }
    }
}

impl std::ops::SubAssign for Vector3 {  
    
    fn sub_assign(&mut self, vec2: Vector3){
        *self = Self {
            x: self.x - vec2.x,
            y: self.y - vec2.y,
            z: self.z - vec2.z,
        };
    }
}

impl std::ops::Add for Vector3 {
    type Output = Self;
    
    fn add(self, vec2: Vector3) -> Self::Output {
        Self {
            x: self.x + vec2.x,
            y: self.y + vec2.y,
            z: self.z + vec2.z,
        }
    }
}

impl std::ops::AddAssign for Vector3 {
    fn add_assign(&mut self, vec2: Vector3){
        *self = Self {
            x: self.x + vec2.x,
            y: self.y + vec2.y,
            z: self.z + vec2.z,
        };
    }
}

impl std::ops::Div<f64> for Vector3 {
    type Output = Self;
    
    fn div(self, number: f64) -> Self::Output {
        Self {
            x: self.x / number,
            y: self.y / number,
            z: self.z / number,
        }
    }
}

impl std::ops::DivAssign<f64> for Vector3 {
    fn div_assign(&mut self, number: f64){
        *self = Self {
            x: self.x / number,
            y: self.y / number,
            z: self.z / number,
        };
    }
}

impl std::ops::Div<f32> for Vector3 {
    type Output = Self;
    
    fn div(self, number: f32) -> Self::Output {
        Self {
            x: self.x / number as f64,
            y: self.y / number as f64,
            z: self.z / number as f64,
        }
    }
}

impl std::ops::DivAssign<f32> for Vector3 {
    fn div_assign(&mut self, number: f32){
        *self = Self {
            x: self.x / number as f64,
            y: self.y / number as f64,
            z: self.z / number as f64,
        };
    }
}

impl std::ops::Mul<f64> for Vector3 {
    type Output = Self;
    
    fn mul(self, number: f64) -> Self::Output {
        Self {
            x: self.x * number,
            y: self.y * number,
            z: self.z * number,
        }
    }
}

impl std::ops::MulAssign<f64> for Vector3 {
    fn mul_assign(&mut self, number: f64){
        *self = Self {
            x: self.x * number,
            y: self.y * number,
            z: self.z * number,
        };
    }
}

impl std::ops::Mul<f32> for Vector3 {
    type Output = Self;
    
    fn mul(self, number: f32) -> Self::Output {
        Self {
            x: self.x * number as f64,
            y: self.y * number as f64,
            z: self.z * number as f64,
        }
    }
}

impl std::ops::MulAssign<f32> for Vector3 {
    fn mul_assign(&mut self, number: f32){
        *self = Self {
            x: self.x * number as f64,
            y: self.y * number as f64,
            z: self.z * number as f64,
        };
    }
}

impl std::ops::Neg for Vector3 {
    type Output = Vector3;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}