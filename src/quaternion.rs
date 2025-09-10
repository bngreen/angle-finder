use crate::{angle::Angle, inv_sqrt::inv_sqrt};
use micromath::F32Ext;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Quaternion {
    pub fn new(w: f32, x: f32, y: f32, z: f32) -> Self {
        Self { w, x, y, z }
    }
    pub fn scale(&self, scalar: f32) -> Self {
        Self {
            w: self.w * scalar,
            x: self.x * scalar,
            y: self.y * scalar,
            z: self.z * scalar,
        }
    }
    #[inline(always)]
    pub fn normalize(&self) -> Self {
        let inv_length =
            inv_sqrt(self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z);
        Self {
            w: self.w * inv_length,
            x: self.x * inv_length,
            y: self.y * inv_length,
            z: self.z * inv_length,
        }
    }

    #[inline(always)]
    pub fn tilt(&self) -> (Angle, Angle) {
        (
            Angle::radians(
                (self.w * self.x + self.y * self.z).atan2(0.5 - self.y * self.y - self.x * self.x),
            ),
            Angle::radians((-2.0 * (self.x * self.z - self.w * self.y)).asin()),
        )
    }
}

impl Default for Quaternion {
    fn default() -> Self {
        Self::new(1.0, 0.0, 0.0, 0.0)
    }
}
