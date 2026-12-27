//! The ace entrance (the mockup's Cut-in and meteor, `card-fx-picks.js` in
//! `docs/design/ui-themes/`, drawn by `scene::clash::ace`): a duelist's
//! strongest monsters, whoever Summons them. A cut-in first, once a Duel for
//! each; then the monster's own kind of Summon, and out of that a meteor,
//! which lands in its zone by its Attribute. A Flip Summon has no meteor.

use super::*;

/// How a meteor lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Dark,
    Light,
    Fire,
    Water,
    Wind,
    Earth,
    Divine,
}
use Element::*;

impl Element {
    /// cards.db's name for it.
    pub fn of(attribute: &str) -> Option<Self> {
        Some(match attribute {
            "dark" => Dark,
            "light" => Light,
            "fire" => Fire,
            "water" => Water,
            "wind" => Wind,
            "earth" => Earth,
            "divine" => Divine,
            _ => return None,
        })
    }
}

/// The monsters with an entrance, their Attribute, and where to centre the
/// cut-in on their artwork, from its top (0) to its bottom (1). An ace should
/// stay rare: not a Deck's usual monsters.
#[rustfmt::skip]
const ACES: [(CardId, Element, f32); 79] = [
    (46986414, Dark, 0.29), // Dark Magician
    (36996508, Dark, 0.29), // (its other artwork)
    (98502113, Dark, 0.29), // Dark Paladin
    (40737112, Dark, 0.29), // Dark Magician of Chaos
    (89631139, Light, 0.42), // Blue-Eyes White Dragon
    (23995346, Light, 0.42), // Blue-Eyes Ultimate Dragon
    (91998119, Light, 0.29), // XYZ-Dragon Cannon
    (74677422, Dark, 0.42), // Red-Eyes Black Dragon
    (11901678, Dark, 0.42), // Black Skull Dragon
    (57046845, Light, 0.42), // Gearfried the Swordmaster
    (45231177, Fire, 0.42), // Flame Swordsman
    (52040216, Wind, 0.24), // Harpie's Pet Dragon
    (12206212, Wind, 0.29), // Harpie Lady Sisters
    (37267041, Light, 0.29), // Silent Swordsman LV7
    (72443568, Light, 0.34), // Silent Magician LV8
    (78193831, Earth, 0.34), // Buster Blader
    (53183600, Light, 0.42), // Blue-Eyes Toon Dragon
    (64631466, Dark, 0.42), // Relinquished
    (63519819, Dark, 0.42), // Thousand-Eyes Restrict
    (31829185, Dark, 0.34), // Dark Necrofear
    (97642679, Dark, 0.2), // Dark Master - Zorc
    (10000010, Divine, 0.24), // The Winged Dragon of Ra
    (10000000, Divine, 0.24), // Obelisk the Tormentor
    (10000020, Divine, 0.42), // Slifer the Sky Dragon
    (102380, Fire, 0.6), // Lava Golem
    (81480460, Dark, 0.42), // Barrel Dragon
    (18891691, Earth, 0.24), // Perfect Machine King
    (38670435, Earth, 0.42), // Black Tyranno
    (65287621, Earth, 0.42), // Dark Driceratops
    (91512835, Earth, 0.42), // Insect Queen
    (48579379, Earth, 0.42), // Perfectly Ultimate Great Moth
    (19877898, Wind, 0.42), // Ultimate Insect LV7
    (37721209, Water, 0.42), // Levia-Dragon - Daedalus
    (3643300, Water, 0.34), // The Legendary Fisherman
    (77585513, Dark, 0.29), // Jinzo
    (88619463, Dark, 0.34), // Sorcerer of Dark Magic
    (50725996, Dark, 0.42), // Dark Magician Knight
    (53839837, Dark, 0.29), // Vampire Lord
    (22056710, Dark, 0.2), // Vampire Genesis
    (29155212, Dark, 0.34), // Pumpking the King of Ghosts
    (48948935, Dark, 0.34), // Masked Beast Des Gardius
    (49064413, Dark, 0.42), // The Masked Beast
    (89194033, Earth, 0.42), // Mystical Beast of Serket
    (98745000, Light, 0.2), // Mystical Knight of Jackal
    (62473983, Dark, 0.29), // Gravekeeper's Chief
    (86327225, Light, 0.29), // Shinato, King of a Higher Plane
    (76862289, Fire, 0.42), // Yamata Dragon
    (75745607, Fire, 0.24), // Hino-Kagu-Tsuchi
    (48229808, Fire, 0.24), // Horus the Black Flame Dragon LV8
    (73879377, Wind, 0.24), // Armed Dragon LV7
    (54752875, Light, 0.2), // Twin-Headed Thunder Dragon
    (25833572, Dark, 0.2), // Gate Guardian
    (75347539, Earth, 0.42), // Valkyrion the Magna Warrior
    (21175632, Light, 0.24), // St. Joan
    (18378582, Light, 0.2), // Archlord Zerato
    (68007326, Light, 0.2), // Guardian Angel Joan
    (39674352, Water, 0.2), // Gogiga Gagagigo
    (92377303, Dark, 0.24), // Dark Sage
    (30778711, Dark, 0.2), // Shadow Ghoul
    (47150851, Earth, 0.2), // Guardian Grarl
    (53982768, Dark, 0.24), // Dark Ruler Ha Des
    (76232340, Earth, 0.42), // Sengenjin
    (62121, Dark, 0.42), // Castle of Dark Illusions
    (87997872, Light, 0.24), // Theinen the Great Sphinx
    (15013468, Light, 0.29), // Andro Sphinx
    (72989439, Light, 0.29), // Black Luster Soldier - Envoy of the Beginning
    (82301904, Dark, 0.42), // Chaos Emperor Dragon - Envoy of the End
    (26205777, Fire, 0.2), // Thestalos the Firestorm Monarch
    (4929256, Water, 0.2), // Mobius the Frost Monarch
    (51945556, Light, 0.29), // Zaborg the Thunder Monarch
    (99267150, Dark, 0.42), // Five-Headed Dragon
    (27134689, Earth, 0.2), // Master of Oz
    (66889139, Wind, 0.42), // Gaia the Dragon Champion
    (5405694, Earth, 0.34), // Black Luster Soldier
    (30208479, Dark, 0.42), // Magician of Black Chaos
    (61441708, Fire, 0.42), // Sacred Phoenix of Nephthys
    (70781052, Dark, 0.42), // Summoned Skull
    (36354007, Light, 0.42), // Gilford the Lightning
    (38999506, Dark, 0.42), // Cosmo Queen
];

fn find(card: CardId) -> Option<&'static (CardId, Element, f32)> {
    ACES.iter().find(|a| a.0 == card)
}

/// Where to centre the cut-in on `card`'s artwork.
pub fn face(card: CardId) -> f32 {
    find(card).map_or(0.42, |a| a.2)
}

/// An ace's entrance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ace {
    pub element: Element,
    /// The pile it is Special Summoned from: a gate opens there. `None`: its
    /// own zone (or the hand, `Arrival::from`).
    pub out_of: Option<CardRef>,
    /// Its cut-in has just played: the field is dark still.
    pub cut_in: bool,
}

impl Ace {
    pub(super) fn of(card: CardId) -> Option<Self> {
        find(card).map(|a| Self { element: a.1, out_of: None, cut_in: false })
    }

    /// How long the cut-in is.
    pub(super) const CUT_IN: Duration = Duration::from_millis(1120);

    pub(super) fn cut_in_sounds() -> Vec<TimedSound> {
        vec![(0.0, Sfx::Whoosh, 1.0, 1.0), (160.0, Sfx::PackRoar, 0.9, 1.0)]
    }

    /// The gods and the largest land harder.
    fn landing(&self) -> (Sfx, f32) {
        match self.element {
            Fire => (Sfx::PackFire, 0.7),
            Water => (Sfx::PackSwell, 0.7),
            Divine => (Sfx::ThunderLoud, 0.7),
            Light => (Sfx::PackSuper, 0.7),
            Dark => (Sfx::PackArcane, 0.7),
            Wind | Earth => (Sfx::PackClank, 0.7),
        }
    }
}

impl Summon {
    /// An ace's meteor: when it comes back into sight after it left, and when
    /// it lands.
    const FALLS: f32 = 300.0;
    const LANDS: f32 = 630.0;
    /// How far into the usual Fusion and Ritual Summon these begin.
    pub const WHIRL: f32 = 150.0;
    pub const STARS: f32 = 100.0;

    /// When an ace's meteor leaves.
    pub fn leaves(&self) -> f32 {
        match self.how {
            Arrive::Normal => 420.0,
            Arrive::Tribute => 760.0,
            Arrive::Fusion => 1080.0 - Self::WHIRL,
            Arrive::Ritual => 1720.0 - Self::STARS,
            _ => 640.0,
        }
    }

    /// When it is seen coming down.
    pub fn falls(&self) -> f32 {
        self.leaves() + Self::FALLS
    }

    /// The ace, if a meteor brings it.
    pub fn meteor(&self) -> Option<Ace> {
        self.ace.filter(|_| self.how != Arrive::Flip && !self.how.own())
    }

    pub(super) fn meteor_hit(&self) -> f32 {
        self.leaves() + Self::LANDS
    }

    /// When what it used has reached its pile.
    pub(super) fn meteor_used(&self) -> f32 {
        match self.how {
            Arrive::Tribute => self.meteor_hit() + Wreck::ARRIVES,
            Arrive::Ritual => Self::OFFERED - Self::STARS + Wreck::ARRIVES,
            _ => 1300.0 - Self::WHIRL,
        }
    }

    pub(super) fn meteor_sounds(&self, a: Ace) -> Vec<TimedSound> {
        let (go, hit) = (self.leaves(), self.meteor_hit());
        let mut out: Vec<TimedSound> = match self.how {
            Arrive::Fusion => vec![(110.0, Sfx::Fusion, 1.0, 1.0), (go, Sfx::PackBoom, 0.6, 1.0)],
            Arrive::Ritual => {
                let mut s = vec![(1480.0 - Self::STARS, Sfx::PackUltra, 0.7, 1.0)];
                s.extend((0..8).map(|i| (660.0 + i as f32 * 85.0, Sfx::Select, 0.5, 1.0 + 0.07 * i as f32)));
                s
            }
            _ => vec![(0.0, Sfx::PackRise, 0.6, 1.3)],
        };
        let (land, gain) = a.landing();
        out.extend([(go - 20.0, Sfx::Whoosh, 1.0, 0.8), (self.falls() + 40.0, Sfx::Whoosh, 1.0, 0.7), (hit, Sfx::PackBoom, 1.0, 0.75), (hit + 20.0, land, gain, 1.0), (hit + 20.0, Sfx::Summon, 1.0, 1.0)]);
        out
    }
}

impl Fx {
    /// `s` with an ace's entrance, if it Summons one face-up: its cut-in is
    /// queued before it, the first time in the Duel.
    pub(super) fn entrance(&mut self, s: &mut Summon, before: &[Player; 2], after: &[Player; 2]) {
        let [c] = s.cards[..] else { return };
        let Some(mut ace) = Ace::of(c.card).filter(|_| !c.face_down && !matches!(s.how, Arrive::Set | Arrive::Token)) else { return };
        let p = c.at.player;
        ace.out_of = match s.how {
            Arrive::Revive => c.grave.map(|q| pile(q, Location::Grave)),
            Arrive::Special if c.from.is_none() => [p, 1 - p].into_iter().find_map(|q| [Location::Deck, Location::Extra, Location::Banished].into_iter().find_map(|loc| travel::left(before, after, q, c.card, loc))),
            _ => None,
        };
        // Any artwork of it.
        let one = if c.card == 36996508 { 46986414 } else { c.card };
        ace.cut_in = self.entered.insert(one);
        s.ace = Some(ace);
        if ace.cut_in {
            self.queue.push_back(Cue::new(CueKind::CutIn(c.card), Ace::CUT_IN, None));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_aces_are_the_databases_monsters() {
        let db = crate::paths::load_db().unwrap();
        for (i, (id, el, face)) in ACES.iter().enumerate() {
            let c = db.get(*id).unwrap_or_else(|| panic!("{id} isn't a card"));
            assert_eq!(c.attribute.as_deref(), Some(format!("{el:?}").to_lowercase().as_str()), "{}", c.name);
            assert!((0.0..1.0).contains(face) && !ACES[..i].iter().any(|a| a.0 == *id), "{}", c.name);
        }
    }

    const DM: CardId = 46986414;

    fn players() -> [Player; 2] {
        [Player::new(vec![]), Player::new(vec![])]
    }

    fn up(card: CardId) -> Option<FieldCard> {
        Some(FieldCard::new(card, Position::FaceUpAttack, 1))
    }

    fn told(fx: &Fx) -> Vec<(&'static str, bool)> {
        fx.queue
            .iter()
            .map(|c| match &c.kind {
                CueKind::CutIn(_) => ("cut-in", false),
                CueKind::Summon(s) => ("summon", s.ace.is_some()),
                _ => ("other", false),
            })
            .collect()
    }

    #[test]
    fn an_ace_cuts_in_once_a_duel_whoever_plays_it() {
        let mut fx = Fx::new([8000, 8000]);
        for (p, card, want) in [(1, DM, vec![("cut-in", false), ("summon", true)]), (0, 36996508, vec![("summon", true)]), (0, 5, vec![("summon", false)])] {
            let mut before = players();
            before[p].hand = vec![card].into();
            let mut after = players();
            after[p].monsters[0] = up(card);
            fx.queue.clear();
            fx.push_events(&[Event::Summon { player: p, card, zone: 0, set: false }], &before, &after);
            assert_eq!(told(&fx), want);
        }
    }

    #[test]
    fn a_set_ace_gives_nothing_away() {
        let mut before = players();
        before[1].hand = vec![DM].into();
        let mut after = players();
        after[1].monsters[0] = Some(FieldCard::new(DM, Position::FaceDownDefense, 1));
        let mut fx = Fx::new([8000, 8000]);
        fx.push_events(&[Event::Summon { player: 1, card: DM, zone: 0, set: true }], &before, &after);
        assert_eq!(told(&fx), [("summon", false)]);
    }

    #[test]
    fn a_special_summon_opens_the_gate_where_the_ace_was() {
        for (loc, how) in [(Location::Hand, Arrive::Special), (Location::Deck, Arrive::Special), (Location::Grave, Arrive::Revive)] {
            let mut before = players();
            match loc {
                Location::Hand => before[0].hand = vec![7, DM].into(),
                Location::Deck => before[0].deck = vec![DM].into(),
                _ => before[0].graveyard.push(duel_core::pile::Card::from(DM)),
            }
            let mut after = players();
            after[0].monsters[2] = up(DM);
            if loc == Location::Grave {
                after[0].monsters[2].as_mut().unwrap().uid = before[0].graveyard.cards()[0].uid;
            }
            if loc == Location::Hand {
                after[0].hand = vec![7].into();
            }
            // Another beside it isn't in the same cue.
            after[0].monsters[3] = up(5);
            let mut fx = Fx::new([8000, 8000]);
            fx.push_events(&[Event::SpecialSummon { player: 0, card: 5, zone: 3 }, Event::SpecialSummon { player: 0, card: DM, zone: 2 }], &before, &after);
            assert_eq!(told(&fx), [("summon", false), ("cut-in", false), ("summon", true)]);
            let CueKind::Summon(s) = &fx.queue[2].kind else { panic!() };
            assert_eq!(s.how, how);
            match loc {
                Location::Hand => assert_eq!((s.cards[0].from, s.ace.unwrap().out_of), (Some((1, 0)), None)),
                _ => assert_eq!(s.ace.unwrap().out_of, Some(pile(0, loc))),
            }
        }
    }
}
