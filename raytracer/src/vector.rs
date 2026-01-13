#[derive(Copy, Clone, Debug)]
// Struct for vectors, basically a tuple with 3 floats and a bunch of functions and operators
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector3 {
    pub fn new(x:f64, y:f64, z:f64) -> Self {
        Vector3{x,y,z}
    }

    // get the length of the vector
    pub fn length(&self) -> f64 {
        (self.x*self.x + self.y*self.y + self.z*self.z).sqrt()
    }

    // get the norm/direction of the vector
    pub fn norm(&self) -> Vector3 {
        self.clone() / self.length()
    }

    // Get the dot product between two vectors
    pub fn dot(&self, vec2: Vector3) -> f64{
        self.x * vec2.x + self.y*vec2.y + self.z*vec2.z
    }

    // Get the cross product between two vectors
    #[allow(dead_code)]
    pub fn cross(&self, vec2:Vector3) -> Vector3 {
        type Output = Vector3;
        Self {
            x: self.y*vec2.z - self.z*vec2.y,
            y: self.z*vec2.x - self.x*vec2.z,
            z: self.x*vec2.y - self.y*vec2.x,
        }
    }
}

// A bunch of functions to define what the math symbols -,+,*,/ interact with vectors, 
// specifically between vectors and other vectors, as well as vectors and floats

// Vector - Vector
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

// Vector -= Vector
impl std::ops::SubAssign for Vector3 {  
    
    fn sub_assign(&mut self, vec2: Vector3){
        *self = Self {
            x: self.x - vec2.x,
            y: self.y - vec2.y,
            z: self.z - vec2.z,
        };
    }
}

// Vector + Vector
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

// Vector += Vector
impl std::ops::AddAssign for Vector3 {
    fn add_assign(&mut self, vec2: Vector3){
        *self = Self {
            x: self.x + vec2.x,
            y: self.y + vec2.y,
            z: self.z + vec2.z,
        };
    }
}

// Vector / float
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

// Vector /= float
impl std::ops::DivAssign<f64> for Vector3 {
    fn div_assign(&mut self, number: f64){
        *self = Self {
            x: self.x / number,
            y: self.y / number,
            z: self.z / number,
        };
    }
}

// Vector * float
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

// Vector *= float
impl std::ops::MulAssign<f64> for Vector3 {
    fn mul_assign(&mut self, number: f64){
        *self = Self {
            x: self.x * number,
            y: self.y * number,
            z: self.z * number,
        };
    }
}

// Vector * Vector (from what I know, this isn't a real operation between vectors, so I don't how it actually makes something usable)
impl std::ops::Mul for Vector3 {
    type Output = Self;
    
    fn mul(self, v: Vector3) -> Self::Output {
        Self {
            x: self.x * v.x,
            y: self.y * v.y,
            z: self.z * v.z,
        }
    }
}

// Vector *= vector (same thing here)
impl std::ops::MulAssign for Vector3 {
    fn mul_assign(&mut self, v: Vector3){
        *self = Self {
            x: self.x * v.x,
            y: self.y * v.y,
            z: self.z * v.z,
        };
    }
}

// -vector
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