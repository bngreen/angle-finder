#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Angle {
    Degrees(f32),
    Radians(f32),
}

impl Angle {
    pub fn degrees(degrees: f32) -> Self {
        Angle::Degrees(degrees)
    }
    pub fn radians(radians: f32) -> Self {
        Angle::Radians(radians)
    }
    pub fn to_degrees(self) -> f32 {
        match self {
            Angle::Degrees(d) => d,
            Angle::Radians(r) => r * 180.0 / core::f32::consts::PI,
        }
    }

    #[inline(always)]
    pub fn to_radians(self) -> f32 {
        match self {
            Angle::Degrees(d) => d * core::f32::consts::PI / 180.0,
            Angle::Radians(r) => r,
        }
    }
}
