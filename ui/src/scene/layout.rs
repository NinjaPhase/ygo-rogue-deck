//! Field geometry, ported from EDOPro (`gframe/materials.cpp` and
//! `ClientField::GetCardDrawCoordinates` in `gframe/client_field.cpp`).
//!
//! Uses EDOPro's non-speed layout without separate pendulum zones, which
//! matches the `field.png` texture. World units: the field quad spans
//! (-1, -4)..(9, 4); one zone is 1.1 x 1.2.

use std::f32::consts::{FRAC_PI_2, PI};

use duel_core::PlayerId;

use super::camera::FIELD_ANGLE;
use super::math::{Mat4, Vec3, v3};

/// An axis-aligned rectangle on the field plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

const fn rect(x1: f32, y1: f32, x2: f32, y2: f32) -> Rect {
    Rect { x1, y1, x2, y2 }
}

impl Rect {
    pub fn min_x(&self) -> f32 {
        self.x1.min(self.x2)
    }
    pub fn max_x(&self) -> f32 {
        self.x1.max(self.x2)
    }
    pub fn min_y(&self) -> f32 {
        self.y1.min(self.y2)
    }
    pub fn max_y(&self) -> f32 {
        self.y1.max(self.y2)
    }
    pub fn center(&self) -> (f32, f32) {
        ((self.x1 + self.x2) * 0.5, (self.y1 + self.y2) * 0.5)
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        (self.min_x()..=self.max_x()).contains(&x) && (self.min_y()..=self.max_y()).contains(&y)
    }
    /// Corners in Irrlicht vertex order (x1,y1) (x2,y1) (x1,y2) (x2,y2).
    pub fn corners(&self, z: f32) -> [Vec3; 4] {
        [
            v3(self.x1, self.y1, z),
            v3(self.x2, self.y1, z),
            v3(self.x1, self.y2, z),
            v3(self.x2, self.y2, z),
        ]
    }
}

/// `vField`: the whole field mat.
pub const FIELD: Rect = rect(-1.0, -4.0, 9.0, 4.0);

/// `vFieldMzone[p][seq]`.
pub fn monster_zone(p: PlayerId, seq: usize) -> Rect {
    let i = seq as f32;
    if p == 0 {
        rect(1.2 + i * 1.1, 0.8, 2.3 + i * 1.1, 2.0)
    } else {
        rect(6.7 - i * 1.1, -0.8, 5.6 - i * 1.1, -2.0)
    }
}

/// `vFieldSzone[..][..][p][seq]` for seq 0..=4.
pub fn spell_zone(p: PlayerId, seq: usize) -> Rect {
    let i = seq as f32;
    if p == 0 {
        rect(1.2 + i * 1.1, 2.0, 2.3 + i * 1.1, 3.2)
    } else {
        rect(6.7 - i * 1.1, -2.0, 5.6 - i * 1.1, -3.2)
    }
}

/// `vFieldDeck[0][p]`.
pub fn deck_zone(p: PlayerId) -> Rect {
    if p == 0 {
        rect(6.9, 2.7, 7.7, 3.9)
    } else {
        rect(1.0, -2.7, 0.2, -3.9)
    }
}

/// `vFieldGrave[1][0][p]`.
pub fn grave_zone(p: PlayerId) -> Rect {
    if p == 0 {
        rect(6.9, 1.4, 7.7, 2.6)
    } else {
        rect(1.0, -1.4, 0.2, -2.6)
    }
}

/// `vFieldRemove[1][0][p]` (unused until banishing exists).
#[allow(dead_code)]
pub fn banished_zone(p: PlayerId) -> Rect {
    if p == 0 {
        rect(6.9, 0.1, 7.7, 1.3)
    } else {
        rect(1.0, -0.1, 0.2, -1.3)
    }
}

/// `vFieldExtra[0][p]` (unused until Extra Decks exist).
#[allow(dead_code)]
pub fn extra_zone(p: PlayerId) -> Rect {
    if p == 0 {
        rect(0.2, 2.7, 1.0, 3.9)
    } else {
        rect(7.7, -2.7, 6.9, -3.9)
    }
}

/// `vFieldSzone[1][0][p][5]`: the field spell zone (unused until Field Spells exist).
#[allow(dead_code)]
pub fn field_spell_zone(p: PlayerId) -> Rect {
    if p == 0 {
        rect(0.2, 1.4, 1.0, 2.6)
    } else {
        rect(7.7, -1.4, 6.9, -2.6)
    }
}

/// Where and how a card quad is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    pub pos: Vec3,
    pub rot: Vec3,
    /// A turn in the card's own plane (radians, anticlockwise seen from
    /// its face), before `rot`: a fanned hand's tilt.
    pub roll: f32,
    /// Draw the back (cover) instead of the face.
    pub face_down: bool,
}

/// A card on the field (`GetCardDrawCoordinates`, non-hand case).
pub fn field_placement(p: PlayerId, zone: Rect, defense: bool, face_down: bool, z: f32) -> Placement {
    let (cx, cy) = zone.center();
    let rz = match (p, defense) {
        (0, false) => 0.0,
        (0, true) => -FRAC_PI_2,
        (_, false) => PI,
        (_, true) => FRAC_PI_2,
    };
    let ry = if face_down {
        if defense { PI + 0.001 } else { PI }
    } else {
        0.0
    };
    Placement {
        pos: v3(cx, cy, 0.01 + z),
        rot: v3(0.0, ry, rz),
        roll: 0.0,
        face_down,
    }
}

/// A fanned hand: the tilt between neighbours (radians), at most
/// `FAN_SPREAD` across the whole hand, and how far a card a step from the
/// middle drops.
const FAN_STEP: f32 = 0.07;
const FAN_SPREAD: f32 = 0.35;
const FAN_ARC: f32 = 0.05;

/// A card in hand (`GetCardDrawCoordinates`, hand case), fanned.
pub fn hand_placement(p: PlayerId, seq: usize, count: usize, face_down: bool, hovered: bool) -> Placement {
    const MAX: usize = 6;
    let seq_f = seq as f32;
    let count_f = count as f32;
    let xoff1 = (5.5 - 0.8 * count_f) / 2.0 + seq_f * 0.8;
    let xoff2 = if count > 1 { seq_f * 4.0 / (count_f - 1.0) } else { 0.0 };
    let (x, y, z) = if p == 0 {
        let x = if count <= MAX { 1.55 + xoff1 } else { 1.9 + xoff2 };
        (x, 4.0, 0.5 + 0.001 * seq_f)
    } else {
        let x = if count <= MAX { 6.25 - xoff1 } else { 5.9 - xoff2 };
        (x, -3.4, 0.5 - 0.001 * seq_f)
    };
    // Fanned: each card tilts away from the middle and drops on an arc.
    let t = seq_f - (count_f - 1.0) / 2.0;
    let step = if count > 1 { (FAN_SPREAD / (count_f - 1.0)).min(FAN_STEP) } else { 0.0 };
    let (roll, drop) = (-t * step, FAN_ARC * (t * step / FAN_STEP).powi(2));
    // Seen from the camera, the human's fan opens upwards and the
    // opponent's downwards: their rolls turn opposite ways on screen.
    let (x, y, roll) = if p == 0 { (x, y + drop, -roll) } else { (x, y - drop, roll) };
    let mut pos = v3(x, y, z);
    if hovered {
        pos.y -= 0.16;
        pos.z += 0.656 - 0.5;
    }
    let rot = if face_down {
        v3(FIELD_ANGLE, PI, 0.0)
    } else {
        v3(-FIELD_ANGLE, 0.0, 0.0)
    };
    Placement { pos, rot, roll, face_down }
}

/// Whether the back of a card at `pl` faces a camera at `eye`: its front
/// normal (local +z) points away from the eye. Mid-flip this decides whether
/// the face or the cover is drawn.
pub fn shows_back(pl: &Placement, eye: Vec3) -> bool {
    let m = Mat4::rotation_translation(pl.rot, pl.pos);
    let normal = m.transform_point(v3(0.0, 0.0, 1.0)) - pl.pos;
    normal.dot(eye - pl.pos) < 0.0
}

/// The card quad (`vCardFront` / `vCardBack`) in world space, with UVs, in
/// Irrlicht vertex order.
pub fn card_quad(pl: &Placement) -> [(Vec3, (f32, f32)); 4] {
    // vCardBack mirrors x so the cover reads correctly after the PI flip.
    let sx = if pl.face_down { -1.0 } else { 1.0 };
    let local = [
        (v3(-0.35 * sx, -0.5, 0.0), (0.0, 0.0)),
        (v3(0.35 * sx, -0.5, 0.0), (1.0, 0.0)),
        (v3(-0.35 * sx, 0.5, 0.0), (0.0, 1.0)),
        (v3(0.35 * sx, 0.5, 0.0), (1.0, 1.0)),
    ];
    let (sin, cos) = pl.roll.sin_cos();
    let m = Mat4::rotation_translation(pl.rot, pl.pos);
    local.map(|(v, uv)| (m.transform_point(v3(v.x * cos - v.y * sin, v.x * sin + v.y * cos, v.z)), uv))
}

/// A square symbol quad (`vSymbol`, ±0.35) centred at `c`, lying on the field.
pub fn symbol_quad(c: Vec3, half: f32) -> [(Vec3, (f32, f32)); 4] {
    [
        (v3(c.x - half, c.y - half, c.z), (0.0, 0.0)),
        (v3(c.x + half, c.y - half, c.z), (1.0, 0.0)),
        (v3(c.x - half, c.y + half, c.z), (0.0, 1.0)),
        (v3(c.x + half, c.y + half, c.z), (1.0, 1.0)),
    ]
}
