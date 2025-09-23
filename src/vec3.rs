use core::ops::Mul;

use crate::{angle::Angle, inv_sqrt::inv_sqrt};

#[derive(Debug, Clone, Copy)]
pub struct Vec3<T = f32> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T> Vec3<T> {
    #[inline(always)]
    pub fn new(x: T, y: T, z: T) -> Self {
        Self { x, y, z }
    }
}

impl<T: Mul<Output = T> + Copy> Vec3<T> {
    #[allow(dead_code)]
    pub fn scale(&self, s: T) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }
}

impl Vec3<f32> {
    #[inline(always)]
    pub fn normalize(&self) -> Self {
        let inv_length = inv_sqrt(self.x * self.x + self.y * self.y + self.z * self.z);
        Self {
            x: self.x * inv_length,
            y: self.y * inv_length,
            z: self.z * inv_length,
        }
    }
}

impl Vec3<Angle> {
    #[inline(always)]
    pub fn as_radians(&self) -> Vec3<f32> {
        Vec3 {
            x: self.x.to_radians(),
            y: self.y.to_radians(),
            z: self.z.to_radians(),
        }
    }
}

impl Default for Vec3 {
    fn default() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }
}
