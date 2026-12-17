//! Minimal Irrlicht-style math: row vectors, `p' = p * M`.

use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub const fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn normalize(self) -> Vec3 {
        let l = self.dot(self).sqrt();
        if l == 0.0 { self } else { self * (1.0 / l) }
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
}

/// 4x4 matrix, Irrlicht layout: `m[row * 4 + col]`, row-vector convention.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    /// Irrlicht `matrix4::setRotationRadians` + `setTranslation`.
    pub fn rotation_translation(r: Vec3, t: Vec3) -> Mat4 {
        let (sr, cr) = r.x.sin_cos();
        let (sp, cp) = r.y.sin_cos();
        let (sy, cy) = r.z.sin_cos();
        let srsp = sr * sp;
        let crsp = cr * sp;
        Mat4([
            cp * cy,
            cp * sy,
            -sp,
            0.0,
            srsp * cy - cr * sy,
            srsp * sy + cr * cy,
            sr * cp,
            0.0,
            crsp * cy + sr * sy,
            crsp * sy - sr * cy,
            cr * cp,
            0.0,
            t.x,
            t.y,
            t.z,
            1.0,
        ])
    }

    /// Irrlicht `transformVect` (point, w = 1).
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let m = &self.0;
        v3(
            p.x * m[0] + p.y * m[4] + p.z * m[8] + m[12],
            p.x * m[1] + p.y * m[5] + p.z * m[9] + m[13],
            p.x * m[2] + p.y * m[6] + p.z * m[10] + m[14],
        )
    }
}
