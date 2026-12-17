//! The duel camera, ported from EDOPro (`gframe/game.h`, `gframe/game.cpp`).
//!
//! EDOPro looks at the field plane (z = 0) from `(FIELD_X, FIELD_Y, FIELD_Z)`
//! towards `(FIELD_X, 0, 0)` with an off-centre perspective projection, so
//! the field sits right of centre and the card info panel fits on the left.
//! Player 0's side (y > 0) is nearest the camera, at the bottom.

use super::math::{Vec3, v3};

pub const FIELD_X: f32 = 4.2;
pub const FIELD_Y: f32 = 8.0;
pub const FIELD_Z: f32 = 7.8;
/// atan(FIELD_Y / FIELD_Z): the tilt of the hand cards.
pub const FIELD_ANGLE: f32 = 0.798_055_7;
pub const CAMERA_LEFT: f32 = -0.90;
pub const CAMERA_RIGHT: f32 = 0.45;
pub const CAMERA_BOTTOM: f32 = -0.42;
pub const CAMERA_TOP: f32 = 0.42;
const Z_NEAR: f32 = 1.0;

/// A screen-space projected point: pixel position and view depth.
#[derive(Debug, Clone, Copy)]
pub struct Projected {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct Camera {
    eye: Vec3,
    /// View basis (Irrlicht `buildCameraLookAtMatrixLH`).
    xaxis: Vec3,
    yaxis: Vec3,
    zaxis: Vec3,
    /// Projection terms (`buildProjectionMatrixPerspectiveLH` + EDOPro's
    /// off-centre `m[8]`, `m[9]`).
    sx: f32,
    sy: f32,
    off_x: f32,
    off_y: f32,
    pub width: f32,
    pub height: f32,
}

impl Camera {
    /// Camera for a viewport of `width` x `height` pixels, keeping the field's
    /// aspect ratio (EDOPro's "keep aspect ratio" projection).
    pub fn new(width: f32, height: f32) -> Self {
        let eye = v3(FIELD_X, FIELD_Y, FIELD_Z);
        let target = v3(FIELD_X, 0.0, 0.0);
        let up = v3(0.0, 0.0, 1.0);
        let zaxis = (target - eye).normalize();
        let xaxis = up.cross(zaxis).normalize();
        let yaxis = zaxis.cross(xaxis);

        let ratio = width / height.max(1.0);
        let view_w = (CAMERA_TOP - CAMERA_BOTTOM) * ratio;
        let view_h = CAMERA_TOP - CAMERA_BOTTOM;
        Self {
            eye,
            xaxis,
            yaxis,
            zaxis,
            sx: 2.0 * Z_NEAR / view_w,
            sy: 2.0 * Z_NEAR / view_h,
            off_x: (CAMERA_LEFT + CAMERA_RIGHT) / (CAMERA_LEFT - CAMERA_RIGHT),
            off_y: (CAMERA_TOP + CAMERA_BOTTOM) / (CAMERA_BOTTOM - CAMERA_TOP),
            width,
            height,
        }
    }

    /// Project a world point to pixels.
    pub fn project(&self, p: Vec3) -> Projected {
        let d = p - self.eye;
        let (vx, vy, vz) = (d.dot(self.xaxis), d.dot(self.yaxis), d.dot(self.zaxis));
        let w = vz.max(1e-4);
        let ndc_x = vx * self.sx / w + self.off_x;
        let ndc_y = vy * self.sy / w + self.off_y;
        Projected {
            x: (ndc_x + 1.0) * 0.5 * self.width,
            y: (1.0 - ndc_y) * 0.5 * self.height,
        }
    }

    /// The camera position in world space.
    pub fn eye(&self) -> Vec3 {
        self.eye
    }

    /// Clip-space position of a world point, as the GPU expects it: dividing
    /// by `w` and mapping to the viewport gives [`Camera::project`]. Depth is
    /// unused (painter's order), so `z` is 0.
    pub fn clip(&self, p: Vec3) -> [f32; 4] {
        let d = p - self.eye;
        let (vx, vy, vz) = (d.dot(self.xaxis), d.dot(self.yaxis), d.dot(self.zaxis));
        let w = vz.max(1e-4);
        [vx * self.sx + self.off_x * w, vy * self.sy + self.off_y * w, 0.0, w]
    }

    /// Clip-space position of a pixel (for screen-space geometry).
    pub fn clip_screen(&self, x: f32, y: f32) -> [f32; 4] {
        [x / self.width * 2.0 - 1.0, 1.0 - y / self.height * 2.0, 0.0, 1.0]
    }

    /// Cast a ray through pixel `(px, py)` onto the field plane (z = 0).
    pub fn ray_to_field(&self, px: f32, py: f32) -> Option<(f32, f32)> {
        let ndc_x = px / self.width * 2.0 - 1.0;
        let ndc_y = 1.0 - py / self.height * 2.0;
        let vx = (ndc_x - self.off_x) / self.sx;
        let vy = (ndc_y - self.off_y) / self.sy;
        let dir = self.xaxis * vx + self.yaxis * vy + self.zaxis;
        if dir.z.abs() < 1e-6 {
            return None;
        }
        let t = -self.eye.z / dir.z;
        if t <= 0.0 {
            return None;
        }
        let hit = self.eye + dir * t;
        Some((hit.x, hit.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_inverts_project() {
        let cam = Camera::new(1280.0, 800.0);
        for &(x, y) in &[(1.75, 1.4), (6.15, -1.4), (7.3, 3.3), (0.6, -3.3)] {
            let p = cam.project(v3(x, y, 0.0));
            let (rx, ry) = cam.ray_to_field(p.x, p.y).unwrap();
            assert!((rx - x).abs() < 1e-3 && (ry - y).abs() < 1e-3, "{x},{y} -> {rx},{ry}");
        }
    }

    #[test]
    fn clip_matches_project() {
        let cam = Camera::new(1280.0, 800.0);
        for &p in &[v3(1.75, 1.4, 0.0), v3(6.15, -1.4, 0.3), v3(-1.0, 4.0, 0.0), v3(9.0, -4.0, 0.5)] {
            let [cx, cy, _, w] = cam.clip(p);
            let (x, y) = ((cx / w + 1.0) * 0.5 * 1280.0, (1.0 - cy / w) * 0.5 * 800.0);
            let s = cam.project(p);
            assert!((x - s.x).abs() < 1e-3 && (y - s.y).abs() < 1e-3, "{p:?}: {x},{y} vs {},{}", s.x, s.y);
        }
        let [x, y, _, w] = cam.clip_screen(320.0, 600.0);
        assert_eq!(((x / w + 1.0) * 640.0, (1.0 - y / w) * 400.0), (320.0, 600.0));
    }

    #[test]
    fn player0_is_at_the_bottom() {
        let cam = Camera::new(1280.0, 800.0);
        let near = cam.project(v3(4.0, 2.0, 0.0));
        let far = cam.project(v3(4.0, -2.0, 0.0));
        assert!(near.y > far.y);
        // Field sits right of centre (off-centre projection).
        let centre = cam.project(v3(FIELD_X, 0.0, 0.0));
        assert!(centre.x > 640.0);
    }
}
