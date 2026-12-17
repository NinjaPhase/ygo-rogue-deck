//! Flaming Eternity card effects (and the Rise of Destiny level-ups it
//! brings), against the real card database.

use duel_core::action::AttackTarget;
use duel_core::engine::PromptKind;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3, Normal
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4, Normal
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const MYSTICAL_ELF: CardId = 15025844; // LIGHT spellcaster 800/2000
const DARKFIRE_SOLDIER: CardId = 5388481; // FIRE pyro 1700/1150
const HYOSUBE: CardId = 2118022; // WATER aqua 1500/900
const FLYING_KAMAKIRI_2: CardId = 3134241; // WIND insect 1500/800
const HARPIE_LADY: CardId = 76812113; // WIND winged 1300/1400
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200
const GUARDIAN_OF_THE_LABYRINTH: CardId = 89272878; // Giltia's material
const GILTIA: CardId = 51828629; // LIGHT Fusion
const ST_JOAN: CardId = 21175632; // LIGHT Fusion
const KAZEJIN: CardId = 62340868; // WIND, Level 7
const RYU_RAN: CardId = 2964201; // FIRE, Level 7
const IRON_KNIGHT: CardId = 423705; // Gearfried the Iron Knight
const KURIBOH: CardId = 40640057; // 300/200
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const CHANGE_OF_HEART: CardId = 4031928;
const AXE_OF_DESPAIR: CardId = 40619825;
const TRAP_HOLE: CardId = 4206964;
const MIRROR_FORCE: CardId = 44095762;
const ULTIMATE_INSECT_LV3: CardId = 34088136;
const SILENT_SWORDSMAN_LV3: CardId = 1995985;

// Flaming Eternity.
const SACRED_PHOENIX: CardId = 61441708;
const HAND_OF_NEPHTHYS: CardId = 98446407;
const ULTIMATE_INSECT_LV5: CardId = 34830502;
const SILENT_SWORDSMAN_LV5: CardId = 74388798;
const GRANMARG: CardId = 60229110;
const ELEMENT_VALKYRIE: CardId = 97623219; // 1500/1200
const ELEMENT_DOOM: CardId = 23118924; // 1500/1200
const MAJI_GIRE_PANDA: CardId = 60102563; // 1000/800
const CATNIPPED_KITTY: CardId = 96501677;
const BEHEMOTH: CardId = 22996376; // 2700/1500, Level 7
const BIG_TUSKED_MAMMOTH: CardId = 59380081;
const KANGAROO_CHAMP: CardId = 95789089; // 1500/1700
const HYENA: CardId = 22873798;
const BLADE_RABBIT: CardId = 58268433;
const RESCUE_CAT: CardId = 14878871;
const ABARE_USHIONI: CardId = 89718302;
const MECHA_DOG_MARRON: CardId = 94667532; // 1000/1000
const BLAST_MAGICIAN: CardId = 21051146;
const CHIRON: CardId = 16956455;
const SWORDMASTER: CardId = 57046845; // Gearfried the Swordmaster
const BEN_KEI: CardId = 84430950; // 500/800, +1000 from the Axe
const SHADOWSLAYER: CardId = 20939559;
const GOLEM_SENTRY: CardId = 52323207;
const WHIRLWIND_PRODIGY: CardId = 15090429;
const FLAME_RULER: CardId = 41089128;
const FIREBIRD: CardId = 87473172; // 1000/800
const BRAIN_JACKER: CardId = 40267580;
const LIGHT_HEX: CardId = 15717011;
const DARK_HEX: CardId = 52101615;
const GATLING_DRAGON: CardId = 87751584;
const KING_DRAGUN: CardId = 13756293;
const DIVINE_DRAGON_RAGNAROK: CardId = 62113340;
const CHU_SKE: CardId = 8508055; // Beast 1200/0, Level 3, Normal
const FEATHER_OF_THE_PHOENIX: CardId = 49140998;
const LIGHTNING_VORTEX: CardId = 69162969;
const METEOR_OF_DESTRUCTION: CardId = 33767325;
const RELEASE_RESTRAINT: CardId = 75417459;
const BIG_MARCH: CardId = 1689516;
const POISON_FANGS: CardId = 76539047;
const SPELL_ABSORPTION: CardId = 51481927;
const SWORDS_OF_CONCEALING_LIGHT: CardId = 12923641;
const CENTRIFUGAL_FIELD: CardId = 1801154;
const RE_FUSION: CardId = 74694807;
const CROSS_COUNTER: CardId = 37083210;
const POLE_POSITION: CardId = 73578229;
const PENALTY_GAME: CardId = 967928;
const THREATENING_ROAR: CardId = 36361633;
const PHOENIX_WING_WIND_BLAST: CardId = 63356631;
const GOOD_GOBLIN: CardId = 9744376;
const BEAST_SOUL_SWAP: CardId = 35149085;
const ASSAULT_ON_GHQ: CardId = 62633180;
const DD_DYNAMITE: CardId = 8628798;
const DECK_DEVASTATION_VIRUS: CardId = 35027493;
const ELEMENTAL_BURST: CardId = 61411502;
const FORCED_CEASEFIRE: CardId = 97806240;

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang
/// with `deck` (player 0's) at the bottom.
fn duel_with(hand: &[CardId], deck: &[CardId]) -> Duel {
    let mut mine = deck.to_vec();
    mine.extend(vec![SILVER_FANG; 40 - deck.len()]);
    let (mut d, _) = Duel::new(db(), [mine, vec![SILVER_FANG; 40]], DuelConfig::default()).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
}

fn duel(hand: &[CardId]) -> Duel {
    duel_with(hand, &[])
}

fn place(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, pos: Position) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, pos, 0));
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    place(d, p, zone, id, Position::FaceUpAttack);
}

/// A card set face-down in a Spell & Trap Zone before this turn.
fn set_card(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceDownDefense, 0));
}

/// A face-up card in a Spell & Trap Zone (activated before this turn).
fn face_up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).unwrap())
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let source = hand_ref(d, 0, id);
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn activate_at(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

/// Use the first way offered to activate `source`.
fn use_at(d: &mut Duel, source: CardRef) -> Vec<Event> {
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
        .unwrap_or_else(|| panic!("{source:?} can't be used: {:?}", d.legal_actions()));
    d.apply(a).unwrap()
}

/// The targets offered for activating `source`.
fn options(d: &Duel, source: CardRef) -> Vec<Vec<CardRef>> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source: s, targets } if s == source => Some(targets),
            _ => None,
        })
        .collect()
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. } | PromptKind::Pick { .. })
}

fn declaring(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Declare { .. })
}

/// The cards offered by the pick asked now.
fn picks(d: &Duel) -> Vec<CardRef> {
    d.legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Pick { card } => Some(card),
            _ => None,
        })
        .collect()
}

/// Make the declaration that reads `label`.
fn declare(d: &mut Duel, label: &str) -> Vec<Event> {
    assert!(declaring(d), "not declaring: {:?}", d.prompt().kind);
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap()
}

/// Pass every window (but not a pick, declaration or coin call) until
/// something else is asked.
fn settle(d: &mut Duel) {
    for _ in 0..100 {
        if choosing(d) || declaring(d) || idle(d) || matches!(d.prompt().kind, PromptKind::CallCoin { .. }) {
            return;
        }
        d.apply(Action::Pass).unwrap();
    }
    panic!("never settled");
}

/// Resolve what is going on: pass every window, take the first pick and
/// declaration offered, until the duel is idle.
fn resolve(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        if idle(d) {
            return ev;
        }
        let a = match d.prompt().kind {
            PromptKind::Pick { .. } => Action::Pick { card: picks(d)[0] },
            PromptKind::Declare { .. } => d.legal_actions()[0].clone(),
            PromptKind::CallCoin { .. } => Action::CallCoin { heads: true },
            _ => Action::Pass,
        };
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Play on (passing every window, ending every turn) until `stop` holds.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..500 {
        if stop(d) {
            return ev;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::NextPhase, Action::EndTurn]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never got there");
}

/// Play on to `phase` of turn `turn`, with its turn player to act.
fn to(d: &mut Duel, turn: u32, phase: Phase) {
    play_until(d, |d| d.turn == turn && d.phase == phase && d.prompt().player == d.turn_player);
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) {
    d.apply(Action::Attack { attacker, target }).unwrap();
}

fn can_attack(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == zone))
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

fn summon(d: &mut Duel, id: CardId, tributes: Vec<usize>) {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.apply(Action::NormalSummon { hand_idx, tributes }).unwrap();
}

fn can_summon(d: &Duel, id: CardId, tributes: Vec<usize>) -> bool {
    let hand_idx = d.players[0].hand.iter().position(|&c| c == id).unwrap();
    d.legal_actions().contains(&Action::NormalSummon { hand_idx, tributes })
}

fn spell_traps(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].spell_traps.iter().flatten().map(|s| s.card).collect()
}

const M0: fn(usize) -> CardRef = |z| CardRef::monster(0, z);
const M1: fn(usize) -> CardRef = |z| CardRef::monster(1, z);
const ST0: fn(usize) -> CardRef = |z| CardRef::spell_trap(0, z);
const ST1: fn(usize) -> CardRef = |z| CardRef::spell_trap(1, z);
/// Answer the current pick prompt with `targets`.
fn pick(d: &mut Duel, targets: Vec<CardRef>) {
    match d.prompt().kind {
        PromptKind::ChooseTargets { source } => {
            d.apply(Action::Activate { source, targets }).unwrap();
        }
        PromptKind::Pick { .. } => {
            for card in targets {
                d.apply(Action::Pick { card }).unwrap();
            }
        }
        _ => panic!("not choosing: {:?}", d.prompt()),
    }
}

// ------------------------------------------------------------------ Tests

#[test]
fn every_flaming_eternity_effect_card_has_effects() {
    let db = db();
    let normals = [36119641, DIVINE_DRAGON_RAGNAROK, CHU_SKE, 35052053];
    let mut n = 0;
    for c in db.ids().into_iter().filter_map(|id| db.get(id)).filter(|c| c.set_code == "fet") {
        n += 1;
        assert_eq!(c.effects.is_empty(), normals.contains(&c.id), "{}", c.name);
    }
    assert_eq!(n, 60);
}

// ------------------------------------------------------- Sacred Phoenix

#[test]
fn sacred_phoenix_comes_back_next_standby_and_clears_spells_and_traps() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, SACRED_PHOENIX);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(d.players[0].graveyard.contains(&SACRED_PHOENIX));
    play_until(&mut d, |d| d.turn == 3 && monsters(d, 0).contains(&SACRED_PHOENIX));
    resolve(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
    assert!(d.players[1].graveyard.contains(&TRAP_HOLE));
}

#[test]
fn sacred_phoenix_stays_in_the_gy_when_destroyed_by_battle() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SACRED_PHOENIX);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(d.players[1].graveyard.contains(&SACRED_PHOENIX));
    play_until(&mut d, |d| d.turn == 4 && d.phase == Phase::Main1);
    assert!(!monsters(&d, 1).contains(&SACRED_PHOENIX));
}

#[test]
fn hand_of_nephthys_tributes_itself_and_another_for_the_phoenix() {
    let mut d = duel_with(&[], &[SACRED_PHOENIX]);
    up(&mut d, 0, 0, HAND_OF_NEPHTHYS);
    up(&mut d, 0, 1, CELTIC);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SACRED_PHOENIX]);
    assert!(d.players[0].graveyard.contains(&HAND_OF_NEPHTHYS) && d.players[0].graveyard.contains(&CELTIC));
    // No other monster: no activation.
    let mut d = duel_with(&[], &[SACRED_PHOENIX]);
    up(&mut d, 0, 0, HAND_OF_NEPHTHYS);
    assert!(!has_activation(&d, M0(0)));
}

// ------------------------------------------------------------ LV monsters

#[test]
fn ultimate_insect_lv3_levels_up_to_lv5_which_weakens_the_opponent() {
    let mut d = duel_with(&[], &[ULTIMATE_INSECT_LV5]);
    place(&mut d, 0, 0, ULTIMATE_INSECT_LV3, Position::FaceUpAttack);
    up(&mut d, 1, 0, CELTIC);
    play_until(&mut d, |d| d.turn == 3 && has_activation(d, M0(0)));
    assert_eq!(d.phase, Phase::Standby);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![ULTIMATE_INSECT_LV5]);
    assert_eq!(d.atk(M1(0)), 1400 - 500);
    // Summoned another way: no weakening.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ULTIMATE_INSECT_LV5);
    up(&mut d, 1, 0, CELTIC);
    assert_eq!(d.atk(M1(0)), 1400);
}

#[test]
fn silent_swordsman_lv3_levels_up_to_lv5() {
    let mut d = duel_with(&[], &[SILENT_SWORDSMAN_LV5]);
    place(&mut d, 0, 0, SILENT_SWORDSMAN_LV3, Position::FaceUpAttack);
    play_until(&mut d, |d| d.turn == 3 && has_activation(d, M0(0)));
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SILENT_SWORDSMAN_LV5]);
}

#[test]
fn silent_swordsman_lv5_is_unaffected_by_the_opponents_spells() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, SILENT_SWORDSMAN_LV5);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![SILENT_SWORDSMAN_LV5]);
    assert!(monsters(&d, 0).is_empty());
    // Its controller's own Spells still work.
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, SILENT_SWORDSMAN_LV5);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
}

// --------------------------------------------------------------- Monarch

#[test]
fn granmarg_destroys_a_set_card_when_tribute_summoned() {
    let mut d = duel(&[GRANMARG]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    up(&mut d, 1, 0, SILVER_FANG);
    summon(&mut d, GRANMARG, vec![0]);
    settle(&mut d);
    let opts = options(&d, M0(2));
    assert_eq!(opts, vec![vec![ST1(0)]], "face-up cards aren't Set");
    pick(&mut d, vec![ST1(0)]);
    resolve(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
}

// --------------------------------------------------------------- Elements

#[test]
fn element_valkyrie_gains_with_fire_and_element_doom_attacks_again_with_wind() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_VALKYRIE);
    assert_eq!(d.atk(M0(0)), 1500);
    up(&mut d, 1, 0, DARKFIRE_SOLDIER);
    assert_eq!(d.atk(M0(0)), 2000);

    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_DOOM);
    up(&mut d, 0, 1, FLYING_KAMAKIRI_2);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpAttack);
    place(&mut d, 1, 1, SILVER_FANG, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    settle(&mut d);
    if has_activation(&d, M0(0)) {
        use_at(&mut d, M0(0));
    }
    resolve(&mut d);
    assert!(can_attack(&d, 0), "it can attack again");
}

#[test]
fn element_valkyrie_cant_change_control_with_water_on_the_field() {
    for (water, stays) in [(true, true), (false, false)] {
        let mut d = duel(&[CHANGE_OF_HEART]);
        up(&mut d, 1, 0, ELEMENT_VALKYRIE);
        if water {
            up(&mut d, 1, 1, HYOSUBE);
        }
        let src = hand_ref(&d, 0, CHANGE_OF_HEART);
        if options(&d, src).contains(&vec![M1(0)]) {
            activate(&mut d, CHANGE_OF_HEART, vec![M1(0)]);
            resolve(&mut d);
        }
        assert_eq!(monsters(&d, 1).contains(&ELEMENT_VALKYRIE), stays, "WATER: {water}");
    }
}

#[test]
fn element_doom_negates_effect_monsters_it_destroys_with_earth() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ELEMENT_DOOM);
    up(&mut d, 0, 1, CELTIC);
    place(&mut d, 1, 0, MECHA_DOG_MARRON, Position::FaceUpAttack);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(d.players[1].graveyard.contains(&MECHA_DOG_MARRON));
    assert_eq!(d.players[0].lp, 8000, "Mecha-Dog Marron's effect is negated");
}

// ------------------------------------------------------------------ Beasts

#[test]
fn maji_gire_panda_grows_when_a_beast_is_destroyed() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, SILVER_FANG);
    up(&mut d, 1, 1, MAJI_GIRE_PANDA);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.atk(M1(1)), 1000 + 500);
}

#[test]
fn catnipped_kitty_zeroes_def_and_hides_behind_beasts() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CATNIPPED_KITTY);
    up(&mut d, 1, 0, MYSTICAL_ELF);
    activate_at(&mut d, M0(0), vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(d.def(M1(0)), 0);
    assert!(!has_activation(&d, M0(0)), "once per turn");

    // With another Beast on its side it can't be attacked.
    let mut d = duel(&[]);
    up(&mut d, 1, 0, CATNIPPED_KITTY);
    up(&mut d, 1, 1, SILVER_FANG);
    up(&mut d, 0, 0, CELTIC);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(0) }));
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(1) }));
}

#[test]
fn behemoth_can_be_summoned_with_one_tribute_as_a_2000_atk_monster() {
    let mut d = duel(&[BEHEMOTH]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard = vec![SILVER_FANG, CHU_SKE];
    assert!(can_summon(&d, BEHEMOTH, vec![0]));
    summon(&mut d, BEHEMOTH, vec![0]);
    settle(&mut d);
    let opts = options(&d, M0(2));
    assert!(!opts.is_empty() && opts.iter().all(|o| o.len() == 1), "{opts:?}");
    use_at(&mut d, M0(2));
    resolve(&mut d);
    assert_eq!(d.atk(M0(2)), 2000);
    assert_eq!(d.players[0].hand.len(), 1);

    // Two Tributes: full ATK and two Beasts back.
    let mut d = duel(&[BEHEMOTH]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, CELTIC);
    d.players[0].graveyard = vec![SILVER_FANG, CHU_SKE];
    summon(&mut d, BEHEMOTH, vec![0, 1]);
    settle(&mut d);
    use_at(&mut d, M0(2));
    resolve(&mut d);
    assert_eq!(d.atk(M0(2)), 2700);
    assert!(d.players[0].hand.contains(&SILVER_FANG) && d.players[0].hand.contains(&CHU_SKE));
}

#[test]
fn big_tusked_mammoth_stops_monsters_summoned_this_turn_attacking() {
    let mut d = duel_with(&[CELTIC], &[]);
    up(&mut d, 1, 0, BIG_TUSKED_MAMMOTH);
    up(&mut d, 0, 1, SILVER_FANG);
    d.turn = 3;
    summon(&mut d, CELTIC, vec![]);
    resolve(&mut d);
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
    let celtic = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == CELTIC)).unwrap();
    assert!(!can_attack(&d, celtic));
    assert!(can_attack(&d, 1));
}

#[test]
fn kangaroo_champ_turns_what_it_battled_to_defense() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, KURIBOH);
    place(&mut d, 1, 0, KANGAROO_CHAMP, Position::FaceUpDefense);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn hyena_calls_its_pack_when_destroyed_by_battle() {
    let mut d1 = duel(&[]);
    up(&mut d1, 0, 0, BEWD);
    d1.players[1].deck = vec![HYENA, HYENA, SILVER_FANG];
    up(&mut d1, 1, 0, HYENA);
    to_battle(&mut d1);
    attack(&mut d1, 0, AttackTarget::Monster(0));
    settle(&mut d1);
    let hyena = CardRef::grave(1, d1.players[1].graveyard.iter().position(|&c| c == HYENA).unwrap());
    play_until(&mut d1, |d| has_activation(d, hyena) || idle(d));
    use_at(&mut d1, hyena);
    settle(&mut d1);
    let p = picks(&d1);
    assert_eq!(p.len(), 2);
    pick(&mut d1, p);
    resolve(&mut d1);
    assert_eq!(monsters(&d1, 1), vec![HYENA, HYENA]);
}

#[test]
fn blade_rabbit_destroys_when_turned_to_defense() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BLADE_RABBIT);
    up(&mut d, 1, 0, CELTIC);
    d.turn = 3;
    d.apply(Action::ChangePosition { zone: 0 }).unwrap();
    settle(&mut d);
    pick(&mut d, vec![M1(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn rescue_cat_summons_two_beasts_that_die_at_the_end_phase() {
    let mut d = duel_with(&[], &[SILVER_FANG, CHU_SKE]);
    up(&mut d, 0, 0, RESCUE_CAT);
    use_at(&mut d, M0(0));
    settle(&mut d);
    let p = picks(&d);
    pick(&mut d, vec![p[0], p[1]]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0).len(), 2);
    assert!(d.players[0].graveyard.contains(&RESCUE_CAT));
    play_until(&mut d, |d| d.turn == 2);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn abare_ushioni_burns_the_loser_of_its_coin_call() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, ABARE_USHIONI);
    use_at(&mut d, M0(0));
    let ev = resolve(&mut d);
    let hit = d.players[0].lp == 7000 || d.players[1].lp == 7000;
    assert!(hit, "{ev:?}");
    assert_eq!(d.players[0].lp + d.players[1].lp, 15000);
    assert!(!has_activation(&d, M0(0)), "once per turn");
}

// ------------------------------------------------------ Monster effects

#[test]
fn mecha_dog_marron_burns_both_players_in_battle_and_the_opponent_otherwise() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, MECHA_DOG_MARRON);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1000);
    assert_eq!(d.players[1].lp, 8000 - 2000 - 1000);

    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 1, 0, MECHA_DOG_MARRON);
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 1000);
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn blast_magician_spends_a_counter_per_700_atk() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BLAST_MAGICIAN);
    d.players[0].monsters[0].as_mut().unwrap().spell_counters = 2;
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, BEWD);
    let opts = options(&d, M0(0));
    assert!(opts.contains(&vec![M1(0)]), "{opts:?}");
    assert!(!opts.contains(&vec![M1(1)]), "3000 ATK needs 5 counters");
    activate_at(&mut d, M0(0), vec![M1(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 0);
}

#[test]
fn blast_magician_gains_counters_from_spells() {
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, BLAST_MAGICIAN);
    activate(&mut d, POT, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().spell_counters, 1);
}

#[test]
fn chiron_discards_a_spell_to_destroy_a_spell_or_trap() {
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, CHIRON);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert!(spell_traps(&d, 1).is_empty());
    assert_eq!(d.players[0].graveyard, vec![POT]);
    // Without a Spell in hand: nothing.
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, CHIRON);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    assert!(!has_activation(&d, M0(0)));
}

#[test]
fn release_restraint_brings_gearfried_the_swordmaster_who_destroys_when_equipped() {
    let mut d = duel_with(&[RELEASE_RESTRAINT, AXE_OF_DESPAIR], &[SWORDMASTER]);
    up(&mut d, 0, 0, IRON_KNIGHT);
    up(&mut d, 1, 0, CELTIC);
    let src = hand_ref(&d, 0, RELEASE_RESTRAINT);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![SWORDMASTER]);
    activate(&mut d, AXE_OF_DESPAIR, vec![M0(2)]);
    settle(&mut d);
    if has_activation(&d, M0(2)) {
        use_at(&mut d, M0(2));
    }
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn gearfried_the_swordmaster_cant_be_normal_summoned() {
    let d = duel(&[SWORDMASTER]);
    assert!(!can_summon(&d, SWORDMASTER, vec![]));
}

#[test]
fn ben_kei_attacks_once_more_per_equip() {
    let mut d = duel(&[AXE_OF_DESPAIR]);
    up(&mut d, 0, 0, BEN_KEI);
    activate(&mut d, AXE_OF_DESPAIR, vec![M0(0)]);
    resolve(&mut d);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert!(can_attack(&d, 0));
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert!(!can_attack(&d, 0));
    assert_eq!(d.players[1].lp, 8000 - 2 * 1500);
}

#[test]
fn shadowslayer_attacks_directly_past_defense_monsters() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SHADOWSLAYER);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpDefense);
    to_battle(&mut d);
    assert!(d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SHADOWSLAYER);
    up(&mut d, 1, 0, CELTIC);
    to_battle(&mut d);
    assert!(!d.legal_actions().contains(&Action::Attack { attacker: 0, target: AttackTarget::Direct }));
}

#[test]
fn golem_sentry_flips_down_and_bounces_on_flip_summon() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GOLEM_SENTRY);
    up(&mut d, 1, 0, CELTIC);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert!(!d.players[0].monsters[0].as_ref().unwrap().position.is_face_up());
    play_until(&mut d, |d| d.turn == 3 && d.phase == Phase::Main1);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    if choosing(&d) {
        pick(&mut d, vec![M1(0)]);
    }
    resolve(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert!(d.players[1].hand.contains(&CELTIC));
}

#[test]
fn whirlwind_prodigy_counts_as_two_tributes_for_wind() {
    let mut d = duel(&[KAZEJIN, RYU_RAN]);
    up(&mut d, 0, 0, WHIRLWIND_PRODIGY);
    assert!(can_summon(&d, KAZEJIN, vec![0]));
    assert!(!can_summon(&d, RYU_RAN, vec![0]));
    let mut d = duel(&[RYU_RAN]);
    up(&mut d, 0, 0, FLAME_RULER);
    assert!(can_summon(&d, RYU_RAN, vec![0]));
}

#[test]
fn firebird_grows_when_your_winged_beast_is_destroyed() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, HARPIE_LADY);
    up(&mut d, 1, 1, FIREBIRD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert_eq!(d.atk(M1(1)), 1000 + 500);
}

#[test]
fn brain_jacker_takes_over_what_it_equips() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, BRAIN_JACKER, Position::FaceDownDefense);
    up(&mut d, 1, 0, CELTIC);
    d.turn = 3;
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    settle(&mut d);
    if choosing(&d) {
        pick(&mut d, vec![M1(0)]);
    }
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert!(spell_traps(&d, 0).contains(&BRAIN_JACKER));
}

// --------------------------------------------------------- Hex-Sealed

#[test]
fn the_light_hex_sealed_fusion_tributes_materials_for_a_light_fusion() {
    let mut d = duel(&[]);
    d.players[0].extra = vec![GILTIA, ST_JOAN];
    up(&mut d, 0, 0, LIGHT_HEX);
    up(&mut d, 0, 1, GUARDIAN_OF_THE_LABYRINTH);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![GILTIA]);
    assert!(d.players[0].graveyard.contains(&LIGHT_HEX));
    assert!(d.players[0].graveyard.contains(&GUARDIAN_OF_THE_LABYRINTH));
}

#[test]
fn the_dark_hex_sealed_fusion_wont_make_a_light_fusion() {
    let mut d = duel(&[]);
    d.players[0].extra = vec![GILTIA];
    up(&mut d, 0, 0, DARK_HEX);
    up(&mut d, 0, 1, GUARDIAN_OF_THE_LABYRINTH);
    assert!(!has_activation(&d, M0(0)));
}

// ------------------------------------------------------------- Fusions

#[test]
fn king_dragun_summons_dragons_and_shields_them() {
    let mut d = duel(&[BEWD]);
    up(&mut d, 0, 0, KING_DRAGUN);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert!(monsters(&d, 0).contains(&BEWD));
    assert!(!has_activation(&d, M0(0)), "once per turn");
}

#[test]
fn gatling_dragon_destroys_a_monster_per_heads() {
    for seed in 0..8 {
        let (mut d, _) =
            Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], DuelConfig { seed, ..DuelConfig::default() })
                .unwrap();
        while d.phase != Phase::Main1 {
            d.apply(Action::NextPhase).unwrap();
        }
        d.players[0].hand.clear();
        up(&mut d, 0, 0, GATLING_DRAGON);
        for z in 0..3 {
            up(&mut d, 1, z, CELTIC);
        }
        let mut ev = use_at(&mut d, M0(0));
        ev.extend(resolve(&mut d));
        let heads = ev
            .iter()
            .find_map(|e| match e {
                Event::CoinToss { results, .. } => Some(results.iter().filter(|&&h| h).count()),
                _ => None,
            })
            .unwrap();
        let gone = 4 - monsters(&d, 0).len() - monsters(&d, 1).len();
        assert_eq!(gone, heads, "seed {seed}");
    }
}

// ------------------------------------------------------------------ Spells

#[test]
fn a_feather_of_the_phoenix_puts_a_gy_card_on_top() {
    let mut d = duel(&[FEATHER_OF_THE_PHOENIX, CELTIC]);
    d.players[0].graveyard = vec![BEWD];
    activate(&mut d, FEATHER_OF_THE_PHOENIX, vec![CardRef::hand(0, 1), CardRef::grave(0, 0)]);
    resolve(&mut d);
    assert_eq!(d.players[0].deck.last(), Some(&BEWD));
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn lightning_vortex_destroys_the_opponents_face_up_monsters() {
    let mut d = duel(&[LIGHTNING_VORTEX, CELTIC]);
    up(&mut d, 1, 0, BEWD);
    place(&mut d, 1, 1, CELTIC, Position::FaceDownDefense);
    up(&mut d, 0, 0, SILVER_FANG);
    let src = hand_ref(&d, 0, LIGHTNING_VORTEX);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
    assert_eq!(monsters(&d, 0), vec![SILVER_FANG]);
}

#[test]
fn meteor_of_destruction_needs_the_opponent_above_3000() {
    let mut d = duel(&[METEOR_OF_DESTRUCTION]);
    let src = hand_ref(&d, 0, METEOR_OF_DESTRUCTION);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 7000);
    let mut d = duel(&[METEOR_OF_DESTRUCTION]);
    d.players[1].lp = 3000;
    assert!(!has_activation(&d, hand_ref(&d, 0, METEOR_OF_DESTRUCTION)));
}

#[test]
fn the_big_march_of_animals_boosts_beasts_per_beast() {
    let mut d = duel(&[BIG_MARCH]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 0, 1, CHU_SKE);
    up(&mut d, 0, 2, CELTIC);
    let src = hand_ref(&d, 0, BIG_MARCH);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 1200 + 400);
    assert_eq!(d.atk(M0(2)), 1400);
}

#[test]
fn poison_fangs_adds_500_to_beast_battle_damage() {
    let mut d = duel(&[]);
    face_up(&mut d, 0, 0, POISON_FANGS);
    up(&mut d, 0, 0, SILVER_FANG);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 1200 - 500);
}

#[test]
fn spell_absorption_gains_500_per_spell() {
    let mut d = duel(&[POT]);
    face_up(&mut d, 0, 0, SPELL_ABSORPTION);
    activate(&mut d, POT, vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8500);
}

#[test]
fn swords_of_concealing_light_sets_the_opponents_monsters_and_locks_them() {
    let mut d = duel(&[SWORDS_OF_CONCEALING_LIGHT]);
    up(&mut d, 1, 0, CELTIC);
    let src = hand_ref(&d, 0, SWORDS_OF_CONCEALING_LIGHT);
    use_at(&mut d, src);
    resolve(&mut d);
    assert!(!d.players[1].monsters[0].as_ref().unwrap().position.is_face_up());
    to(&mut d, 2, Phase::Main1);
    assert!(!d.legal_actions().contains(&Action::FlipSummon { zone: 0 }));
    assert!(!d.legal_actions().contains(&Action::ChangePosition { zone: 0 }));
    // Gone in its controller's second Standby Phase after activation.
    to(&mut d, 5, Phase::Main1);
    assert!(!spell_traps(&d, 0).contains(&SWORDS_OF_CONCEALING_LIGHT));
}

#[test]
fn centrifugal_field_brings_back_a_material_of_a_destroyed_fusion() {
    let mut d = duel(&[DARK_HOLE]);
    d.players[0].field_zone = Some(FieldCard::new(CENTRIFUGAL_FIELD, Position::FaceUpAttack, 0));
    up(&mut d, 0, 0, GILTIA);
    d.players[0].graveyard = vec![GUARDIAN_OF_THE_LABYRINTH, CELTIC];
    activate(&mut d, DARK_HOLE, vec![]);
    settle(&mut d);
    let field = CardRef::field_zone(0);
    play_until(&mut d, |d| has_activation(d, field) || choosing(d) || idle(d));
    if has_activation(&d, field) {
        let opts = options(&d, field);
        assert_eq!(opts, vec![vec![CardRef::grave(0, 0)]]);
        use_at(&mut d, field);
    }
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![GUARDIAN_OF_THE_LABYRINTH]);
}

#[test]
fn re_fusion_revives_a_fusion_monster_for_800() {
    let mut d = duel(&[RE_FUSION]);
    d.players[0].graveyard = vec![GILTIA];
    d.players[0].grave_proper = vec![GILTIA];
    let src = hand_ref(&d, 0, RE_FUSION);
    use_at(&mut d, src);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![GILTIA]);
    assert_eq!(d.players[0].lp, 7200);
    assert_eq!(d.players[0].spell_traps.iter().flatten().next().unwrap().equipped_to, Some(M0(2)));
}

// ------------------------------------------------------------------- Traps

#[test]
fn cross_counter_doubles_the_attackers_damage_and_destroys_it() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    place(&mut d, 1, 0, MYSTICAL_ELF, Position::FaceUpDefense);
    set_card(&mut d, 1, 0, CROSS_COUNTER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    play_until(&mut d, |d| has_activation(d, ST1(0)) || idle(d));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 8000 - 2 * 600);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn pole_position_shields_the_strongest_monster_from_spells() {
    let mut d = duel(&[DARK_HOLE]);
    face_up(&mut d, 1, 0, POLE_POSITION);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    d.turn = 3;
    while d.phase != Phase::Main2 {
        d.apply(Action::NextPhase).unwrap();
    }
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BEWD]);
    assert!(monsters(&d, 1).is_empty());
}

#[test]
fn penalty_game_skips_the_opponents_draw() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, PENALTY_GAME);
    d.players[1].hand = vec![CELTIC; 4];
    activate_at(&mut d, ST0(0), vec![]);
    settle(&mut d);
    if declaring(&d) {
        declare(&mut d, "Your opponent cannot draw during their next Draw Phase");
    }
    resolve(&mut d);
    to(&mut d, 2, Phase::Main1);
    assert_eq!(d.players[1].hand.len(), 4);
}

#[test]
fn threatening_roar_stops_the_attack() {
    let mut d = duel(&[]);
    set_card(&mut d, 1, 0, THREATENING_ROAR);
    up(&mut d, 0, 0, CELTIC);
    d.turn = 3;
    d.apply(Action::NextPhase).unwrap();
    play_until(&mut d, |d| has_activation(d, ST1(0)) || d.phase != Phase::Battle);
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert_eq!(d.phase, Phase::Battle);
    assert!(!can_attack(&d, 0));
}

#[test]
fn good_goblin_housekeeping_draws_more_for_each_copy_in_the_gy() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, GOOD_GOBLIN);
    d.players[0].graveyard = vec![GOOD_GOBLIN];
    let hand = d.players[0].hand.len();
    let deck = d.players[0].deck.len();
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    assert_eq!(d.players[0].hand.len(), hand + 2 - 1);
    assert_eq!(d.players[0].deck.len(), deck - 2 + 1);
}

#[test]
fn beast_soul_swap_swaps_for_a_beast_of_the_same_level() {
    let mut d = duel(&[CHU_SKE, BEHEMOTH]);
    set_card(&mut d, 0, 0, BEAST_SOUL_SWAP);
    up(&mut d, 0, 0, SILVER_FANG);
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    settle(&mut d);
    let p = picks(&d);
    assert_eq!(p.len(), 2, "Chu-Ske and the returned Silver Fang: {p:?}");
    let chu = *p.iter().find(|&&r| d.players[0].hand.get(r.idx) == Some(&CHU_SKE)).unwrap();
    pick(&mut d, vec![chu]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![CHU_SKE]);
}

#[test]
fn assault_on_ghq_mills_two() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ASSAULT_ON_GHQ);
    up(&mut d, 0, 0, CELTIC);
    let deck = d.players[1].deck.len();
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[1].deck.len(), deck - 2);
}

#[test]
fn dd_dynamite_burns_per_banished_card() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, DD_DYNAMITE);
    d.players[1].banished = vec![CELTIC, CELTIC, BEWD];
    activate_at(&mut d, ST0(0), vec![]);
    resolve(&mut d);
    assert_eq!(d.players[1].lp, 8000 - 900);
}

#[test]
fn deck_devastation_virus_destroys_weak_monsters_and_watches_draws() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, DECK_DEVASTATION_VIRUS);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, BEWD);
    d.players[1].hand = vec![SILVER_FANG, POT];
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
    assert_eq!(d.players[1].hand, vec![POT]);
    // The opponent's next draw: a Silver Fang, destroyed.
    to(&mut d, 2, Phase::Main1);
    assert!(!d.players[1].hand.contains(&SILVER_FANG));
}

#[test]
fn elemental_burst_tributes_four_attributes_to_clear_the_opponent() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, ELEMENTAL_BURST);
    up(&mut d, 0, 0, FLYING_KAMAKIRI_2);
    up(&mut d, 0, 1, HYOSUBE);
    up(&mut d, 0, 2, DARKFIRE_SOLDIER);
    up(&mut d, 0, 3, CELTIC);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 1, 0, MIRROR_FORCE);
    activate_at(&mut d, ST0(0), vec![M0(0), M0(1), M0(2), M0(3)]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert!(monsters(&d, 1).is_empty());
    assert!(spell_traps(&d, 1).is_empty());
}

#[test]
fn forced_ceasefire_stops_traps_this_turn() {
    let mut d = duel(&[CELTIC, POT]);
    set_card(&mut d, 0, 0, FORCED_CEASEFIRE);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    activate_at(&mut d, ST0(0), vec![CardRef::hand(0, 1)]);
    resolve(&mut d);
    summon(&mut d, CELTIC, vec![]);
    settle(&mut d);
    assert!(!has_activation(&d, ST1(0)));
}

#[test]
fn phoenix_wing_wind_blast_spins_a_card_to_the_top() {
    let mut d = duel(&[CELTIC]);
    set_card(&mut d, 0, 0, PHOENIX_WING_WIND_BLAST);
    up(&mut d, 1, 0, BEWD);
    activate_at(&mut d, ST0(0), vec![CardRef::hand(0, 0), M1(0)]);
    resolve(&mut d);
    assert_eq!(d.players[1].deck.last(), Some(&BEWD));
}
