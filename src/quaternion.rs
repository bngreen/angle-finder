use core::ops::Mul;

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
    #[inline(always)]
    pub fn conjugate(&self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}

impl Mul for Quaternion {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }
}

impl Default for Quaternion {
    fn default() -> Self {
        Self::new(1.0, 0.0, 0.0, 0.0)
    }
}
