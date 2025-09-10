use crate::{angle::Angle, inv_sqrt::inv_sqrt, quaternion::Quaternion, vec3::Vec3};

//http://x-io.co.uk/res/doc/madgwick_internal_report.pdf
pub struct MadgwickIMU {
    q: Quaternion,
    beta: f32,
    delta_t: f32,
}

impl MadgwickIMU {
    pub fn new(gyro_meas_error: Angle, delta_t: f32) -> Self {
        let beta = gyro_meas_error.to_radians() * inv_sqrt(4.0f32 / 3.0);
        let q = Quaternion::default();
        Self { q, beta, delta_t }
    }

    pub fn update(&mut self, w: Vec3, a: Vec3) {
        let w = w.scale(core::f32::consts::PI / 180.0);
        let q = self.q;
        let beta = self.beta;
        let delta_t = self.delta_t;
        let half_q = q.scale(0.5);
        let two_q = q.scale(2.0);

        let a = a.normalize();

        let f = [
            two_q.x * q.z - two_q.w * q.y - a.x,
            two_q.w * q.x + two_q.y * q.z - a.y,
            1.0 - two_q.x * q.x - two_q.y * q.y - a.z,
        ];

        let j11 = two_q.y;
        let j12 = two_q.z;
        let j13 = two_q.w;
        let j14 = two_q.x;
        let j32 = 2.0 * j14;
        let j33 = 2.0 * j11;

        let q_hat_dot = Quaternion::new(
            j14 * f[1] - j11 * f[0],
            j12 * f[0] + j13 * f[1] - j32 * f[2],
            j12 * f[1] - j33 * f[2] - j13 * f[0],
            j14 * f[0] + j11 * f[1],
        )
        .normalize();

        let q_dot_omega = [
            -half_q.x * w.x - half_q.y * w.y - half_q.z * w.z,
            half_q.w * w.x + half_q.y * w.z - half_q.z * w.y,
            half_q.w * w.y - half_q.x * w.z + half_q.z * w.x,
            half_q.w * w.z + half_q.x * w.y - half_q.y * w.x,
        ];

        self.q = Quaternion::new(
            q.w + (q_dot_omega[0] - beta * q_hat_dot.w) * delta_t,
            q.x + (q_dot_omega[1] - beta * q_hat_dot.x) * delta_t,
            q.y + (q_dot_omega[2] - beta * q_hat_dot.y) * delta_t,
            q.z + (q_dot_omega[3] - beta * q_hat_dot.z) * delta_t,
        )
        .normalize();
    }
    pub fn quaternion(&self) -> Quaternion {
        self.q
    }
}
