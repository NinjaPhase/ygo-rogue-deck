//! OCG Vol.2 as YGOScript: `core/scripts/series1/vol2/vol2.ygo`. Beyond Vol.1:
//! `special_summon` (Monster Reborn), `reveal` and destroying only a Spell
//! (De-Spell), and `lasts:` / `continuous:` (Swords of Revealing Light).

use duel_core::state::FieldCard;
use duel_core::*;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards");

const DARK_ENERGY: CardId = 4614116;
const LASER_CANNON_ARMOR: CardId = 77007920;
const VILE_GERMS: CardId = 39774685;
const MACHINE_CONVERSION_FACTORY: CardId = 25769732;
const RAISE_BODY_HEAT: CardId = 51267887;
const GOBLINS_SECRET_REMEDY: CardId = 11868825;
const FINAL_FLAME: CardId = 73134081;
const SWORDS: CardId = 72302403;
const MONSTER_REBORN: CardId = 83764718;
const DE_SPELL: CardId = 19159413;
const TRAP_HOLE: CardId = 4206964;

const CLAW_REACHER: CardId = 41218256; // fiend 1000/800
const KUMOOTOKO: CardId = 56283725; // insect 700/1400
const MAN_EATER: CardId = 93553943; // plant 800/600
const HOLOGRAH: CardId = 10859908; // machine 1100/700
const URABY: CardId = 1784619; // dinosaur 1500/800
const KAGEMUSHA: CardId = 15401633; // warrior 800/400
const KARBONALA_WARRIOR: CardId = 54541900; // fusion: not revivable unless properly summoned
const SILVER_FANG: CardId = 90357090;

fn db() -> CardDb {
    let mut db = CardDb::load(format!("{DIR}/cards.db")).unwrap();
    db.load_scripts_from(DIR).unwrap();
    db
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`.
fn duel(hand: &[CardId]) -> Duel {
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec().into();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn hand_ref(d: &Duel, id: CardId) -> CardRef {
    CardRef::hand(0, d.players[0].hand.iter().position(|&c| c == id).unwrap())
}

fn options(d: &Duel, id: CardId) -> Vec<Vec<CardRef>> {
    let source = hand_ref(d, id);
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) {
    let source = hand_ref(d, id);
    d.apply(Action::Activate { source, targets }).unwrap();
}

/// On to the next turn: through the phases, passing every window and
/// discarding down to the hand size limit (the first cards offered).
fn next_turn(d: &mut Duel) {
    let turn = d.turn;
    for _ in 0..100 {
        if d.turn != turn {
            return;
        }
        let legal = d.legal_actions();
        let a = [Action::EndTurn, Action::NextPhase, Action::Pass]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.into_iter().find(|a| matches!(a, Action::Pick { .. })))
            .expect("a way on");
        d.apply(a).unwrap();
    }
    panic!("the turn never ended");
}

#[test]
fn vol2s_cards_load_as_shells() {
    let db = db();
    for id in [DARK_ENERGY, LASER_CANNON_ARMOR, VILE_GERMS, MACHINE_CONVERSION_FACTORY, RAISE_BODY_HEAT, GOBLINS_SECRET_REMEDY, FINAL_FLAME, SWORDS, MONSTER_REBORN, DE_SPELL] {
        let c = db.get(id).unwrap();
        assert_eq!(c.effects.len(), 1, "{}", c.name);
        let e = &c.effects[0];
        assert_eq!(e.script.effect, 0, "{}", c.name);
    }
    // `lasts:` and `continuous:` become the engine's own.
    let swords = &db.get(SWORDS).unwrap().effects[0];
    let lasts = swords.lasts.as_ref().expect("lasts");
    assert_eq!((lasts.end_phases, lasts.of), (3, duel_core::effects::Controller::Opponent));
    assert!(matches!(swords.continuous.as_slice(), [duel_core::effects::Continuous::CannotAttack { who: duel_core::effects::Controller::Opponent }]));
}

#[test]
fn each_vol2_equip_gives_300_to_its_own_type() {
    for (equip, fits) in [
        (DARK_ENERGY, CLAW_REACHER),
        (LASER_CANNON_ARMOR, KUMOOTOKO),
        (VILE_GERMS, MAN_EATER),
        (MACHINE_CONVERSION_FACTORY, HOLOGRAH),
        (RAISE_BODY_HEAT, URABY),
    ] {
        let mut d = duel(&[equip]);
        place(&mut d, 0, 0, fits, Position::FaceUpAttack);
        place(&mut d, 0, 1, KAGEMUSHA, Position::FaceUpAttack);
        let mine = CardRef::monster(0, 0);
        assert_eq!(options(&d, equip), vec![vec![mine]], "{equip}");
        let (atk, def) = (d.atk(mine), d.def(mine));
        activate(&mut d, equip, vec![mine]);
        assert_eq!((d.atk(mine), d.def(mine)), (atk + 300, def + 300), "{equip}");
    }
}

#[test]
fn goblins_secret_remedy_and_final_flame() {
    let mut d = duel(&[GOBLINS_SECRET_REMEDY, FINAL_FLAME]);
    let (lp0, lp1) = (d.players[0].lp, d.players[1].lp);
    activate(&mut d, GOBLINS_SECRET_REMEDY, vec![]);
    activate(&mut d, FINAL_FLAME, vec![]);
    assert_eq!((d.players[0].lp, d.players[1].lp), (lp0 + 600, lp1 - 600));
}

#[test]
fn monster_reborn_summons_a_monster_from_either_gy() {
    let mut d = duel(&[MONSTER_REBORN]);
    assert!(options(&d, MONSTER_REBORN).is_empty(), "empty GYs");
    d.players[0].graveyard = vec![KAGEMUSHA].into();
    d.players[1].graveyard = vec![KARBONALA_WARRIOR, URABY].into();
    // Not the Fusion Monster that was never properly summoned.
    let opts = options(&d, MONSTER_REBORN);
    assert_eq!(opts.len(), 2, "{opts:?}");
    let uraby = CardRef::new(1, Location::Grave, 1);
    assert!(opts.contains(&vec![CardRef::new(0, Location::Grave, 0)]) && opts.contains(&vec![uraby]));
    activate(&mut d, MONSTER_REBORN, vec![uraby]);
    // No `position =`: the player chooses.
    assert_eq!(d.prompt().kind, duel_core::engine::PromptKind::ChoosePosition { card: MONSTER_REBORN, monster: URABY });
    assert_eq!(d.legal_actions(), vec![Action::ChoosePosition { defense: false }, Action::ChoosePosition { defense: true }]);
    d.apply(Action::ChoosePosition { defense: true }).unwrap();
    assert!(d.players[0].monsters.iter().flatten().any(|m| m.card == URABY && m.position == Position::FaceUpDefense));
    assert_eq!(d.prompt().kind, duel_core::engine::PromptKind::Idle);
    assert_eq!(d.players[1].graveyard, vec![KARBONALA_WARRIOR]);
    // No free Monster Zone: it can't be activated.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard = vec![KAGEMUSHA].into();
    for z in 0..5 {
        place(&mut d, 0, z, SILVER_FANG, Position::FaceUpAttack);
    }
    assert!(options(&d, MONSTER_REBORN).is_empty());
}

/// `target(..., select = true)`: De-Spell's pick always shows.
#[test]
fn de_spell_always_asks_for_its_target() {
    let mut d = duel(&[DE_SPELL]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(FINAL_FLAME, Position::FaceDownDefense, 0));
    assert_eq!(d.choices(hand_ref(&d, DE_SPELL)).len(), 1);
    // On the field: always shown, even alone (rule `pick-by-default`).
    assert_eq!(options(&d, DE_SPELL), vec![vec![CardRef::spell_trap(1, 0)]]);
}

#[test]
fn de_spell_destroys_a_spell_and_leaves_a_set_trap() {
    let mut d = duel(&[DE_SPELL, DE_SPELL]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceDownDefense, 0));
    d.players[1].spell_traps[1] = Some(FieldCard::new(FINAL_FLAME, Position::FaceDownDefense, 0));
    let (trap, spell) = (CardRef::spell_trap(1, 0), CardRef::spell_trap(1, 1));
    let opts = options(&d, DE_SPELL);
    assert!(opts.contains(&vec![trap]) && opts.contains(&vec![spell]), "{opts:?}");
    // A Set Trap: revealed, and left where it was.
    activate(&mut d, DE_SPELL, vec![trap]);
    assert_eq!(d.players[1].spell_traps[0].as_ref().map(|f| f.card), Some(TRAP_HOLE));
    // A Set Spell: destroyed.
    activate(&mut d, DE_SPELL, vec![spell]);
    assert!(d.players[1].spell_traps[1].is_none());
    assert!(d.players[1].graveyard.contains(&FINAL_FLAME));
    // Never itself, nor a face-up Trap.
    let mut d = duel(&[DE_SPELL]);
    d.players[1].spell_traps[0] = Some(FieldCard::new(TRAP_HOLE, Position::FaceUpAttack, 0));
    assert!(options(&d, DE_SPELL).is_empty());
}

#[test]
fn swords_flips_their_monsters_stops_attacks_and_lasts_three_of_their_end_phases() {
    let mut d = duel(&[SWORDS]);
    place(&mut d, 1, 0, URABY, Position::FaceUpAttack);
    place(&mut d, 1, 1, KAGEMUSHA, Position::FaceDownDefense);
    activate(&mut d, SWORDS, vec![]);
    assert!(d.players[1].monsters[1].as_ref().unwrap().position.is_face_up(), "flipped face-up");
    let on_field = |d: &Duel| d.players[0].spell_traps.iter().flatten().any(|s| s.card == SWORDS);
    assert!(on_field(&d), "it stays on the field");
    for n in 1..=3 {
        next_turn(&mut d);
        assert_eq!(d.turn_player, 1);
        // Their Battle Phase: no attack.
        while d.phase != Phase::Battle {
            d.apply(Action::NextPhase).unwrap();
        }
        assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::Attack { .. })), "their turn {n}");
        next_turn(&mut d);
        assert_eq!(on_field(&d), n < 3, "after their End Phase {n}");
    }
    assert!(d.players[0].graveyard.contains(&SWORDS));
}

#[test]
fn the_vol2_to_vol5_fusion_monsters_are_made_from_their_materials() {
    // Zombie Warrior, Kamionwizard, Mavelus (Vol.2), Barox, Rare Fish
    // (Vol.3), Pragtical (Vol.4), Rose Spectre of Dunn (Vol.5).
    const POLYMERIZATION: CardId = 24094653;
    let db = db();
    let id = |n: &str| db.find_by_name(n).unwrap();
    for (fusion, a, b) in [
        ("Zombie Warrior", "Skull Servant", "Battle Warrior"),
        ("Kamionwizard", "Mystical Elf", "Curtain of the Dark Ones"),
        ("Mavelus", "Tyhone", "Wings of Wicked Flame"),
        ("Barox", "Frenzied Panda", "Ryu-Kishin"),
        ("Rare Fish", "Fusionist", "Enchanting Mermaid"),
        ("Pragtical", "Trakodon", "Flame Viper"),
        ("Rose Spectre of Dunn", "Feral Imp", "Snakeyashi"),
    ] {
        let mut d = duel(&[POLYMERIZATION, id(a)]);
        d.players[0].extra = vec![id(fusion)].into();
        assert!(options(&d, POLYMERIZATION).is_empty(), "{fusion}: one material is not enough");
        d.players[0].hand.push(duel_core::pile::Card::from(id(b)));
        let options = options(&d, POLYMERIZATION);
        assert_eq!(options.len(), 1, "{fusion}");
        assert_eq!(options[0].len(), 3, "{fusion}: the Fusion Monster and its 2 materials");
    }
}
