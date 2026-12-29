//! EDOPro's 3D duel field, rendered with wgpu (see `gpu.rs`) into a BGRA
//! image for gpui.

pub mod anim;
pub mod camera;
pub mod clash;
pub mod gpu;
pub mod hud;
pub mod layout;
pub mod math;
#[cfg(target_family = "wasm")]
pub mod readback;
#[cfg(target_family = "wasm")]
pub use readback::{on_page, place};
pub mod sprites;
pub mod text;
pub mod textures;

use std::path::Path;
use duel_core::plat::time::Instant;

use duel_core::state::{MONSTER_ZONES, SPELL_TRAP_ZONES};
use duel_core::{CardId, CardRef, Duel, Location, PlayerId};

use anim::{AnimKey, Animator, PLAY};
use camera::Camera;
use gpu::{Canvas, DrawItem, Gpu, TexId};
use layout::{Placement, Rect};
use math::{Vec3, v3};
use hud::{Hud, HudEffect};
use text::Font;
use textures::Textures;

/// Whether the duel's field is drawn on the page under the game (only in a
/// browser: see `readback`), so nothing opaque may lie under the panels.
#[cfg(not(target_family = "wasm"))]
pub fn on_page() -> bool {
    false
}

/// Show the field's canvas, moved by `at`, or hide it (only in a browser).
#[cfg(not(target_family = "wasm"))]
pub fn place(_: Option<(f32, f32)>) {}

/// The human player's seat (bottom of the screen).
pub const HUMAN: PlayerId = 0;

const SELECTABLE: [u8; 4] = [255, 214, 64, 255];
const SELECTED: [u8; 4] = [90, 200, 255, 255];
const HOVER_FILL: [u8; 4] = [255, 255, 255, 56];
/// Over a hand card that can't be picked now.
const DIM_FILL: [u8; 4] = [0, 0, 0, 150];
/// EDOPro's `DUELFIELD_HIGHLIGHTING_CARD_OUTLINE` and `DUELFIELD_ATTACK_ARROW`.
const HIGHLIGHT: [u8; 4] = [0, 255, 255, 255];
const ARROW: [u8; 4] = [0, 255, 0, 128];
/// Peak height of the attack arrow (EDOPro `GenArrow`: z = 2(1 - y^2)).
const ARROW_HEIGHT: f32 = 2.0;
const ARROW_HALF_WIDTH: f32 = 0.1;
/// Where a direct attack points (EDOPro `MSG_ATTACK`).
const DIRECT_X: f32 = 3.95;
const DIRECT_Y: f32 = 3.5;
/// Seconds for the bright pulse to run the length of the arrow.
const ARROW_PULSE: f32 = 0.5;
/// Activation glow spin, radians per second (EDOPro `act_rot`).
const ACT_SPIN: f32 = 1.2;
const ACT_HALF: f32 = 0.7;
const OUTLINE_WIDTH: f32 = 2.5;
/// How strongly a Field Spell's art shows under the zones (`field_underlay`).
const FIELD_UNDERLAY_ALPHA: f32 = 0.55;

/// The controller's highlight: the theme's blue, bolder than the others.
const PAD_FOCUS: [u8; 4] = [59, 130, 246, 255];
/// Targets to choose for an equip or other targeted effect: a yellow glow
/// pulsing this many times a second.
const TARGET_PULSE_HZ: f32 = 1.5;
const PAD_FOCUS_WIDTH: f32 = 4.0;

/// What to draw on top of the duel state.
pub struct View<'a> {
    pub duel: &'a Duel,
    pub hover: Option<CardRef>,
    /// Cards/zones the player may click now (dashed outline).
    pub selectable: &'a [CardRef],
    /// Cards already chosen (solid outline).
    pub selected: &'a [CardRef],
    /// The human's hand cards are being picked (a discard): a card is
    /// inactive (dimmed when it can't be chosen), hovered (raised, outlined)
    /// or selected (kept raised, outlined), with no dashed outlines.
    pub hand_pick: bool,
    /// While picking from the hand: its pickable cards pulse (an effect's
    /// targets) rather than light up only when pointed at.
    pub hand_flash: bool,
    /// The human's monsters that can attack now (or are choosing an attack
    /// target): each shows the attack marker.
    pub attackers: &'a [CardRef],
    /// The card or zone the controller highlights.
    pub pad_focus: Option<CardRef>,
    /// Seconds since a target choice started: the selectable zones glow
    /// yellow, pulsing (equips and other targeted effects).
    pub target_pulse: Option<f32>,
    /// Effects drawn on the field (attack arrow, activation glow, cards
    /// fading out).
    pub fx: FxView,
    /// The HUD drawn over the field, if any.
    pub hud: Option<Hud>,
    /// Physical pixels per logical pixel (the HUD is laid out in logical).
    pub scale: f32,
}

/// The field part of the effects playing now (see `crate::fx`).
#[derive(Debug, Clone, Default)]
pub struct FxView {
    /// Attacker, defender (`None`: direct attack).
    pub arrow: Option<(CardRef, Option<CardRef>)>,
    /// The battle or Summon playing: its cards are drawn by [`clash`],
    /// over the field.
    pub clash: Option<clash::ClashView>,
    /// Effect damage or LP gained playing, and ms into it.
    pub life: Option<(crate::fx::Life, f32)>,
    /// A zone whose card is being activated.
    pub glow: Option<CardRef>,
    /// Cards still shown in zones they left (destroyed, or resolved
    /// spells waiting to go to the graveyard).
    pub ghosts: Vec<crate::fx::Ghost>,
    /// Per player, graveyard cards that haven't arrived yet.
    pub grave_pending: [Vec<CardId>; 2],
    /// Banished cards still on their way (see `grave_pending`).
    pub banish_pending: [Vec<CardId>; 2],
    /// Per player, drawn cards still on their way out of the Deck, as
    /// `(card, nth)`: left out of the hand until they start flying.
    pub draw_pending: [Vec<(CardId, usize)>; 2],
    /// Per player, discarded cards still drawn in the hand till their
    /// discard plays, as `(card, hand index before, nth)`.
    pub hand_held: [Vec<(CardId, usize, usize)>; 2],
    /// Cards about to be shown big (showcases, Summons): their
    /// full-size faces are drawn ahead.
    pub upcoming: Vec<CardId>,
    /// Zones whose card is still to arrive: left empty until its Summon or
    /// Set plays.
    pub summon_pending: Vec<CardRef>,
    /// Monsters drawn as they were until their turn plays: (zone, defense,
    /// face down).
    pub held: Vec<(CardRef, bool, bool)>,
    /// Players whose Field Spell is still being activated: their side of
    /// the field keeps its old look (that Field Spell's) until it has.
    pub field_pending: Vec<(PlayerId, Option<CardId>)>,
    /// A side's old field going (a new one was negated): what is left of it.
    pub field_fade: Option<(PlayerId, f32)>,
    /// What stands on the field's cards: equip badges, strings, wiring.
    pub standing: clash::alter::Standing,
    /// Seconds into the current effect (animates the arrow and glow).
    pub time: f32,
    /// Cards whose counters or timers are changing, 0..1 through it: each
    /// pops (a bigger copy over it, a white flash).
    pub pops: Vec<(CardRef, f32)>,
    /// The chain waiting on the field.
    pub chain: Vec<crate::fx::LinkView>,
    /// A Field Spell's wave: whose, and how far it has run from their
    /// Field Zone. Their new field shows behind it.
    pub wave: Option<(PlayerId, f32)>,
    /// Narrow Gate's shutters are still to come down; the one shaking, and
    /// for how many ms.
    pub shutting: bool,
    pub rattle: Option<(CardRef, f32)>,
}

/// Where an attack arrow ends: the defender's zone, or the defending
/// player's side for a direct attack.
pub(crate) fn arrow_ends(from: CardRef, to: Option<CardRef>) -> (Vec3, Vec3) {
    let centre = |r: CardRef| {
        let (x, y) = zone_rect(r).expect("monster zone").center();
        v3(x, y, 0.02)
    };
    let a = centre(from);
    let b = match to {
        Some(t) => centre(t),
        None => v3(DIRECT_X, if from.player == HUMAN { -DIRECT_Y } else { DIRECT_Y }, 0.02),
    };
    (a, b)
}

/// The arrow's path at `s` (0 = attacker, 1 = target): a parabola rising
/// to `ARROW_HEIGHT` midway, as EDOPro's `GenArrow`.
fn arrow_point(a: Vec3, b: Vec3, s: f32) -> Vec3 {
    let y = 2.0 * s - 1.0;
    let mut p = a + (b - a) * s;
    p.z += ARROW_HEIGHT * (1.0 - y * y);
    p
}

/// Quads (Irrlicht order) of the arrow between path fractions `s0..s1`,
/// with a head at `s1` when `head`.
fn arrow_quads(a: Vec3, b: Vec3, s0: f32, s1: f32, head: bool) -> Vec<[Vec3; 4]> {
    const STEPS: usize = 24;
    let d = b - a;
    let len = (d.x * d.x + d.y * d.y).sqrt().max(1e-4);
    let side = v3(-d.y / len, d.x / len, 0.0);
    let head_len = 0.12;
    let body_end = if head { (s1 - head_len).max(s0) } else { s1 };
    let n = ((STEPS as f32 * (body_end - s0)).ceil() as usize).max(1);
    let at = |s: f32, w: f32| {
        let p = arrow_point(a, b, s);
        (p + side * w, p - side * w)
    };
    let mut out = Vec::new();
    for i in 0..n {
        let (u0, u1) = (s0 + (body_end - s0) * i as f32 / n as f32, s0 + (body_end - s0) * (i + 1) as f32 / n as f32);
        let (l0, r0) = at(u0, ARROW_HALF_WIDTH);
        let (l1, r1) = at(u1, ARROW_HALF_WIDTH);
        out.push([l0, r0, l1, r1]);
    }
    if head && s1 > body_end {
        let (l0, r0) = at(body_end, ARROW_HALF_WIDTH * 2.0);
        let tip = arrow_point(a, b, s1);
        out.push([l0, r0, tip, tip]);
    }
    out
}

/// A card played from a hand onto the field (or straight to the graveyard),
/// recorded by the battle so the scene can fly it there.
#[derive(Debug, Clone, PartialEq)]
pub struct Play {
    pub player: PlayerId,
    pub card: CardId,
    /// Copies of `card` before it in the hand (its hand animation key).
    pub nth: usize,
    pub hand_idx: usize,
    pub hand_len: usize,
    /// Where it landed: a monster/spell-trap zone, or the graveyard.
    pub to: CardRef,
}

/// The scene, drawn.
pub struct Frame {
    /// The field, its effects and the HUD: under the duel screen's panels.
    pub field: Canvas,
    /// The overlayer, only while something is on it: a clear frame to lay
    /// over the panels (the card info on the left covers the field's edge),
    /// for effects that take the whole screen.
    pub over: Option<Canvas>,
    /// Cards are still moving: another frame should follow.
    pub moving: bool,
}

pub struct Renderer {
    gpu: Gpu,
    pub textures: Textures,
    animator: Animator,
    font: Font,
    /// The sprite layer's generated textures (see `sprites`).
    fx: Option<sprites::FxTextures>,
    /// The card last played from a hand: where it went, and where it was
    /// drawn in the hand (its Summon or Set starts there).
    left_hand: Option<(CardRef, Placement)>,
    /// The cards of the [`crate::fx::Travel`] playing that left a hand, and
    /// where they were drawn there.
    left_for_pile: Vec<(crate::fx::Ghost, Placement)>,
}

/// The field rectangle of a zone reference, if it has one.
pub fn zone_rect(r: CardRef) -> Option<Rect> {
    Some(match r.loc {
        Location::Monster => layout::monster_zone(r.player, r.idx),
        Location::SpellTrap => layout::spell_zone(r.player, r.idx),
        Location::Grave => layout::grave_zone(r.player),
        Location::Deck => layout::deck_zone(r.player),
        Location::FieldZone => layout::field_spell_zone(r.player),
        Location::Banished => layout::banished_zone(r.player),
        Location::Extra => layout::extra_zone(r.player),
        // Hands and sigils aren't on the field.
        Location::Hand | Location::Sigil => return None,
    })
}

/// The animation slot of a player's graveyard top card.
fn grave_ref(p: PlayerId) -> CardRef {
    CardRef::new(p, Location::Grave, 0)
}

/// The animation slot of a player's banished pile's top card.
fn banished_ref(p: PlayerId) -> CardRef {
    CardRef::new(p, Location::Banished, 0)
}

/// The hands the human can see: their own, and the opponent's while it is
/// revealed (The Eye of Truth, Respect Play).
fn shown_hands(duel: &Duel) -> Vec<PlayerId> {
    let mut out = vec![HUMAN];
    if duel.hand_revealed(1 - HUMAN) {
        out.push(1 - HUMAN);
    }
    out
}

/// A hand card's place: raised while hovered or `lifted` (selected).
fn hand_placement(duel: &Duel, r: CardRef, hover: Option<CardRef>, lifted: &[CardRef]) -> Placement {
    let count = duel.players[r.player].hand.len();
    // The Eye of Truth, Respect Play: the opponent's hand is shown.
    let hidden = r.player != HUMAN && !duel.hand_revealed(r.player);
    layout::hand_placement(r.player, r.idx, count, hidden, hover == Some(r) || lifted.contains(&r))
}

fn quad_points(q: [(Vec3, (f32, f32)); 4]) -> [Vec3; 4] {
    q.map(|(v, _)| v)
}

/// Whether `(x, y)` lies inside the convex screen quad (Irrlicht order).
fn in_screen_quad(cam: &Camera, quad: [Vec3; 4], x: f32, y: f32) -> bool {
    let p = quad.map(|v| {
        let s = cam.project(v);
        (s.x, s.y)
    });
    let poly = [p[0], p[1], p[3], p[2]];
    let mut sign = 0.0f32;
    for i in 0..4 {
        let (a, b) = (poly[i], poly[(i + 1) % 4]);
        let cross = (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
        if cross.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    true
}

/// The part of `[x0, y0, x1, y1]` within `r` of `c`, as a convex polygon.
fn within([x0, y0, x1, y1]: [f32; 4], c: (f32, f32), r: f32) -> Vec<(f32, f32)> {
    let mut pts: Vec<(f32, f32)> = (0..96).map(|i| (i as f32 / 48.0 * std::f32::consts::PI).sin_cos()).map(|(s, co)| (c.0 + co * r, c.1 + s * r)).collect();
    // How far inside each side.
    let sides: [&dyn Fn((f32, f32)) -> f32; 4] = [&|p| p.0 - x0, &|p| x1 - p.0, &|p| p.1 - y0, &|p| y1 - p.1];
    for side in sides {
        let mut out = Vec::new();
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            let (da, db) = (side(a), side(b));
            if da >= 0.0 {
                out.push(a);
            }
            if da * db < 0.0 {
                let k = da / (da - db);
                out.push((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k));
            }
        }
        pts = out;
    }
    pts
}

/// The rest of that rectangle, outside the circle (whose centre is to the
/// left or right of it), in thin slices.
fn beyond([x0, y0, x1, y1]: [f32; 4], c: (f32, f32), r: f32) -> Vec<Vec<(f32, f32)>> {
    const N: usize = 64;
    // How far the circle reaches across at `y`.
    let edge = |y: f32| {
        let w = (r * r - (y - c.1).powi(2)).max(0.0).sqrt();
        if c.0 < x0 { (c.0 + w).clamp(x0, x1) } else { (c.0 - w).clamp(x0, x1) }
    };
    let far = if c.0 < x0 { x1 } else { x0 };
    (0..N)
        .map(|i| [i, i + 1].map(|k| y0 + (y1 - y0) * k as f32 / N as f32))
        .map(|[a, b]| vec![(edge(a), a), (far, a), (far, b), (edge(b), b)])
        .filter(|q| q[0].0 != far || q[3].0 != far)
        .collect()
}

/// Turns the duel state into draw items, in painter's order.
struct Builder<'a> {
    cam: &'a Camera,
    t: &'a Textures,
    anim: &'a mut Animator,
    now: Instant,
    items: Vec<DrawItem>,
}

impl Builder<'_> {
    fn quad(&mut self, corners: [(Vec3, (f32, f32)); 4], tex: TexId) {
        self.items.push(DrawItem::Quad { corners, tex, alpha: 1.0 });
    }

    /// A face-up Field Spell's artwork stretched under the Monster and
    /// Spell & Trap Zones, dimmed so the zones and cards stay readable. With
    /// one on each side, each covers its owner's half.
    fn field_underlay(&mut self, view: &View) {
        let now = |p: PlayerId| view.duel.players[p].field_zone.as_ref().filter(|f| f.position.is_face_up()).map(|f| (p, f.card));
        let was = |p: PlayerId| match view.fx.field_pending.iter().find(|w| w.0 == p) {
            Some(&(_, over)) => over.map(|card| (p, card)),
            None => now(p),
        };
        let old: Vec<(PlayerId, CardId)> = (0..2).filter_map(was).collect();
        // Behind the wave, the whole field is as it will be.
        let new: Vec<(PlayerId, CardId)> = view.fx.wave.map_or_else(Vec::new, |(w, _)| (0..2).filter_map(|p| if p == w { now(p) } else { was(p) }).collect());
        // Both players' zones: x from the leftmost to the rightmost zone,
        // y from the opponent's back row to the human's.
        let (x1, x2) = (layout::monster_zone(0, 0).min_x(), layout::monster_zone(0, MONSTER_ZONES - 1).max_x());
        let (y1, y2) = (layout::spell_zone(1, 0).min_y(), layout::spell_zone(0, 0).max_y());
        let mid = (y1 + y2) / 2.0;
        let each = old.iter().map(|&a| (a, old.len(), false)).chain(new.iter().map(|&a| (a, new.len(), true)));
        for ((p, card), sides, behind) in each {
            let (ya, yb) = match (sides, p) {
                (1, _) => (y1, y2),
                (_, 0) => (mid, y2),
                _ => (y1, mid),
            };
            // The art box on a face (card_face::ART), cropped to fill the
            // area without stretching.
            let (ax, ay, aw) = card_face::ART;
            let (fw, fh) = (card_face::WIDTH as f32, card_face::HEIGHT as f32);
            let (mut u1, mut v1) = (ax as f32 / fw, ay as f32 / fh);
            let (mut u2, mut v2) = (u1 + aw as f32 / fw, v1 + aw as f32 / fh);
            let (area, art) = ((x2 - x1) / (yb - ya), 1.0);
            if area > art {
                let cut = (v2 - v1) * (1.0 - art / area) / 2.0;
                (v1, v2) = (v1 + cut, v2 - cut);
            } else {
                let cut = (u2 - u1) * (1.0 - area / art) / 2.0;
                (u1, u2) = (u1 + cut, u2 - cut);
            }
            let z = 0.001;
            if let Some((p, r)) = view.fx.wave {
                let c = layout::field_spell_zone(p).center();
                let area = [x1, ya, x2, yb];
                let parts = if behind { vec![within(area, c, r)] } else { beyond(area, c, r) };
                let (cam, tex) = (self.cam, self.t.full_or_card(card));
                let at = |v: f32, a: f32, b: f32| (v - a) / (b - a);
                for part in parts.into_iter().filter(|q| q.len() > 2) {
                    let verts = part.iter().map(|&(x, y)| (cam.clip(v3(x, y, z)), [u1 + (u2 - u1) * at(x, x1, x2), v1 + (v2 - v1) * at(y, ya, yb)])).collect();
                    self.items.push(DrawItem::Poly { verts, tex: Some(tex), tint: [1.0, 1.0, 1.0, FIELD_UNDERLAY_ALPHA], blend: gpu::Blend::Normal });
                }
                continue;
            }
            self.items.push(DrawItem::Quad {
                corners: [
                    (v3(x1, ya, z), (u1, v1)),
                    (v3(x2, ya, z), (u2, v1)),
                    (v3(x1, yb, z), (u1, v2)),
                    (v3(x2, yb, z), (u2, v2)),
                ],
                tex: self.t.full_or_card(card),
                alpha: FIELD_UNDERLAY_ALPHA * view.fx.field_fade.filter(|f| f.0 == p).map_or(1.0, |f| f.1),
            });
        }
    }

    /// A card at `place` with no animation.
    fn still_card(&mut self, place: Placement, face: TexId, back: TexId) {
        self.quad(layout::card_quad(&place), if place.face_down { back } else { face });
    }

    /// A card eased towards `target`. The cover is drawn whenever its back
    /// faces the camera, so a flip shows the face turning over. Returns the
    /// drawn quad.
    fn card(&mut self, key: AnimKey, target: Placement, face: TexId, back: TexId) -> [Vec3; 4] {
        let mut place = self.anim.place(key, target, self.now);
        place.face_down = layout::shows_back(&place, self.cam.eye());
        let quad = layout::card_quad(&place);
        self.quad(quad, if place.face_down { back } else { face });
        quad_points(quad)
    }

    /// A card whose counters or timer are changing: a bigger copy over it
    /// swells and settles, with a white flash (the mockup's 1.2x pop).
    fn pop(&mut self, view: &View, r: CardRef, quad: [Vec3; 4], face: TexId) {
        let Some(&(_, k)) = view.fx.pops.iter().find(|(p, _)| *p == r) else { return };
        let b = hud::bump(k, 0.04, 0.26);
        if b <= 0.0 {
            return;
        }
        let c = quad.iter().fold(v3(0.0, 0.0, 0.0), |a, &v| a + v) * 0.25;
        let grow = 1.0 + 0.2 * b;
        let uv = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
        let corners = [0, 1, 2, 3].map(|i| {
            let v = quad[i];
            (v3(c.x + (v.x - c.x) * grow, c.y + (v.y - c.y) * grow, v.z + 0.05 * b), uv[i])
        });
        self.items.push(DrawItem::Quad { corners, tex: face, alpha: 1.0 });
        self.items.push(DrawItem::Fill { corners: quad_points(corners), rgba: [255, 255, 255, (150.0 * b) as u8] });
    }

    fn outline(&mut self, corners: [Vec3; 4], rgba: [u8; 4], dashed: bool) {
        self.items.push(DrawItem::Outline {
            corners,
            rgba,
            width: OUTLINE_WIDTH,
            dashed,
        });
    }

    fn pad_outline(&mut self, corners: [Vec3; 4]) {
        self.items.push(DrawItem::Outline {
            corners,
            rgba: PAD_FOCUS,
            width: PAD_FOCUS_WIDTH,
            dashed: false,
        });
    }

    // Seats and zones are indexed alongside other per-seat state.
    #[allow(clippy::needless_range_loop)]
    fn build(mut self, view: &View) -> Vec<DrawItem> {
        let (t, duel) = (self.t, view.duel);
        self.items.push(DrawItem::Background { tex: t.bg });
        let field = layout::FIELD.corners(0.0);
        let uv = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];
        self.quad([0, 1, 2, 3].map(|i| (field[i], uv[i])), t.field);
        self.field_underlay(view);

        // Activation glow under the activated card (EDOPro `tAct`).
        if let Some(r) = view.fx.glow
            && let Some(rect) = zone_rect(r)
        {
            let (cx, cy) = rect.center();
            let (sin, cos) = (view.fx.time * ACT_SPIN).sin_cos();
            let corner = |x: f32, y: f32| v3(cx + x * cos - y * sin, cy + x * sin + y * cos, 0.004);
            let h = ACT_HALF;
            self.quad(
                [
                    (corner(-h, -h), (0.0, 0.0)),
                    (corner(h, -h), (1.0, 0.0)),
                    (corner(-h, h), (0.0, 1.0)),
                    (corner(h, h), (1.0, 1.0)),
                ],
                t.act,
            );
        }

        // Hovered empty-or-occupied zone highlight.
        if let Some(r) = view.hover
            && let Some(rect) = zone_rect(r)
        {
            self.items.push(DrawItem::Fill {
                corners: rect.corners(0.005),
                rgba: HOVER_FILL,
            });
        }
        // The zones shut (Narrow Gate, Backdraft, Scorch Mark), under a
        // card already there.
        if !view.fx.shutting {
            let zones: Vec<CardRef> = (0..2)
                .flat_map(|p| {
                    let shut = duel.shut_zones(p);
                    (0..5).flat_map(move |z| [CardRef::monster(p, z), CardRef::spell_trap(p, z)].into_iter().zip(shut).filter(move |(_, bits)| bits & (1 << z) != 0).map(|(r, _)| r))
                })
                .collect();
            self.items.extend(clash::sigil::own::shutters(&zones, view.fx.rattle, self.cam, t, t.disc));
        }

        // Drawn by the effect playing, or not there till its own plays.
        let away = |r: CardRef| view.fx.summon_pending.contains(&r) || view.fx.clash.as_ref().is_some_and(|c| c.draws(r));
        for p in 0..2 {
            let pl = &duel.players[p];
            let cover = if p == HUMAN { t.cover } else { t.cover_opponent };
            // Deck: a face-down stack (upside down, its top card face-up:
            // Convulsion of Nature).
            if !pl.deck.is_empty() {
                let z = 0.01 * (pl.deck.len() as f32 / 8.0).min(5.0);
                match duel.deck_top_shown(p) {
                    Some(top) => self.still_card(layout::field_placement(p, layout::deck_zone(p), false, false, z), t.card(top), cover),
                    None => self.still_card(layout::field_placement(p, layout::deck_zone(p), false, true, z), cover, cover),
                }
            }
            // Extra Deck: face-down too.
            if !pl.extra.is_empty() {
                let z = 0.01 * (pl.extra.len() as f32 / 8.0).min(2.0);
                let place = layout::field_placement(p, layout::extra_zone(p), false, true, z);
                self.still_card(place, cover, cover);
            }
            // Graveyard: top card face-up (animated, so plays can land
            // here), over the card under it (still there while the top one
            // flies in).
            let (top, under) = pile_top(&pl.graveyard, &view.fx.grave_pending[p]);
            if let Some(under) = under {
                self.still_card(layout::field_placement(p, layout::grave_zone(p), false, false, 0.0), t.card(under), cover);
            }
            if let Some(top) = top {
                let place = layout::field_placement(p, layout::grave_zone(p), false, false, 0.0);
                self.card(AnimKey::Field(grave_ref(p), top), place, t.card(top), cover);
            }
            // Banished: the same, in the slot above the GY.
            // The face-down ones (Different Dimension Capsule) show their
            // back.
            let hidden = |c: CardId| (0..pl.banished.len()).any(|i| pl.banished[i] == c && duel.banished_face_down(CardRef::new(p, Location::Banished, i)));
            let (top, under) = pile_top(&pl.banished, &view.fx.banish_pending[p]);
            if let Some(under) = under {
                self.still_card(layout::field_placement(p, layout::banished_zone(p), false, hidden(under), 0.0), t.card(under), cover);
            }
            if let Some(top) = top {
                let place = layout::field_placement(p, layout::banished_zone(p), false, hidden(top), 0.0);
                self.card(AnimKey::Field(banished_ref(p), top), place, t.card(top), cover);
            }
            if let Some(f) = pl.field_zone.as_ref().filter(|_| !away(CardRef::field_zone(p))) {
                // A Set Field Spell is face-down.
                let place = layout::field_placement(p, layout::field_spell_zone(p), false, !f.position.is_face_up(), 0.0);
                self.card(AnimKey::Field(CardRef::field_zone(p), f.card), place, t.card(f.card), cover);
            }
            for z in 0..SPELL_TRAP_ZONES {
                let Some(st) = pl.spell_traps[z].as_ref().filter(|_| !away(CardRef::spell_trap(p, z))) else { continue };
                let r = CardRef::spell_trap(p, z);
                let face_down = view.fx.held.iter().find(|(h, ..)| *h == r).map_or(!st.position.is_face_up(), |h| h.2);
                let place = layout::field_placement(p, layout::spell_zone(p, z), false, face_down, 0.0);
                let quad = self.card(AnimKey::Field(CardRef::spell_trap(p, z), st.card), place, t.card(st.card), cover);
                self.pop(view, CardRef::spell_trap(p, z), quad, t.card(st.card));
            }
            for z in 0..MONSTER_ZONES {
                let Some(m) = &pl.monsters[z] else { continue };
                let r = CardRef::monster(p, z);
                if away(r) {
                    continue;
                }
                let (defense, face_down) = match view.fx.held.iter().find(|(h, ..)| *h == r) {
                    Some(&(_, d, f)) => (d, f),
                    None => (!m.position.is_attack(), !m.position.is_face_up()),
                };
                let place = layout::field_placement(p, layout::monster_zone(p, z), defense, face_down, 0.0);
                let face = t.card_on_field(m.card, m.token_from);
                let quad = self.card(AnimKey::Field(r, m.card), place, face, cover);
                self.pop(view, r, quad, face);
            }
        }

        // Cards that left the field, still shown in their zones until they
        // fly to the graveyard (animated: a spell played from the hand lands
        // here first).
        // Those leaving a GY are stacked on it, the next to go on top.
        let (in_grave, on_field): (Vec<&crate::fx::Ghost>, Vec<&crate::fx::Ghost>) = view.fx.ghosts.iter().partition(|g| g.at.loc == Location::Grave);
        for g in on_field.into_iter().chain(in_grave.into_iter().rev()) {
            let Some(rect) = zone_rect(g.at) else { continue };
            if view.fx.clash.as_ref().is_some_and(|c| c.draws(g.at)) {
                continue;
            }
            let p = g.at.player;
            // One flipped by the attack that destroys it: face-down till
            // its turn plays.
            let (defense, face_down) = view.fx.held.iter().find(|(h, ..)| *h == g.at).map_or((g.defense, g.face_down), |&(_, d, f)| (d, f));
            let place = layout::field_placement(p, rect, defense, face_down, 0.0);
            let cover = if p == HUMAN { t.cover } else { t.cover_opponent };
            self.card(AnimKey::Field(g.at, g.card), place, t.card_on_field(g.card, g.token_from), cover);
        }

        // The activated card's highlight (EDOPro `is_highlighting`).
        if let Some(r) = view.fx.glow
            && let Some(rect) = zone_rect(r)
        {
            self.outline(rect.corners(0.03), HIGHLIGHT, false);
        }

        // Targets to choose glow yellow, pulsing.
        if let Some(t) = view.target_pulse {
            let wave = 0.5 + 0.5 * (t * TARGET_PULSE_HZ * std::f32::consts::TAU).sin();
            let fill = [SELECTABLE[0], SELECTABLE[1], SELECTABLE[2], (40.0 + 90.0 * wave) as u8];
            for &r in view.selectable {
                if let Some(rect) = zone_rect(r).filter(|_| r.loc != Location::Hand) {
                    self.items.push(DrawItem::Fill {
                        corners: rect.corners(0.025),
                        rgba: fill,
                    });
                }
            }
        }
        // Selection outlines on the field.
        let pulsing = view.target_pulse.is_some();
        for (list, color, dashed) in [(view.selectable, SELECTABLE, !pulsing), (view.selected, SELECTED, false)] {
            for &r in list {
                if r.loc == Location::Hand {
                    continue;
                }
                if let Some(rect) = zone_rect(r) {
                    self.outline(rect.corners(0.02), color, dashed);
                }
            }
        }
        if let Some(r) = view.pad_focus
            && let Some(rect) = zone_rect(r)
        {
            self.pad_outline(rect.corners(0.035));
        }
        // The attack arrow: a faint line from attacker to target, with a
        // bright pulse running along it (EDOPro `GenArrow` / `attack_sv`).
        if let Some((from, to)) = view.fx.arrow {
            let (a, b) = arrow_ends(from, to);
            let faint = [ARROW[0], ARROW[1], ARROW[2], ARROW[3] / 2];
            for corners in arrow_quads(a, b, 0.0, 1.0, true) {
                self.items.push(DrawItem::Fill { corners, rgba: faint });
            }
            let front = ((view.fx.time / ARROW_PULSE).fract() * 1.3).min(1.0);
            let back = (front - 0.35).max(0.0);
            if front > back {
                for corners in arrow_quads(a, b, back, front, true) {
                    self.items.push(DrawItem::Fill { corners, rgba: ARROW });
                }
            }
        }
        for &a in view.attackers {
            if let Some(rect) = zone_rect(a) {
                let (cx, cy) = rect.center();
                self.quad(layout::symbol_quad(v3(cx, cy, 0.05), 0.35), t.attack);
            }
        }

        // Hands: opponent's face-down, then ours (drawn last, on top).
        for p in [1 - HUMAN, HUMAN] {
            let hand = &duel.players[p].hand;
            let mut copies: Vec<(CardId, usize)> = Vec::new();
            let mut keyed: Vec<(usize, CardId, usize)> = hand
                .iter()
                .enumerate()
                .map(|(i, &id)| {
                    let nth = match copies.iter_mut().find(|(c, _)| *c == id) {
                        Some((_, n)) => {
                            *n += 1;
                            *n
                        }
                        None => {
                            copies.push((id, 0));
                            0
                        }
                    };
                    (i, id, nth)
                })
                // Drawn cards wait in the Deck until their flight starts.
                .filter(|&(_, id, nth)| !view.fx.draw_pending[p].contains(&(id, nth)))
                .collect();
            // Discards not yet played stay in their places (index
            // `usize::MAX`: not a card of the hand now).
            let mut held = view.fx.hand_held[p].clone();
            held.sort_by_key(|&(_, i, _)| i);
            for &(id, i, nth) in &held {
                keyed.insert(i.min(keyed.len()), (usize::MAX, id, nth));
            }
            let shown = keyed.len();
            for (slot, &(i, id, nth)) in keyed.iter().enumerate() {
                // Its effect is being activated: up over the field.
                let was = CardRef::hand(p, held.iter().find(|&&(c, _, n)| i == usize::MAX && (c, n) == (id, nth)).map_or(i, |h| h.1));
                if view.fx.clash.as_ref().is_some_and(|c| c.lifts(was, i == usize::MAX)) {
                    continue;
                }
                if i == usize::MAX {
                    let hidden = p != HUMAN && !duel.hand_revealed(p);
                    let target = layout::hand_placement(p, slot, shown, hidden, false);
                    let back = if p == HUMAN { t.cover } else { t.cover_opponent };
                    self.card(AnimKey::Hand(p, id, nth), target, t.card(id), back);
                    continue;
                }
                let r = CardRef::hand(p, i);
                let picking = view.hand_pick && p == HUMAN;
                let lifted = if picking { view.selected } else { &[] };
                let target = if shown == hand.len() {
                    hand_placement(duel, r, view.hover, lifted)
                } else {
                    let hidden = p != HUMAN && !duel.hand_revealed(p);
                    layout::hand_placement(p, slot, shown, hidden, view.hover == Some(r) || lifted.contains(&r))
                };
                let back = if p == HUMAN { t.cover } else { t.cover_opponent };
                let quad = self.card(AnimKey::Hand(p, id, nth), target, t.card(id), back);
                let can = view.selectable.contains(&r);
                if picking {
                    // Inactive: dimmed if it can't be chosen. Hovered: lit.
                    // Selected: the outline below.
                    if !can && !view.selected.contains(&r) {
                        self.items.push(DrawItem::Fill { corners: quad, rgba: DIM_FILL });
                    } else if can && view.hover == Some(r) {
                        self.outline(quad, SELECTABLE, false);
                    } else if can && view.hand_flash && !view.selected.contains(&r) {
                        self.outline(quad, SELECTABLE, true);
                    }
                } else if can {
                    self.outline(quad, SELECTABLE, true);
                }
                if view.selected.contains(&r) {
                    self.outline(quad, SELECTED, false);
                }
                if view.pad_focus == Some(r) {
                    self.pad_outline(quad);
                }
            }
        }
        self.anim.sweep();
        self.items
    }
}

/// Where `play`'s card was last drawn in the hand.
fn play_start(anim: &Animator, play: &Play, now: Instant) -> Placement {
    let p = play.player;
    anim.current(AnimKey::Hand(p, play.card, play.nth), now)
        .unwrap_or_else(|| layout::hand_placement(p, play.hand_idx, play.hand_len, p != HUMAN, false))
}

/// Start `play`'s flight from where its card was last drawn in the hand.
fn start_play(anim: &mut Animator, play: &Play, now: Instant) {
    let p = play.player;
    let from = play_start(anim, play, now);
    let to = match play.to.loc {
        Location::Grave => grave_ref(p),
        _ => play.to,
    };
    anim.start_from(AnimKey::Field(to, play.card), from, PLAY, now);
}

/// Where a drawn card leaves from: the top of its owner's Deck pile, face
/// down.
fn deck_top(p: PlayerId) -> Placement {
    let mut place = layout::field_placement(p, layout::deck_zone(p), false, true, 0.04);
    // The opponent's pile is turned to face them; their hand isn't, and a
    // half-spin on the way would look odd.
    place.rot.z = 0.0;
    place
}

/// Start a drawn card's flight from the Deck (or a card returned to the
/// hand: from its field zone) to its hand slot, with the rest of that hand
/// sliding over in step.
fn start_draw(anim: &mut Animator, d: &crate::fx::Drawn, now: Instant) {
    let key = AnimKey::Hand(d.player, d.card, d.nth);
    let (from, motion) = match d.from {
        None => (deck_top(d.player), anim::DRAW),
        Some(g) if g.at.loc == Location::Deck => (if g.aloft { clash::sigil::own::over_circle(g.at) } else { clash::sigil::work::stood_up(g.at) }, anim::DRAW),
        Some(g) if matches!(g.at.loc, Location::Grave | Location::Banished) => (over_pile(g.at), anim::FLOAT),
        Some(g) => {
            let mut from = zone_rect(g.at).map_or_else(|| deck_top(d.player), |rect| layout::field_placement(g.at.player, rect, g.defense, g.face_down, 0.0));
            // Spinning as it goes.
            from.roll += 2.0 * std::f32::consts::TAU;
            (from, anim::THROWN)
        }
    };
    anim.shift_hand(d.player, key, anim::hand_shift(motion));
    anim.start_from(key, from, motion, now);
}

/// Where a card raised out of `pile` waits before it flies to the hand:
/// over it, facing the camera.
fn over_pile(pile: CardRef) -> Placement {
    let (x, y) = zone_rect(pile).map_or((0.0, 0.0), |z| z.center());
    Placement { pos: v3(x, y, 0.95), rot: v3(-camera::FIELD_ANGLE, 0.0, 0.0), roll: 0.0, face_down: false }
}

/// Where a card leaving a hand was last drawn there.
fn left_from(anim: &Animator, g: &crate::fx::Ghost, now: Instant) -> Option<Placement> {
    let p = g.at.player;
    (g.at.loc == Location::Hand).then(|| anim.current(AnimKey::Hand(p, g.card, g.nth), now).unwrap_or_else(|| layout::hand_placement(p, g.at.idx, g.at.idx + 1, p != HUMAN, false)))
}

/// A pile's top card to draw: the last one that has arrived (cards in
/// `pending` are still on their way, each skipped once); and the arrived
/// card under it, drawn beneath so the pile doesn't empty while the top
/// one is still flying in.
fn pile_top(pile: &[CardId], pending: &[CardId]) -> (Option<CardId>, Option<CardId>) {
    let mut pending = pending.to_vec();
    let mut arrived = pile.iter().rev().copied().filter(|c| match pending.iter().position(|p| p == c) {
        Some(i) => {
            pending.swap_remove(i);
            false
        }
        None => true,
    });
    (arrived.next(), arrived.next())
}

fn build(t: &Textures, anim: &mut Animator, cam: &Camera, view: &View, now: Instant) -> Vec<DrawItem> {
    Builder {
        cam,
        t,
        anim,
        now,
        items: Vec::new(),
    }
    .build(view)
}

impl Renderer {
    /// Open the GPU and upload the skin. `skin_dir` holds EDOPro-named
    /// textures; `img_dir` holds card art as `<id>.jpg`.
    pub fn new(skin_dir: &Path, img_dir: &Path) -> Result<Self, String> {
        let mut gpu = Gpu::new()?;
        let textures = Textures::load(skin_dir, img_dir, &mut gpu).map_err(|e| format!("textures: {e}"))?;
        let mut font = Font::load()?;
        font.sync(&mut gpu, &mut []);
        Ok(Self {
            gpu,
            textures,
            animator: Animator::default(),
            font,
            fx: None,
            left_hand: None,
            left_for_pile: Vec::new(),
        })
    }

    /// What was last drawn isn't all there yet (only in a browser): draw
    /// again soon.
    pub fn behind(&self) -> bool {
        self.gpu.behind() || self.textures.waiting()
    }

    /// The clear layer is about to show something new.
    pub fn new_layer(&mut self) {
        self.gpu.forget_clear();
    }

    /// Decode and upload the art for these cards.
    pub fn preload(&mut self, ids: impl IntoIterator<Item = CardId>) {
        self.textures.preload(ids, &mut self.gpu);
    }

    /// Load sigils' icons.
    pub fn preload_medals(&mut self, icons: &[Option<std::path::PathBuf>]) {
        self.textures.medals(icons, &mut self.gpu);
    }

    /// Fly a card that was just played from its spot in the hand to where
    /// it landed. Call before the next render.
    pub fn play(&mut self, play: &Play) {
        self.play_at(play, Instant::now());
    }

    /// [`Renderer::play`] starting at `now` (a scenario's clock).
    pub fn play_at(&mut self, play: &Play, now: Instant) {
        self.left_hand = Some((play.to, play_start(&self.animator, play, now)));
        start_play(&mut self.animator, play, now);
    }

    /// Fly a card that was just drawn from its owner's Deck into the hand.
    pub fn draw_card(&mut self, d: &crate::fx::Drawn) {
        self.draw_card_at(d, Instant::now());
    }

    /// [`Renderer::draw_card`] starting at `now`.
    pub fn draw_card_at(&mut self, d: &crate::fx::Drawn, now: Instant) {
        start_draw(&mut self.animator, d, now);
    }

    /// A card is leaving for a pile: from a hand, it does so from where it
    /// was last drawn. Call before the next render.
    pub fn send_to_pile(&mut self, g: &crate::fx::Ghost) {
        self.send_to_pile_at(g, Instant::now());
    }

    /// [`Renderer::send_to_pile`] starting at `now`.
    pub fn send_to_pile_at(&mut self, g: &crate::fx::Ghost, now: Instant) {
        self.left_for_pile.extend(left_from(&self.animator, g, now).map(|from| (*g, from)));
    }

    /// Render the scene at `w` x `h` pixels.
    pub fn render(&mut self, w: usize, h: usize, view: &View) -> Result<Frame, String> {
        self.render_at(w, h, view, Instant::now())
    }

    /// [`Renderer::render`] as of `now` (a scenario's clock, so runs
    /// without a window don't wait for real time).
    pub fn render_at(&mut self, w: usize, h: usize, view: &View, now: Instant) -> Result<Frame, String> {
        #[cfg(target_family = "wasm")]
        self.textures.take_drawn(&mut self.gpu);
        let cam = Camera::new(w as f32, h as f32);
        // Cards that came onto the field from no Deck (Tokens) were never
        // preloaded: load their art now.
        let on_field = view.duel.players.iter().flat_map(|p| {
            p.monsters.iter().chain(p.spell_traps.iter()).chain(std::iter::once(&p.field_zone)).flatten().map(|f| f.card)
        });
        {
            let _s = duel_core::prof::span("scene.preload");
            self.textures.preload(on_field.collect::<Vec<_>>(), &mut self.gpu);
        }
        // A Field Spell's art is stretched under the zones: drawn big (off
        // the main thread; its small face until then).
        for pl in &view.duel.players {
            if let Some(f) = &pl.field_zone {
                self.textures.full_soon(f.card, &mut self.gpu);
            }
        }
        // Big faces of cards about to be shown, drawn ahead off the main
        // thread.
        for &id in &view.fx.upcoming {
            self.textures.want_full(id);
        }
        let mut items = {
            let _s = duel_core::prof::span("scene.build");
            build(&self.textures, &mut self.animator, &cam, view, now)
        };
        // The overlayer's.
        let mut on_top = Vec::new();
        let over = view.fx.clash.as_ref().is_some_and(|c| c.under_badges());
        if !over && !view.fx.standing.is_empty() {
            let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
            items.extend(clash::alter::draw_standing(&view.fx.standing, &cam, &self.textures, dot, &mut self.font));
        }
        if !view.fx.chain.is_empty() {
            let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
            items.extend(clash::draw_links(&view.fx.chain, &cam, &self.textures, dot));
        }
        if let Some(c) = &view.fx.clash {
            let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
            let start = self.left_hand.filter(|&(to, _)| c.draws(to)).map(|(_, from)| from);
            items.extend(clash::draw(c, &cam, &self.textures, dot, start, &self.left_for_pile));
            if let clash::Playing::CutIn(v) = &c.playing {
                let art = self.textures.art(v.card, &mut self.gpu);
                on_top.extend(clash::ace::cut_in(v, c.ms, c.lights[0], &cam, &self.textures, dot, art, &mut self.font));
            }
            if let clash::Playing::Sigil(s) = &c.playing {
                on_top.extend(clash::sigil::edges(s, c.ms, &cam, &self.textures, dot));
            }
        }
        if !view.fx.clash.as_ref().is_some_and(|c| matches!(c.playing, clash::Playing::Travel(_))) {
            self.left_for_pile.clear();
        }
        // Cards flying to a hand, in their light.
        let flights = self.animator.flights(now);
        if !flights.is_empty() {
            let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
            items.extend(clash::draw_flights(&flights, &cam, &self.textures, dot));
        }
        if over && !view.fx.standing.is_empty() {
            let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
            items.extend(clash::alter::draw_standing(&view.fx.standing, &cam, &self.textures, dot, &mut self.font));
        }
        if let Some((life, ms)) = &view.fx.life {
            items.push(clash::life::dim(life, *ms, &cam));
            let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
            items.extend(clash::sigil::own::on_mat(life, *ms, &cam, &self.textures, dot));
        }
        if let Some(hud) = &view.hud {
            let _s = duel_core::prof::span("scene.hud_draw");
            let showcase = match &hud.effect {
                // A sigil's or curse's face: its icon, if it has one.
                Some(HudEffect::Showcase { face: Some(f), .. }) => f.icon.as_deref().and_then(|p| self.textures.file(p, &mut self.gpu)),
                Some(HudEffect::Showcase { card, token_from, .. }) => Some(self.textures.full_on_field(*card, *token_from, &mut self.gpu)),
                _ => None,
            };
            let s = view.scale.max(0.1);
            let tex = hud::FxTex {
                disc: self.textures.disc,
                coin: self.textures.coin,
                die: self.textures.die,
            };
            let _b = duel_core::prof::span("scene.hud_build");
            items.extend(hud::build(hud, w as f32 / s, h as f32 / s, s, &mut self.font, showcase, &tex));
            if let Some((life, ms)) = &view.fx.life {
                let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
                let plates = hud::plates(hud, w as f32 / s, h as f32 / s).map(|r| r.map(|v| v * s));
                let medals = life.medals();
                if !medals.is_empty() {
                    let icons: Vec<_> = medals.iter().map(|m| m.icon.clone()).collect();
                    let icons = self.textures.medals(&icons, &mut self.gpu);
                    let over = clash::sigil::work::Over { cam: &cam, tex: &self.textures, dot, icons: &icons, plates, font: &mut self.font };
                    let drawn = over.life(life, *ms);
                    // Rebirth takes the whole screen.
                    if matches!(life.own, Some(crate::fx::LifeOwn::Rebirth { .. })) { on_top.extend(drawn) } else { items.extend(drawn) }
                }
                if life.own.is_none() || life.blocked.is_some() {
                    items.extend(clash::life::draw_life(life, *ms, &cam, &self.textures, dot, plates));
                }
                if let Some(b) = &life.blocked {
                    let icons: Vec<_> = b.medals.iter().map(|m| m.icon.clone()).collect();
                    let icons = self.textures.medals(&icons, &mut self.gpu);
                    let over = clash::sigil::work::Over { cam: &cam, tex: &self.textures, dot, icons: &icons, plates, font: &mut self.font };
                    items.extend(over.ward(life, *ms));
                }
            }
        }
        // Sigils' medals come out of the LP plates.
        let medals = match &view.fx.clash {
            Some(clash::ClashView { playing: clash::Playing::Sigil(cue), .. }) => cue.medals.clone(),
            Some(c) => clash::sigil::work::medals_in(&c.playing),
            None => Vec::new(),
        };
        if let Some(clash::ClashView { playing, ms, .. }) = view.fx.clash.as_ref().filter(|_| !medals.is_empty()) {
            let s = view.scale.max(0.1);
            let (lw, lh) = (w as f32 / s, h as f32 / s);
            let dot = self.fx.get_or_insert_with(|| sprites::FxTextures::new(&mut self.gpu)).dot();
            let plates = view.hud.as_ref().map_or([hud::human_plate(lh, true), hud::opponent_plate(lw, true)], |hud| hud::plates(hud, lw, lh)).map(|r| r.map(|v| v * s));
            let icons: Vec<_> = medals.iter().map(|m| m.icon.clone()).collect();
            let icons = self.textures.medals(&icons, &mut self.gpu);
            items.extend(match playing {
                clash::Playing::Sigil(cue) => clash::sigil::draw_medals(cue, *ms, &cam, &self.textures, dot, &icons, plates, &mut self.font),
                p => clash::sigil::work::Over { cam: &cam, tex: &self.textures, dot, icons: &icons, plates, font: &mut self.font }.work(p, *ms),
            });
        }
        {
            let _s = duel_core::prof::span("scene.font_sync");
            self.font.sync(&mut self.gpu, &mut items);
            self.font.sync(&mut self.gpu, &mut on_top);
        }
        let _s = duel_core::prof::span("scene.gpu_draw");
        Ok(Frame {
            field: self.gpu.draw(&cam, &items)?,
            over: if on_top.is_empty() {
                self.gpu.forget_clear();
                None
            } else {
                Some(self.gpu.draw_clear(&cam, &on_top)?)
            },
            moving: self.animator.busy(now) || self.behind(),
        })
    }


    /// What is under pixel `(x, y)`: one of the human's hand cards (or the
    /// opponent's, while it is revealed), or a field zone (monster /
    /// spell-trap / graveyard / deck) of either player.
    #[allow(clippy::needless_range_loop)]
    pub fn pick(w: f32, h: f32, duel: &Duel, x: f32, y: f32, hover: Option<CardRef>, lifted: &[CardRef]) -> Option<CardRef> {
        let cam = Camera::new(w, h);
        for p in shown_hands(duel) {
            // Later cards are drawn on top: test them first. The hovered
            // card is lifted, so test it in its lifted position.
            for i in (0..duel.players[p].hand.len()).rev() {
                let r = CardRef::hand(p, i);
                let place = hand_placement(duel, r, hover, lifted);
                if in_screen_quad(&cam, quad_points(layout::card_quad(&place)), x, y) {
                    return Some(r);
                }
            }
        }
        let (fx, fy) = cam.ray_to_field(x, y)?;
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                if layout::monster_zone(p, z).contains(fx, fy) {
                    return Some(CardRef::monster(p, z));
                }
            }
            for z in 0..SPELL_TRAP_ZONES {
                if layout::spell_zone(p, z).contains(fx, fy) {
                    return Some(CardRef::spell_trap(p, z));
                }
            }
            if layout::field_spell_zone(p).contains(fx, fy) {
                return Some(CardRef::field_zone(p));
            }
            if layout::grave_zone(p).contains(fx, fy) {
                let top = duel.players[p].graveyard.len().saturating_sub(1);
                return Some(CardRef::new(p, Location::Grave, top));
            }
            if layout::banished_zone(p).contains(fx, fy) && !duel.players[p].banished.is_empty() {
                let top = duel.players[p].banished.len() - 1;
                return Some(CardRef::new(p, Location::Banished, top));
            }
            if layout::deck_zone(p).contains(fx, fy) {
                return Some(CardRef::new(p, Location::Deck, 0));
            }
            if layout::extra_zone(p).contains(fx, fy) {
                return Some(CardRef::extra(p, 0));
            }
        }
        None
    }

    /// What a controller can move between, with each one's screen box
    /// (logical px, x0 y0 x1 y1): the human's hand, then every zone on the
    /// field (both sides, empty or not), graveyards and decks.
    pub fn nav_points(w: f32, h: f32, duel: &Duel, hover: Option<CardRef>, lifted: &[CardRef]) -> Vec<(CardRef, [f32; 4])> {
        let cam = Camera::new(w, h);
        let bbox = |pts: [Vec3; 4]| {
            let p = pts.map(|v| cam.project(v));
            let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
            for s in p {
                x0 = x0.min(s.x);
                y0 = y0.min(s.y);
                x1 = x1.max(s.x);
                y1 = y1.max(s.y);
            }
            [x0, y0, x1, y1]
        };
        let mut out = Vec::new();
        for p in shown_hands(duel) {
            for i in 0..duel.players[p].hand.len() {
                let r = CardRef::hand(p, i);
                out.push((r, bbox(quad_points(layout::card_quad(&hand_placement(duel, r, hover, lifted))))));
            }
        }
        for p in [HUMAN, 1 - HUMAN] {
            let pl = &duel.players[p];
            let mut zones: Vec<CardRef> = Vec::new();
            zones.extend((0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)));
            zones.extend((0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)));
            zones.push(CardRef::field_zone(p));
            // The top card, as `pick` gives it.
            zones.push(CardRef::new(p, Location::Grave, pl.graveyard.len().saturating_sub(1)));
            if !pl.banished.is_empty() {
                zones.push(CardRef::new(p, Location::Banished, pl.banished.len() - 1));
            }
            zones.push(CardRef::new(p, Location::Deck, 0));
            if p == HUMAN {
                zones.push(CardRef::extra(p, 0));
            }
            for r in zones {
                if let Some(rect) = zone_rect(r) {
                    out.push((r, bbox(rect.corners(0.0))));
                }
            }
        }
        out
    }

    /// Where card or zone `r` is on screen now (logical px, x0 y0 x1 y1),
    /// a hand card lifted when it is `hover`ed.
    pub fn card_rect(w: f32, h: f32, duel: &Duel, r: CardRef, hover: Option<CardRef>) -> Option<[f32; 4]> {
        Self::nav_points(w, h, duel, hover, &[]).into_iter().find(|(c, _)| *c == r).map(|(_, rect)| rect)
    }

    /// A monster's stat plate: the screen x span of a card in zone `r`
    /// (its width, whatever its position) at the zone's edge nearer the
    /// camera (under the card, for both players), and that edge's y.
    pub fn plate_anchor(w: f32, h: f32, r: CardRef) -> Option<(f32, f32, f32)> {
        let cam = Camera::new(w, h);
        let rect = zone_rect(r)?;
        let (cx, _) = rect.center();
        let y = rect.max_y();
        let (a, b) = (cam.project(v3(cx - 0.35, y, 0.0)), cam.project(v3(cx + 0.35, y, 0.0)));
        Some((a.x.min(b.x), a.x.max(b.x), a.y))
    }

    /// The screen box (logical px, x0 y0 x1 y1) of a face-up card in zone
    /// `r`, upright or (`defense`) on its side: where its badges go.
    pub fn card_box(w: f32, h: f32, r: CardRef, defense: bool) -> Option<[f32; 4]> {
        let cam = Camera::new(w, h);
        let (cx, cy) = zone_rect(r)?.center();
        let (hw, hh) = if defense { (0.5, 0.35) } else { (0.35, 0.5) };
        let pts = [(-hw, -hh), (hw, -hh), (-hw, hh), (hw, hh)].map(|(x, y)| cam.project(v3(cx + x, cy + y, 0.01)));
        let (xs, ys) = (pts.map(|p| p.x), pts.map(|p| p.y));
        let fold = |v: [f32; 4], f: fn(f32, f32) -> f32| v.into_iter().reduce(f).unwrap_or(0.0);
        Some([fold(xs, f32::min), fold(ys, f32::min), fold(xs, f32::max), fold(ys, f32::max)])
    }

    /// Screen position of a field point (for overlay widgets).
    pub fn project(w: f32, h: f32, x: f32, y: f32) -> (f32, f32) {
        let s = Camera::new(w, h).project(v3(x, y, 0.0));
        (s.x, s.y)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::{Agent, CardDb, DuelConfig};

    use crate::paths::ROOT;

    fn sample_duel() -> Duel {
        let db = CardDb::load(format!("{ROOT}/assets/data/cards/cards.db")).unwrap();
        let decks = [db.random_deck(40, 3, 5), db.random_deck(40, 3, 6)];
        let (mut duel, _) = Duel::new(db, decks, DuelConfig::default()).unwrap();
        // Play a few AI turns so the field has cards on it.
        let mut ai = duel_core::RuleAgent::load(format!("{ROOT}/assets/data/ai/2004.json")).unwrap();
        while duel.turn < 5 && !duel.is_over() {
            let legal = duel.legal_actions();
            let a = ai.choose(&duel, &legal);
            duel.apply(a).unwrap();
        }
        duel
    }

    fn view(duel: &Duel) -> View<'_> {
        View {
            duel,
            hover: None,
            selectable: &[],
            selected: &[],
            hand_pick: false,
            hand_flash: false,
            attackers: &[],
            pad_focus: None,
            target_pulse: None,
            fx: FxView::default(),
            hud: None,
            scale: 1.0,
        }
    }

    #[test]
    fn nav_points_cover_hand_and_every_zone() {
        let duel = sample_duel();
        let (w, h) = (1280.0, 800.0);
        let points = Renderer::nav_points(w, h, &duel, None, &[]);
        let hand = duel.players[HUMAN].hand.len();
        let hands = points.iter().filter(|(r, _)| r.loc == Location::Hand).count();
        assert_eq!(hands, hand, "every hand card");
        let count = |loc: Location| points.iter().filter(|(r, _)| r.loc == loc).count();
        assert_eq!(count(Location::Monster), 2 * MONSTER_ZONES, "empty monster zones too");
        assert_eq!(count(Location::SpellTrap), 2 * SPELL_TRAP_ZONES);
        assert_eq!((count(Location::Grave), count(Location::Deck)), (2, 2));
        for (r, [x0, y0, x1, y1]) in &points {
            assert!(x0 < x1 && y0 < y1, "{r:?} has a box");
            assert!(*x0 >= 0.0 && *x1 <= w && *y0 >= 0.0 && *y1 <= h, "{r:?} is on screen");
        }
        // The hand sits below the human's field.
        let hand_y = points.iter().find(|(r, _)| r.loc == Location::Hand).map(|(_, b)| b[1]);
        let zone_y = points
            .iter()
            .find(|(r, _)| *r == CardRef::monster(HUMAN, 2))
            .map(|(_, b)| b[1])
            .expect("a monster zone");
        if let Some(hand_y) = hand_y {
            assert!(hand_y > zone_y);
        }
    }

    #[test]
    fn a_revealed_hand_can_be_pointed_at() {
        let mut duel = sample_duel();
        let opp = 1 - HUMAN;
        duel.players[opp].hand = vec![34694160, 34694160].into();
        let (w, h) = (1280.0, 800.0);
        let shown = |d: &Duel| Renderer::nav_points(w, h, d, None, &[]).iter().filter(|(r, _)| r.loc == Location::Hand && r.player == opp).count();
        assert_eq!(shown(&duel), 0, "hidden");
        // Shown (as the seed tools' Show Hand does).
        duel.players[opp].hand_shown = true;
        assert!(duel.hand_revealed(opp));
        assert_eq!(shown(&duel), 2);
        let [x0, y0, x1, y1] = Renderer::nav_points(w, h, &duel, None, &[])
            .into_iter()
            .find(|(r, _)| *r == CardRef::hand(opp, 0))
            .map(|(_, b)| b)
            .unwrap();
        let picked = Renderer::pick(w, h, &duel, x0 + (x1 - x0) * 0.2, (y0 + y1) / 2.0, None, &[]);
        assert_eq!(picked.map(|r| (r.player, r.loc)), Some((opp, Location::Hand)));
    }

    #[test]
    fn pad_focus_draws_a_white_outline() {
        let duel = sample_duel();
        let t = Textures::fake();
        let cam = Camera::new(1280.0, 800.0);
        let white = |items: &[DrawItem]| {
            items
                .iter()
                .filter(|i| matches!(i, DrawItem::Outline { rgba, .. } if *rgba == PAD_FOCUS))
                .count()
        };
        let plain = build(&t, &mut Animator::default(), &cam, &view(&duel), Instant::now());
        assert_eq!(white(&plain), 0);
        for r in [CardRef::monster(1 - HUMAN, 0), CardRef::hand(HUMAN, 0)] {
            let mut v = view(&duel);
            v.pad_focus = Some(r);
            let items = build(&t, &mut Animator::default(), &cam, &v, Instant::now());
            assert_eq!(white(&items), 1, "{r:?}");
        }
    }

    #[test]
    fn a_hand_pick_has_inactive_hovered_and_selected_cards() {
        let duel = sample_duel();
        let n = duel.players[HUMAN].hand.len();
        assert!(n >= 3, "the sample hand has cards");
        let t = Textures::fake();
        let cam = Camera::new(1280.0, 800.0);
        let hand: Vec<CardRef> = (0..n).map(|i| CardRef::hand(HUMAN, i)).collect();
        let count = |items: &[DrawItem], rgba: [u8; 4]| {
            items
                .iter()
                .filter(|i| matches!(i, DrawItem::Fill { rgba: c, .. } | DrawItem::Outline { rgba: c, .. } if *c == rgba))
                .count()
        };
        let run = |v: &View| build(&t, &mut Animator::default(), &cam, v, Instant::now());
        // Card 0 can be chosen, 1 is chosen; the others are inactive.
        let (can, picked) = ([hand[0], hand[1]], [hand[1]]);
        let mut v = view(&duel);
        v.hand_pick = true;
        v.selectable = &can;
        v.selected = &picked;
        let idle = run(&v);
        assert_eq!(count(&idle, DIM_FILL), n - 2, "only cards that can't be chosen are dimmed");
        assert_eq!(count(&idle, SELECTED), 1, "the chosen card is outlined");
        assert_eq!(count(&idle, SELECTABLE), 0, "no dashed outlines in the hand");
        // Hovered: the card that can be chosen lights up.
        v.hover = Some(hand[0]);
        assert_eq!(count(&run(&v), SELECTABLE), 1);
        // A picked card stays raised when not hovered.
        let rest = layout::hand_placement(HUMAN, 1, n, false, false);
        let lifted = hand_placement(&duel, hand[1], None, &picked);
        assert!(lifted.pos.z > rest.pos.z && lifted.pos.y < rest.pos.y, "raised like a hovered card");
    }

    #[test]
    fn attack_arrow_runs_between_zone_centres_and_arcs() {
        let from = CardRef::monster(HUMAN, 1);
        let to = CardRef::monster(1 - HUMAN, 3);
        let (a, b) = arrow_ends(from, Some(to));
        let (ax, ay) = layout::monster_zone(HUMAN, 1).center();
        let (bx, by) = layout::monster_zone(1 - HUMAN, 3).center();
        assert_eq!((a.x, a.y, b.x, b.y), (ax, ay, bx, by));
        assert!((arrow_point(a, b, 0.5).z - (0.02 + ARROW_HEIGHT)).abs() < 1e-4, "peaks midway");
        let quads = arrow_quads(a, b, 0.0, 1.0, true);
        let tip = quads.last().unwrap()[3];
        assert!((tip.x - b.x).abs() < 1e-4 && (tip.y - b.y).abs() < 1e-4, "head ends on the target");
        let first = quads[0];
        let mid = (first[0] + first[1]) * 0.5;
        assert!((mid.x - a.x).abs() < 1e-4 && (mid.y - a.y).abs() < 1e-4, "starts on the attacker");

        // A direct attack by the human points at the opponent's side.
        let (_, d) = arrow_ends(from, None);
        assert_eq!((d.x, d.y), (DIRECT_X, -DIRECT_Y));
    }

    #[test]
    fn effects_add_arrow_glow_and_ghosts() {
        let duel = sample_duel();
        let t = Textures::fake();
        let cam = Camera::new(1280.0, 800.0);
        let plain = build(&t, &mut Animator::default(), &cam, &view(&duel), Instant::now()).len();
        let mut v = view(&duel);
        v.fx = FxView {
            arrow: Some((CardRef::monster(HUMAN, 0), None)),
            glow: Some(CardRef::spell_trap(HUMAN, 2)),
            ghosts: vec![crate::fx::Ghost {
                card: 1,
                at: CardRef::monster(1 - HUMAN, 4),
                defense: true,
                face_down: false,
                nth: 0,
                token: false,
                token_from: None, aloft: false,
                to: grave_ref(HUMAN),
            }],
            time: 0.2,
            ..Default::default()
        };
        let mut anim = Animator::default();
        let now = Instant::now();
        let items = build(&t, &mut anim, &cam, &v, now);
        assert!(items.len() > plain + 20, "arrow quads, glow, outline and ghost");
        assert!(items.iter().any(|i| matches!(i, DrawItem::Quad { tex, .. } if *tex == t.act)));
        assert!(anim.current(AnimKey::Field(CardRef::monster(1 - HUMAN, 4), 1), now).is_some());
    }

    #[test]
    fn drawn_card_waits_in_the_deck_then_flies_while_the_hand_slides() {
        let mut duel = sample_duel();
        // A hand small enough to spread out: past six cards the first one
        // stays put as cards come in.
        duel.players[HUMAN].hand.truncate(4);
        // A drawn card no other hand card shares.
        let drawn: CardId = 999_999;
        duel.players[HUMAN].hand.push(duel_core::pile::Card::from(drawn));
        let n = duel.players[HUMAN].hand.len();
        let t = Textures::fake();
        let cam = Camera::new(1280.0, 800.0);
        let first = duel.players[HUMAN].hand[0];
        let first_nth = 0;

        // Still waiting: the hand is laid out without it.
        let mut v = view(&duel);
        v.fx.draw_pending[HUMAN] = vec![(drawn, 0)];
        let mut anim = Animator::default();
        let now = Instant::now();
        build(&t, &mut anim, &cam, &v, now);
        assert!(anim.current(AnimKey::Hand(HUMAN, drawn, 0), now).is_none(), "not in the hand yet");
        let before = anim.current(AnimKey::Hand(HUMAN, first, first_nth), now).unwrap();
        assert_eq!(before, layout::hand_placement(HUMAN, 0, n - 1, false, false));

        // Its flight starts on the Deck, face down, and ends in its slot.
        let later = now + std::time::Duration::from_millis(1);
        let d = crate::fx::Drawn { player: HUMAN, card: drawn, nth: 0, from: None };
        start_draw(&mut anim, &d, later);
        v.fx = FxView::default();
        build(&t, &mut anim, &cam, &v, later);
        let from = anim.current(AnimKey::Hand(HUMAN, drawn, 0), later).unwrap();
        // (The tween reports the target's face; the cover shows while the
        // back faces the camera.)
        assert_eq!((from.pos, from.rot), (deck_top(HUMAN).pos, deck_top(HUMAN).rot));
        assert!(layout::shows_back(&from, cam.eye()), "leaves face down");
        let end = later + anim::DRAW.dur;
        assert_eq!(anim.current(AnimKey::Hand(HUMAN, drawn, 0), end).unwrap(), layout::hand_placement(HUMAN, n - 1, n, false, false));

        // The rest of the hand slides over in step with it, not in a quick
        // nudge.
        let mid = later + anim::DURATION;
        assert_ne!(anim.current(AnimKey::Hand(HUMAN, first, first_nth), mid).unwrap(), layout::hand_placement(HUMAN, 0, n, false, false));
        assert_eq!(anim.current(AnimKey::Hand(HUMAN, first, first_nth), end).unwrap(), layout::hand_placement(HUMAN, 0, n, false, false));
    }

    #[test]
    fn resolved_spell_waits_in_its_zone_before_the_graveyard_shows_it() {
        let mut duel = sample_duel();
        duel.players[HUMAN].graveyard.extend([501, 502].map(duel_core::pile::Card::from));
        let t = Textures::fake();
        let cam = Camera::new(1280.0, 800.0);
        let zone = CardRef::spell_trap(HUMAN, 1);
        let mut v = view(&duel);
        v.fx.grave_pending[HUMAN] = vec![502];
        let ghost = crate::fx::Ghost {
            card: 502,
            at: zone,
            defense: false,
            face_down: false,
            nth: 0,
            token: false,
            token_from: None, aloft: false,
            to: grave_ref(HUMAN),
        };
        v.fx.ghosts = vec![ghost];
        let mut anim = Animator::default();
        let now = Instant::now();
        let items = build(&t, &mut anim, &cam, &v, now);
        let grave = |c| anim.current(AnimKey::Field(grave_ref(HUMAN), c), now);
        assert!(grave(501).is_some(), "the card below is the graveyard top");
        assert!(grave(502).is_none(), "the resolved spell isn't there yet");
        assert!(anim.current(AnimKey::Field(zone, 502), now).is_some(), "it is held in its zone");
        assert!(items.iter().all(|i| !matches!(i, DrawItem::Quad { alpha, .. } if *alpha < 1.0)));

        // A discard leaves from where it was drawn in the hand.
        let hand_card = duel.players[HUMAN].hand[0];
        let hand_at = anim.current(AnimKey::Hand(HUMAN, hand_card, 0), now).unwrap();
        let discard = crate::fx::Ghost::new(hand_card, CardRef::hand(HUMAN, 0), grave_ref(HUMAN));
        assert_eq!(left_from(&anim, &discard, now), Some(hand_at));
        assert_eq!(left_from(&anim, &ghost, now), None);

        assert_eq!(pile_top(&[1, 2, 1], &[1]), (Some(2), Some(1)), "only one copy is on its way");
        assert_eq!(pile_top(&[1], &[1]), (None, None));
        assert_eq!(pile_top(&[3, 4], &[]), (Some(4), Some(3)), "the card under the top is drawn beneath it");
    }

    /// Whether the art (supplied separately) is there to render with.
    fn art() -> bool {
        Path::new(&format!("{ROOT}/assets/textures/linkevo/Textures")).is_dir()
    }

    fn renderer(duel: &Duel) -> Renderer {
        let mut r = Renderer::new(
            Path::new(&format!("{ROOT}/assets/textures/linkevo/Textures")),
            Path::new(&format!("{ROOT}/assets/img")),
        )
        .unwrap();
        let ids: Vec<_> = (0..2)
            .flat_map(|p| {
                let pl = &duel.players[p];
                pl.hand
                    .iter()
                    .chain(pl.graveyard.iter())
                    .copied()
                    .chain(pl.monsters.iter().flatten().map(|m| m.card))
                    .chain(pl.spell_traps.iter().flatten().map(|m| m.card))
                    .collect::<Vec<_>>()
            })
            .collect();
        r.preload(ids);
        r
    }

    #[test]
    fn pick_returns_drawn_hand_cards_and_zones() {
        let duel = sample_duel();
        let (w, h) = (1280.0, 800.0);
        let cam = Camera::new(w, h);
        for i in 0..duel.players[HUMAN].hand.len() {
            let r = CardRef::hand(HUMAN, i);
            let place = hand_placement(&duel, r, None, &[]);
            let q = quad_points(layout::card_quad(&place));
            // A point near the card's left edge: later cards lie on top,
            // and past six cards they cover each one's right edge.
            let a = cam.project(q[0]);
            let b = cam.project(q[2]);
            let (x, y) = ((a.x + b.x) / 2.0 + 3.0, (a.y + b.y) / 2.0);
            assert_eq!(Renderer::pick(w, h, &duel, x, y, None, &[]), Some(r), "hand {i}");
        }
        for p in 0..2 {
            for z in 0..5 {
                let (cx, cy) = layout::monster_zone(p, z).center();
                let s = cam.project(v3(cx, cy, 0.0));
                assert_eq!(Renderer::pick(w, h, &duel, s.x, s.y, None, &[]), Some(CardRef::monster(p, z)));
            }
        }
    }

    /// The side facing the camera agrees with `face_down` for every resting
    /// placement, so choosing the texture by facing keeps today's look.
    #[test]
    fn shows_back_matches_resting_placements() {
        let eye = Camera::new(1280.0, 800.0).eye();
        for p in 0..2 {
            for z in 0..5 {
                for defense in [false, true] {
                    for face_down in [false, true] {
                        let pl = layout::field_placement(p, layout::monster_zone(p, z), defense, face_down, 0.0);
                        assert_eq!(layout::shows_back(&pl, eye), face_down, "p{p} z{z} def={defense}");
                    }
                }
            }
            for i in 0..8 {
                for hovered in [false, true] {
                    let face_down = p != HUMAN;
                    let pl = layout::hand_placement(p, i, 8, face_down, hovered);
                    assert_eq!(layout::shows_back(&pl, eye), face_down, "hand p{p} {i}");
                }
            }
        }
    }

    #[test]
    fn build_orders_hand_last() {
        let duel = sample_duel();
        let t = Textures::fake();
        let cam = Camera::new(1280.0, 800.0);
        let items = build(&t, &mut Animator::default(), &cam, &view(&duel), Instant::now());
        assert!(matches!(items[0], DrawItem::Background { .. }));
        let (ours, theirs) = (duel.players[HUMAN].hand.len(), duel.players[1 - HUMAN].hand.len());
        let tail: Vec<TexId> = items[items.len() - ours - theirs..]
            .iter()
            .map(|i| match i {
                DrawItem::Quad { tex, .. } => *tex,
                other => panic!("expected a hand card, got {other:?}"),
            })
            .collect();
        let (opp, mine) = tail.split_at(theirs);
        assert!(opp.iter().all(|&x| x == t.cover_opponent), "opponent hand shows backs");
        assert!(mine.iter().all(|&x| x == t.unknown), "our hand shows faces");
    }

    #[test]
    fn gpu_render_smoke() {
        if !art() {
            return;
        }
        let duel = sample_duel();
        let mut r = renderer(&duel);
        let Frame { field: a, over, moving: busy } = r.render(1280, 800, &view(&duel)).unwrap();
        assert!(over.is_none(), "nothing on the overlayer");
        assert_eq!((a.w, a.h, a.px.len()), (1280, 800, 1280 * 800 * 4));
        assert!(!busy, "nothing moves on the first frame");
        let pixels = a.px.as_chunks::<4>().0;
        assert!(pixels.iter().all(|p| p[3] == 255), "opaque");
        assert!(pixels.iter().any(|p| *p != pixels[0]), "not a blank frame");
        let b = r.render(1280, 800, &view(&duel)).unwrap().field;
        assert!(a.px == b.px, "deterministic");

        // Hovering a hand card starts a lift animation.
        let mut v = view(&duel);
        v.hover = Some(CardRef::hand(HUMAN, 0));
        assert!(r.render(1280, 800, &v).unwrap().moving);
    }

    /// An ace's cut-in is on the overlayer, so the card info doesn't cover it.
    #[test]
    fn a_cut_in_is_drawn_over_the_panels() {
        if !art() {
            return;
        }
        let duel = sample_duel();
        let mut r = renderer(&duel);
        let mut v = view(&duel);
        let cut = clash::ace::CutIn { card: 46986414, name: "Dark Magician".into(), level: 7, atk: 2500, def: 2100 };
        v.fx.clash = Some(clash::ClashView { playing: clash::Playing::CutIn(cut), ms: 700.0, lights: [clash::lights(Some("dark")); 2], tokens: Vec::new() });
        let f = r.render(1280, 800, &v).unwrap();
        let (mut field, over) = (f.field, f.over.expect("the cut-in"));
        let at = |c: &Canvas, x: usize, y: usize| c.px.as_chunks::<4>().0[y * 1280 + x];
        assert_eq!(at(&over, 20, 390)[3], 255, "the band runs to the left edge, where the card info is");
        assert_eq!(at(&over, 640, 100)[3], 0, "clear outside the band");
        let was = at(&field, 640, 100);
        field.lay(&over);
        assert_eq!((at(&field, 20, 390), at(&field, 640, 100)), (at(&over, 20, 390), was));
    }

    #[test]
    fn played_card_flies_from_hand_to_zone() {
        let duel = sample_duel();
        let t = Textures::fake();
        let cam = Camera::new(1280.0, 800.0);
        let mut anim = Animator::default();
        let t0 = Instant::now();
        // Draw once so the hand cards are on screen, as in the app.
        build(&t, &mut anim, &cam, &view(&duel), t0);
        assert!(!anim.busy(t0));

        // Pretend our first hand card was just summoned to monster zone 4.
        let card = duel.players[HUMAN].hand[0];
        let key = AnimKey::Hand(HUMAN, card, 0);
        let from = anim.current(key, t0).unwrap();
        let to = CardRef::monster(HUMAN, 4);
        start_play(
            &mut anim,
            &Play {
                player: HUMAN,
                card,
                nth: 0,
                hand_idx: 0,
                hand_len: duel.players[HUMAN].hand.len(),
                to,
            },
            t0,
        );
        let target = layout::field_placement(HUMAN, layout::monster_zone(HUMAN, 4), false, false, 0.0);
        let k = AnimKey::Field(to, card);
        assert_eq!(anim.place(k, target, t0).pos, from.pos, "starts in the hand");
        assert!(anim.busy(t0 + anim::DURATION), "still flying");
        assert_eq!(anim.place(k, target, t0 + PLAY.dur), target, "lands in the zone");
    }

    /// Writes how each kind of sigil effect looks to `$SIGIL_OUT/<kind>.png`,
    /// a few moments of each on one sheet. `$SIGIL_AT`: only these ms, whole
    /// frames; `$SIGIL_ONLY`: only this kind.
    #[test]
    fn render_sigils() {
        use crate::fx::{Medal, SigilCue, SigilShow};
        let Ok(out) = std::env::var("SIGIL_OUT") else { return };
        let only = std::env::var("SIGIL_ONLY").ok();
        let at: Option<Vec<f32>> = std::env::var("SIGIL_AT").ok().map(|s| s.split(',').filter_map(|n| n.parse().ok()).collect());
        let names = ["Typhoon", "DragonCrest", "EternalFlame", "PhoenixFeather", "HealingSpring", "MothBrood", "FinalHour", "LifeShield", "SolemnRelic", "Photosynthesis", "SpellProvider", "JarOfEchoes"];
        let medal = |i: usize, owner: usize| Medal {
            icon: Some(format!("{ROOT}/assets/img/sigils/{}.png", names[i % 12]).into()),
            name: names[i % 12].into(),
            owner,
            storm: false,
            own: None,
            curse: false,
            cursed: i % 12 == 8,
        };
        let curse = Medal { icon: None, name: "Shadow Toll".into(), owner: 1, storm: false, own: None, curse: true, cursed: false };
        let to = vec![CardRef::spell_trap(1, 2), CardRef::monster(1, 0)];
        let many = |n: usize, owner: usize| (0..n).map(|i| medal(i, owner)).collect::<Vec<_>>();
        let sealed = |taken: Vec<usize>, n: usize, every, more| SigilCue { show: SigilShow::Sealed { count: taken.len(), taken, every, more }, medals: many(n, 0) };
        let one = |show, m: Medal| SigilCue { show, medals: vec![m] };
        let all = [
            ("rise", one(SigilShow::Rise { link: 2, targets: vec![] }, medal(0, 0))),
            ("rise_theirs", one(SigilShow::Rise { link: 0, targets: vec![] }, medal(8, 1))),
            ("link", one(SigilShow::Rise { link: 0, targets: to }, medal(0, 0))),
            ("dock", one(SigilShow::Dock { link: 0, when: 0 }, medal(4, 0))),
            ("dock_theirs", one(SigilShow::Dock { link: 0, when: 0 }, medal(4, 1))),
            ("brand", one(SigilShow::Brand { link: 0 }, medal(6, 0))),
            ("crack", one(SigilShow::Crack { link: 0, targets: vec![] }, curse.clone())),
            ("seep", one(SigilShow::Seep { link: 0, when: 0 }, curse.clone())),
            ("row", SigilCue { show: SigilShow::Row { links: (1..=5).collect(), when: 0, more: 0 }, medals: many(5, 0) }),
            ("row_full", SigilCue { show: SigilShow::Row { links: (1..=16).collect(), when: 0, more: 4 }, medals: many(12, 0) }),
            ("stone", one(SigilShow::Stone, medal(6, 0))),
            ("roll_call", SigilCue { show: SigilShow::RollCall, medals: many(7, 0).into_iter().chain(many(3, 1)).chain([curse.clone()]).collect() }),
            ("sealed", sealed(vec![1, 3, 4, 6], 7, false, 0)),
            ("sealed_all", sealed((0..18).collect(), 18, true, 22)),
        ];
        let duel = sample_duel();
        let mut r = renderer(&duel);
        // What they do: the cards' own effects with a medal in them.
        use crate::fx::{Arrival, Arrive, Body, Drawn, Fetch, Ghost, How, Imprint, Life, LpChange, Ruin, Ruined, Stamped, StatChange, Summon, Wreck};
        use clash::Playing;
        enum Shown {
            Clash(Playing, f32),
            Life(Life),
        }
        let at_monster = |p: usize| (0..5).map(|z| CardRef::monster(p, z)).filter(|&r| duel.card_at(r).is_some()).collect::<Vec<_>>();
        let (mine, theirs) = (at_monster(HUMAN), at_monster(1 - HUMAN));
        let card = duel.card_at(mine[0]).unwrap();
        let stamped = |r: CardRef, n: usize, by: [i32; 2]| Stamped { change: StatChange { body: Body { card: duel.card_at(r).unwrap(), at: r, defense: !duel.field_card(r).unwrap().position.is_attack() }, from: [1400, 1200], to: [1400 + by[0], 1200 + by[1]], worn: false }, medals: many(n, r.player), more: 0 };
        let imprint = |on: Vec<Stamped>| {
            let i = Imprint { on, first: None };
            let end = i.end();
            Shown::Clash(Playing::Imprint(i), end)
        };
        let summon = |how, p: usize, zones: &[usize], m: Medal| {
            let cards = zones.iter().map(|&z| Arrival { card, at: CardRef::monster(p, z), defense: how == Arrive::Token, face_down: false, from: None, grave: None }).collect();
            let summon = Summon { how, cards, used: vec![], spell: None, hands: [5, 5], ace: None, sigil: Some(m) };
            let end = summon.dur().as_secs_f32() * 1000.0;
            Shown::Clash(Playing::Summon(clash::summon::SummonView { summon, level: 4, used: vec![] }), end)
        };
        let ruin = |rs: Vec<(CardRef, How)>, m: Medal| {
            let cards = rs.into_iter().map(|(at, how)| {
                let ghost = Ghost::new(duel.card_at(at).unwrap_or(card), at, CardRef::new(at.player, Location::Grave, 0));
                Ruined { wreck: Wreck { ghost, pile: Some(ghost.to) }, how, worn: vec![] }
            });
            let r = Ruin { by: None, sigil: Some(m), cards: cards.collect() };
            let end = r.dur().as_secs_f32() * 1000.0;
            Shown::Clash(Playing::Ruin(r), end)
        };
        let fetch = |p: usize, n: usize| {
            let row = |i| CardRef::new(p, Location::Deck, i);
            let f = Fetch { medal: medal(10, p), cards: (0..n).map(|i| Drawn { player: p, card, nth: 0, from: Some(Ghost::new(card, row(i), row(i))) }).collect() };
            let end = f.end();
            Shown::Clash(Playing::Fetch(f), end)
        };
        let life = |player: usize, by: i32, m: Medal| Shown::Life(Life { burn: by < 0, who: vec![LpChange { player, from: 8000, to: 8000 + by }], by: None, sigil: Some(m), blocked: None, own: None });
        use crate::fx::{Blocked, Clash, Guard, Shell, Stamp};
        let curse_of = |owner| Medal { owner, ..curse.clone() };
        let blocked = |player, full, left, medals: Vec<Medal>| Some(Blocked { player, full, left, medals, more: 0 });
        let block = |player: usize, full, left, medals| Shown::Life(Life { burn: true, who: vec![LpChange { player, from: 8000, to: 8000 - left }], by: Some(CardRef::spell_trap(1 - player, 2)), sigil: None, blocked: blocked(player, full, left, medals), own: None });
        let shell = |at: CardRef| Shell { at, card: duel.card_at(at).unwrap_or(card), defense: duel.field_card(at).is_some_and(|f| at.loc == Location::Monster && !f.position.is_attack()), face_down: false, medal: medal(1, at.player) };
        let fight = |from: CardRef, to: Option<CardRef>, b: Option<(usize, i32, i32)>, saved: &[CardRef]| {
            let c = Clash {
                attacker: from,
                card: duel.card_at(from).unwrap(),
                atk: 1900,
                target: to.map(|r| (r, duel.card_at(r).unwrap())),
                against: 900,
                defense: to.is_some_and(|r| shell(r).defense),
                dead: vec![],
                damage: b.filter(|b| b.2 > 0).map(|(p, _, left)| (p, 8000, 8000 - left)),
                blocked: b.and_then(|(p, full, left)| blocked(p, full, left, vec![medal(1, p)])),
                saved: saved.iter().map(|&r| shell(r)).collect(),
            };
            let end = c.dur().as_secs_f32() * 1000.0;
            Shown::Clash(Playing::Clash(c), end)
        };
        let guard = |on: Vec<CardRef>| Shown::Clash(Playing::Guard(Guard { on: on.into_iter().map(shell).collect() }), Guard::END);
        let clamp = |at: CardRef, breaks: bool, m: Medal| {
            let ghost = Ghost::new(card, at, CardRef::new(at.player, Location::Grave, 0));
            let s = Stamp { card, at, defense: false, by: None, sigil: Some(m), link: 0, wreck: breaks.then_some(Wreck { ghost, pile: Some(ghost.to) }) };
            let end = s.dur().as_secs_f32() * 1000.0;
            Shown::Clash(Playing::Stamp(s), end)
        };
        let works = [
            ("imprint", imprint(vec![stamped(mine[0], 3, [800, 600])])),
            ("imprint_many", imprint(mine.iter().map(|&r| stamped(r, 1, [400, 0])).chain(theirs.iter().map(|&r| stamped(r, 2, [-300, 0]))).collect())),
            ("become", summon(Arrive::Become, HUMAN, &[4], medal(9, HUMAN))),
            ("become_theirs", summon(Arrive::Become, 1 - HUMAN, &[4], medal(9, 1 - HUMAN))),
            ("split", summon(Arrive::Token, HUMAN, &[0, 3, 4], medal(5, HUMAN))),
            ("strike", ruin(vec![(theirs[0], How::Shatter)], medal(1, HUMAN))),
            ("strike_all", ruin(theirs.iter().map(|&r| (r, How::Shatter)).chain([(CardRef::spell_trap(1 - HUMAN, 2), How::Cut)]).collect(), medal(1, HUMAN))),
            ("scan", fetch(HUMAN, 1)),
            ("scan_theirs", fetch(1 - HUMAN, 2)),
            ("fires", life(1 - HUMAN, -1000, medal(2, HUMAN))),
            ("fires_theirs", life(HUMAN, -200, medal(2, 1 - HUMAN))),
            ("pours", life(HUMAN, 200, medal(4, HUMAN))),
            ("pours_theirs", life(1 - HUMAN, 400, curse.clone())),
            ("stop", block(HUMAN, 500, 0, vec![medal(7, HUMAN)])),
            ("stop_theirs", block(1 - HUMAN, 500, 0, vec![medal(7, 1 - HUMAN)])),
            ("cut", block(HUMAN, 800, 400, vec![medal(7, HUMAN)])),
            ("cut_theirs", block(1 - HUMAN, 1000, 250, vec![curse_of(HUMAN), medal(7, 1 - HUMAN), medal(1, 1 - HUMAN)])),
            ("stop_direct", fight(theirs[0], None, Some((HUMAN, 1900, 0)), &[])),
            ("stop_direct_theirs", fight(mine[0], None, Some((1 - HUMAN, 1900, 0)), &[])),
            ("cut_battle", fight(theirs[0], Some(mine[0]), Some((HUMAN, 1000, 500)), &[])),
            ("shell", fight(theirs[0], Some(mine[0]), None, &[mine[0]])),
            ("shell_theirs", fight(mine[0], Some(theirs[0]), None, &[theirs[0]])),
            ("shell_attacker", fight(mine[0], Some(theirs[0]), None, &[mine[0]])),
            ("guard", guard(mine.iter().chain(&theirs).copied().chain([CardRef::spell_trap(1 - HUMAN, 2)]).collect())),
            ("clamp", clamp(CardRef::spell_trap(1 - HUMAN, 2), true, medal(8, HUMAN))),
            ("clamp_theirs", clamp(CardRef::spell_trap(HUMAN, 1), true, medal(0, 1 - HUMAN))),
            ("clamp_stays", clamp(mine[0], false, medal(0, 1 - HUMAN))),
        ];
        // The sigils with an effect of their own, both players'.
        use crate::fx::{Count, Counted, Eye, LifeOwn, Own, Prelude};
        let special = |file: &str, name: &str, own, owner: usize| Medal { icon: Some(format!("{ROOT}/assets/img/sigils/{file}.png").into()), name: name.into(), owner, own: Some(own), ..Medal::default() };
        let mut own: Vec<(String, Shown)> = Vec::new();
        for p in [HUMAN, 1 - HUMAN] {
            let (q, mine, theirs) = (1 - p, at_monster(p), at_monster(1 - p));
            let mut add = |n: &str, s: Shown| own.push((format!("own_{n}{}", if p == HUMAN { "" } else { "_theirs" }), s));
            let changes = |player: usize, from: i32, to: i32, m: Option<Medal>, own| Shown::Life(Life { burn: to < from, who: vec![LpChange { player, from, to }], by: None, sigil: m, blocked: None, own: Some(own) });
            add("phoenix", changes(p, 0, 1000, Some(special("PhoenixFeather", "Phoenix Feather", Own::Rebirth, p)), LifeOwn::Rebirth { sacred: false }));
            add("sacred", changes(p, 0, 1000, Some(special("SacredPhoenix", "Sacred Phoenix", Own::Sacred, p)), LifeOwn::Rebirth { sacred: true }));
            add("clock", changes(q, 8000, 7300, Some(special("DoomsdayClock", "Doomsday Clock", Own::Clock, p)), LifeOwn::Clock { strikes: 4, stored: 0 }));
            add("clock_kept", changes(q, 8000, 6900, Some(special("DoomsdayClock", "Doomsday Clock", Own::Clock, p)), LifeOwn::Clock { strikes: 2, stored: 600 }));
            add("crown", changes(q, 8000, 7000, Some(special("InfernoCrown", "Inferno Crown", Own::Crown, p)), LifeOwn::Crown { from: mine[0] }));
            let remedy = Medal { cursed: true, ..special("ReversedRemedy", "Reversed Remedy", Own::Remedy, p) };
            for (n, to) in [("remedy", 8500), ("remedy_burns", 7000)] {
                let Shown::Life(mut l) = changes(p, 8000, to, None, LifeOwn::Turned { by: remedy.clone() }) else { unreachable!() };
                l.by = Some(CardRef::spell_trap(q, 2));
                add(n, Shown::Life(l));
            }
            let Shown::Life(mut l) = block(p, 1000, 600, vec![special("RetributionWard", "Retribution Ward", Own::Reflect, p)]) else { unreachable!() };
            l.own = Some(LifeOwn::Reflect { back: LpChange { player: q, from: 8000, to: 7600 } });
            add("ward", Shown::Life(l));
            for (n, direct) in [("doll", true), ("doll_battle", false)] {
                let Shown::Clash(Playing::Clash(mut c), end) = fight(theirs[0], (!direct).then_some(mine[0]), Some((p, 1000, 0)), &[]) else { unreachable!() };
                c.blocked.as_mut().unwrap().medals = vec![special("StrawDoll", "Straw Doll", Own::Doll, p)];
                add(n, Shown::Clash(Playing::Clash(c), end));
            }
            for (n, how, m) in [("circle", Arrive::Circle, special("ImmortalDarkMagic", "Immortal Dark Magic", Own::Circle, p)), ("arch", Arrive::Arch, special("FusionGate", "Fusion Gate", Own::Arch, p)), ("hands", Arrive::Hands, special("UndyingLegion", "Undying Legion", Own::Hands, p))] {
                add(n, summon(how, p, &[4], m));
            }
            let row = |i| CardRef::new(p, Location::Deck, i);
            let f = Fetch { medal: special("ImmortalDarkMagic", "Immortal Dark Magic", Own::Circle, p), cards: vec![Drawn { player: p, card, nth: 0, from: Some(Ghost { aloft: true, ..Ghost::new(card, row(0), row(0)) }) }] };
            let end = f.end();
            add("page", Shown::Clash(Playing::Fetch(f), end));
            let relic = special("SolemnRelic", "Solemn Relic", Own::Verdict, p);
            add("relic", clamp(CardRef::spell_trap(q, 2), true, relic.clone()));
            add("relic_stays", clamp(theirs[0], false, relic));
            for (n, which) in [("chaos", 0), ("elements", 1), ("elements_two", 2)] {
                let m = if which == 0 { special("chaosorb", "Chaos Orb", Own::Chaos, p) } else { special("FourElements", "Four Elements", Own::Elements, p) };
                let of = |f: &str| special(f.trim_end_matches(".png"), "", Own::Chaos, p);
                let first = if which == 0 {
                    Prelude::Chaos { medals: vec![of("lightorb"), of("darkorb"), m.clone()], on: mine.iter().enumerate().map(|(i, &r)| (r, i % 2 == 0)).collect() }
                } else {
                    Prelude::Elements { medals: Prelude::ORBS.iter().map(|o| of(o.1)).collect(), lit: if which == 1 { (0..6).collect() } else { vec![0, 5] } }
                };
                let on = mine.iter().map(|&r| Stamped { medals: vec![m.clone()], ..stamped(r, 1, [400, 400]) }).collect();
                let i = Imprint { on, first: Some(first) };
                let end = i.end();
                add(n, Shown::Clash(Playing::Imprint(i), end));
            }
            let eye = special("EyeOfTheTyphoon", "Eye of the Typhoon", Own::Eye, p);
            add("eye_storm", ruin(vec![(CardRef::spell_trap(q, 2), How::Twist)], eye.clone()));
            add("eye", Shown::Clash(Playing::Eye(Eye { medal: eye, on: theirs.iter().map(|&r| (r, card)).collect(), seen: p == HUMAN }), Eye::END));
            let third = special("TheThirdGate", "The Third Gate", Own::Count, p);
            let c = Count { medal: third, cards: [1, 2, 3].map(|n| Counted { player: p, card, n }).to_vec(), of: 3 };
            let end = c.end();
            add("count", Shown::Clash(Playing::Count(c), end));
            let shut = SigilCue { show: SigilShow::Shut, medals: vec![Medal { cursed: true, ..special("NarrowGate", "Narrow Gate", Own::Shutters, p) }] };
            let end = shut.end();
            add("shut", Shown::Clash(Playing::Sigil(shut), end));
        }
        let all = all.into_iter().map(|(n, cue)| {
            let end = cue.end();
            (n, Shown::Clash(Playing::Sigil(cue), end))
        });
        for (name, cue) in all.chain(works).map(|(n, s)| (n.to_string(), s)).chain(own).filter(|(n, _)| only.as_ref().is_none_or(|o| if let Some(o) = o.strip_suffix('*') { n.starts_with(o) } else { o == n })) {
            let end = match &cue {
                Shown::Clash(_, end) => *end,
                Shown::Life(l) => l.dur().as_secs_f32() * 1000.0,
            };
            let times = at.clone().unwrap_or_else(|| (1..=9).map(|i| end * i as f32 / 10.0).collect());
            let mut sheet = image::RgbaImage::new(if at.is_some() { 1280 } else { 1920 }, if at.is_some() { 800 * times.len() as u32 } else { 1200 });
            for (i, ms) in times.into_iter().enumerate() {
                let mut v = view(&duel);
                let player = |p: usize| hud::PlayerHud { name: if p == HUMAN { "You" } else { "Opponent" }.into(), lp: 8000, start_lp: 8000, active: p == HUMAN, avatar: true, glow: None, counters: None, coins: None };
                v.hud = Some(Hud { players: [player(0), player(1)], center: "Turn 3".into(), turn: 3, over: false, shadow: false, clock: 0.0, phase: duel_core::Phase::Main1, enabled: vec![], hover: None, pad_focus: None, labels: vec![], badges: vec![], chain: vec![], effect: None });
                match &cue {
                    Shown::Clash(p, _) => {
                        let c = clash::ClashView { playing: p.clone(), ms, lights: [clash::lights(None); 2], tokens: Vec::new() };
                        v.hud.as_mut().unwrap().effect = Some(HudEffect::Clash(Box::new(c.clone())));
                        v.fx.clash = Some(c);
                    }
                    Shown::Life(l) => {
                        v.hud.as_mut().unwrap().effect = Some(HudEffect::Life(l.clone(), ms));
                        v.fx.life = Some((l.clone(), ms));
                    }
                }
                let f = r.render(1280, 800, &v).unwrap();
                let mut c = f.field;
                if let Some(o) = &f.over {
                    c.lay(o);
                }
                for p in c.px.as_chunks_mut::<4>().0 {
                    p.swap(0, 2);
                }
                let img = image::RgbaImage::from_raw(1280, 800, c.px).unwrap();
                if at.is_some() {
                    image::imageops::replace(&mut sheet, &img, 0, 800 * i as i64);
                } else {
                    let small = image::imageops::thumbnail(&img, 640, 400);
                    image::imageops::replace(&mut sheet, &small, 640 * (i as i64 % 3), 400 * (i as i64 / 3));
                }
            }
            sheet.save(format!("{out}/{name}.png")).unwrap();
        }
    }

    /// Writes a frame to `$SCENE_OUT` (e.g. for checking the layout by eye).
    /// `$SCENE_FACE` = `sigil` or `curse` shows a sigil's or the boss's
    /// curse's face activating instead of a card (a Shadow Duel's for a curse).
    #[test]
    fn render_snapshot() {
        let Ok(out) = std::env::var("SCENE_OUT") else { return };
        let face = std::env::var("SCENE_FACE").ok().map(|k| {
            let curse = k == "curse";
            hud::ShowFace {
                name: if curse { "Rain of Mercy" } else { "Immortal Dark Magic" }.into(),
                curse,
                word: "RELIC",
                owner: if curse { "Yugi Muto" } else { "Yours" }.into(),
                theirs: curse,
                text: if curse {
                    "At the start of your opponent's Standby Phase, they gain 400 LP."
                } else {
                    "When you Normal Summon a Spellcaster monster: You can Special Summon 1 \"Dark Magician\" monster from your Deck, and add 1 card that mentions \"Dark Magician\" from your Deck to your hand."
                }
                .into(),
                icon: (!curse).then(|| format!("{}/assets/img/sigils/ImmortalDarkMagic.png", crate::paths::ROOT).into()),
            }
        });
        let duel = sample_duel();
        let mut r = renderer(&duel);
        let sel = [CardRef::monster(1, 2), CardRef::hand(HUMAN, 1)];
        let mut v = view(&duel);
        v.hover = Some(CardRef::hand(HUMAN, 2));
        v.selectable = &sel;
        // An attack in progress and a glowing spell/trap zone, for checking
        // the effects by eye.
        v.fx = FxView {
            arrow: Some((CardRef::monster(HUMAN, 0), Some(CardRef::monster(1 - HUMAN, 2)))),
            glow: Some(CardRef::spell_trap(HUMAN, 4)),
            ghosts: Vec::new(),
            time: 0.3,
            ..Default::default()
        };
        let player = |p: usize| hud::PlayerHud {
            name: if p == HUMAN { "You" } else { "Opponent" }.into(),
            lp: duel.players[p].lp,
            start_lp: 8000,
            active: duel.turn_player == p,
            avatar: false,
            glow: None,
            counters: None,
            coins: None,
        };
        v.hud = Some(Hud {
            players: [player(0), player(1)],
            center: format!("Turn {} \u{B7} Your turn", duel.turn),
            turn: duel.turn,
            over: false,
            shadow: face.as_ref().is_some_and(|f| f.curse),
            clock: 0.0,
            phase: duel_core::Phase::Main1,
            enabled: vec![hud::HudButton::Phase(duel_core::Phase::Battle), hud::HudButton::Phase(duel_core::Phase::End)],
            hover: Some(hud::HudButton::Phase(duel_core::Phase::Battle)),
            pad_focus: None,
            labels: vec![
                hud::StatPlate { r: CardRef::monster(HUMAN, 0), atk: 1400, def: 800, base_atk: 1200, base_def: 800, defense: false },
                hud::StatPlate { r: CardRef::monster(HUMAN, 1), atk: 1600, def: 1100, base_atk: 1600, base_def: 1400, defense: true },
            ],
            badges: vec![],
            chain: vec![],
            effect: Some(HudEffect::Showcase {
                card: duel.players[HUMAN].hand[0],
                token_from: None,
                style: crate::fx::ShowStyle::Activate,
                t: 0.6,
                face,
            }),
        });
        r.render(1280, 800, &v).unwrap(); // warm-up (pipeline, targets)
        let t0 = std::time::Instant::now();
        let c = r.render(1280, 800, &v).unwrap().field;
        eprintln!("render: {:?}", t0.elapsed());
        let mut rgba = c.px.clone();
        for p in rgba.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
        }
        image::RgbaImage::from_raw(c.w as u32, c.h as u32, rgba).unwrap().save(out).unwrap();
    }
}
