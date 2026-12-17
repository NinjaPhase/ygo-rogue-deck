//! Dark Crisis card effects, against the real card database.

use duel_core::card::{CardKind, Subtype};
use duel_core::engine::PromptKind;
use duel_core::state::{FieldCard, GraveMark};
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");

// Cards from earlier sets.
const SILVER_FANG: CardId = 90357090; // EARTH beast 1200/800, Level 3
const CELTIC: CardId = 91152256; // EARTH warrior 1400/1200, Level 4
const BEWD: CardId = 89631139; // LIGHT dragon 3000/2500, Level 8
const SUMMONED_SKULL: CardId = 70781052; // DARK fiend 2500/1200, Level 6
const DARK_MAGICIAN: CardId = 46986414;
const FLAME_SWORDSMAN: CardId = 45231177;
const POLY: CardId = 24094653;
const POT: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const RAIGEKI: CardId = 12580477;
const MST: CardId = 5318639;
const LEGENDARY_SWORD: CardId = 61854111; // Warrior equip +300/+300
const AXE: CardId = 40619825; // Axe of Despair +1000
const HINOTAMA: CardId = 46130346; // 500 damage
const SNATCH_STEAL: CardId = 45986603;
const CHANGE_OF_HEART: CardId = 4031928;
const MONSTER_REBORN: CardId = 83764718;
const FISSURE: CardId = 66788016;
const TRAP_HOLE: CardId = 4206964;
const EXODIA: CardId = 33396948;
const EXODIA_PARTS: [CardId; 4] = [70903634, 7902349, 8124921, 44519536];

// Dark Crisis.
const VAMPIRE_LORD: CardId = 53839837;
const ARSENAL_SUMMONER: CardId = 85489096;
const ELMA: CardId = 74367458;
const CEAL: CardId = 10755153;
const GRARL: CardId = 47150851;
const BAOU: CardId = 73544866;
const KAYEST: CardId = 9633505;
const TRYCE: CardId = 46037213;
const CYBER_RAIDER: CardId = 39978267;
const REFLECT_BOUNDER: CardId = 2851070;
const WINGUARD: CardId = 90790253;
const DES_FERAL_IMP: CardId = 81985784;
const DD_DRAGON: CardId = 50939127;
const SHINATO: CardId = 86327225;
const DARK_FLARE_KNIGHT: CardId = 13722870;
const MIRAGE_KNIGHT: CardId = 49217579;
const BERSERK_DRAGON: CardId = 85605684;
const NECROSS: CardId = 12600382;
const PANDA: CardId = 9817927;
const LOYAL_GOBLIN: CardId = 35215622;
const DESPAIR: CardId = 71200730;
const MAJU: CardId = 8794435;
const FEAR: CardId = 34193084;
const CHICK: CardId = 61587183;
const DD_WARRIOR_LADY: CardId = 7572887;
const THOUSAND_NEEDLES: CardId = 33977496;
const SHINATOS_ARK: CardId = 60365591;
const DEAL_DARK_RULER: CardId = 6850209;
const CONTRACT_EXODIA: CardId = 33244944;
const DAGGER_ELMA: CardId = 69243953;
const BOW_CEAL: CardId = 95638658;
const AXE_GRARL: CardId = 32022366;
const FLAMBERGE: CardId = 68427465;
const ROD_KAYEST: CardId = 95515060;
const TWIN_SWORDS: CardId = 21900719;
const PRECIOUS_CARDS: CardId = 68304813;
const MINDS_EYE: CardId = 94793422;
const FAIRY_SPRING: CardId = 20188127;
const TOKEN_THANKSGIVING: CardId = 57182235;
const MORALE_BOOST: CardId = 93671934;
const NON_SPELLCASTING: CardId = 20065549;
const DD_GATE: CardId = 56460688;
const FINAL_ATTACK_ORDERS: CardId = 52503575;
const STAUNCH_DEFENDER: CardId = 92854392;
const OJAMA_TRIO: CardId = 29843091;
const OJAMA_TOKEN: CardId = 29843092;
const ARSENAL_ROBBER: CardId = 55348096;
const SKILL_DRAIN: CardId = 82732705;
const REALLY_ETERNAL_REST: CardId = 28121403;
const KAISER_GLIDER: CardId = 52824910;
const TRANSPORTER: CardId = 36261276;
const COST_DOWN: CardId = 23265313;
const ARCHFIEND_SOLDIER: CardId = 49881766;
const WATCHBEAR: CardId = 75375465;
const SASUKE_2: CardId = 11760174;
const GORG: CardId = 48768179;
const MEANAE: CardId = 74153887;
const MARRON: CardId = 11548522;
const GREAT_MAJU: CardId = 47942531;
const KOTETSU: CardId = 73431236;
const GOBLIN_OF_GREED: CardId = 425934;
const MEFIST: CardId = 46820049;
const VILEPAWN: CardId = 73219648;
const SHADOWKNIGHT: CardId = 9603356;
const DARKBISHOP: CardId = 35798491;
const DESROOK: CardId = 72192100;
const INFERNALQUEEN: CardId = 8581705;
const TERRORKING: CardId = 35975813;
const SKULL_ARCHFIEND: CardId = 61370518;
const LUNATITE: CardId = 7369217;
const TSUKUYOMI: CardId = 34853266;
const MUDORA: CardId = 82108372;
const KELDO: CardId = 80441106;
const KELBEK: CardId = 54878498;
const ZOLGA: CardId = 16268841;
const AGIDO: CardId = 16135253;
const FLAME_LORD: CardId = 60258960;
const ZORC: CardId = 97642679;
const SPELL_REPRODUCTION: CardId = 29228529;
const DRAGGED_DOWN: CardId = 16435215;
const INCANDESCENT_ORDEAL: CardId = 33031674;
const CONTRACT_ABYSS: CardId = 69035382;
const CONTRACT_DARK_MASTER: CardId = 96420087;
const FALLING_DOWN: CardId = 32919136;
const CHECKMATE: CardId = 69313735;
const CESTUS: CardId = 28106077;
const FINAL_COUNTDOWN: CardId = 95308449;
const ARCHFIENDS_OATH: CardId = 22796548;
const MUSTERING: CardId = 68191243;
const PANDEMONIUM: CardId = 94585852;
const ALTAR: CardId = 21070956;
const FROZEN_SOUL: CardId = 57069605;
const BATTLE_SCARRED: CardId = 94463200;
const DS_COMBINATION: CardId = 20858318;
const ARCHFIENDS_ROAR: CardId = 56246017;
const DICE_REROLL: CardId = 83241722;
const SPELL_VANISHING: CardId = 29735721;
const SAKURETSU: CardId = 56120475;
const RAY_OF_HOPE: CardId = 82529174;
const BLAST_TRIBUTE: CardId = 89041555;
const ANUBIS: CardId = 55256016;
const NIN_KEN_DOG: CardId = 11987744; // WIND beast-warrior 1800/1000, Level 4
const DD_TRAINER: CardId = 86498013; // DARK fiend 100/2000, Level 1
const OJAMA_GREEN: CardId = 12482652; // LIGHT beast 0/1000, Level 2

fn db() -> CardDb {
    CardDb::load(DB_PATH).unwrap()
}

/// Player 0 in Main Phase 1 of turn 1 holding `hand`; decks of Silver Fang.
fn duel(hand: &[CardId]) -> Duel {
    duel_seeded(hand, 0)
}

fn duel_seeded(hand: &[CardId], seed: u64) -> Duel {
    let cfg = DuelConfig { seed, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![SILVER_FANG; 40]], cfg).unwrap();
    d.players[0].hand = hand.to_vec();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d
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

/// A face-up Continuous Spell/Trap.
fn face_up_st(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].spell_traps[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

/// An Equip Card already equipped to the monster at `to`.
fn equip(d: &mut Duel, p: PlayerId, zone: usize, id: CardId, to: CardRef) {
    let mut fc = FieldCard::new(id, Position::FaceUpAttack, 0);
    fc.equipped_to = Some(to);
    d.players[p].spell_traps[zone] = Some(fc);
}

fn field_spell(d: &mut Duel, p: PlayerId, id: CardId) {
    d.players[p].field_zone = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn card_at(d: &Duel, r: CardRef) -> Option<CardId> {
    d.card_at(r)
}

fn hand_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::hand(p, d.players[p].hand.iter().position(|&c| c == id).expect("in hand"))
}

fn grave_ref(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::grave(p, d.players[p].graveyard.iter().position(|&c| c == id).expect("in GY"))
}

fn activate(d: &mut Duel, id: CardId, targets: Vec<CardRef>) -> Vec<Event> {
    let src = hand_ref(d, 0, id);
    d.apply(Action::Activate { source: src, targets }).unwrap()
}

fn act(d: &mut Duel, source: CardRef, targets: Vec<CardRef>) -> Vec<Event> {
    d.apply(Action::Activate { source, targets }).unwrap()
}

fn has_activation(d: &Duel, source: CardRef) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source: s, .. } if *s == source))
}

fn can_attack(d: &Duel, zone: usize) -> bool {
    d.legal_actions().iter().any(|a| matches!(a, Action::Attack { attacker, .. } if *attacker == zone))
}

fn can_attack_target(d: &Duel, zone: usize, target: AttackTarget) -> bool {
    d.legal_actions().contains(&Action::Attack { attacker: zone, target })
}

fn idle(d: &Duel) -> bool {
    d.prompt().kind == PromptKind::Idle
}

/// Pass every response window (both players) until something else is asked.
fn pass(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    while matches!(d.prompt().kind, PromptKind::Window { .. }) {
        ev.extend(d.apply(Action::Pass).unwrap());
    }
    ev
}

/// Make the declaration that reads `label`.
fn declare(d: &mut Duel, label: &str) -> Vec<Event> {
    if choosing(d) {
        choose(d, &[]);
    }
    assert!(matches!(d.prompt().kind, PromptKind::Declare { .. }), "not declaring: {:?}", d.prompt().kind);
    let opts = d.declare_options();
    let v = opts.iter().find(|(_, l)| l == label).unwrap_or_else(|| panic!("no {label} in {opts:?}")).0;
    d.apply(Action::Declare { value: v }).unwrap()
}

/// Take the first legal action (the first choice offered).
fn first(d: &mut Duel) -> Vec<Event> {
    let a = d.legal_actions()[0].clone();
    d.apply(a).unwrap()
}

fn picking(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::Pick { .. })
}

/// Pick the card `id` for the resolving effect.
fn pick_card(d: &mut Duel, id: CardId) -> Vec<Event> {
    assert!(picking(d), "not picking: {:?}", d.prompt().kind);
    let card = d.pick_options().into_iter().find(|&r| d.card_at(r) == Some(id)).expect("can pick it");
    d.apply(Action::Pick { card }).unwrap()
}

/// The targets (or costs) offered for the trigger being chosen, if any.
fn choosing(d: &Duel) -> bool {
    matches!(d.prompt().kind, PromptKind::ChooseTargets { .. })
}

/// Choose the activation whose targets are exactly `targets`.
fn choose(d: &mut Duel, targets: &[CardRef]) -> Vec<Event> {
    let a = d
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::Activate { targets: t, .. } if t.len() == targets.len() && targets.iter().all(|r| t.contains(r))))
        .unwrap_or_else(|| panic!("no choice {targets:?} in {:?}", d.legal_actions()));
    d.apply(a).unwrap()
}

/// Play on (passing every window, ending every turn) until `stop` holds;
/// the events on the way.
fn play_until(d: &mut Duel, stop: impl Fn(&Duel) -> bool) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..800 {
        if stop(d) {
            return ev;
        }
        let legal = d.legal_actions();
        let a = [Action::Pass, Action::EndTurn, Action::NextPhase]
            .into_iter()
            .find(|a| legal.contains(a))
            .or_else(|| legal.first().cloned())
            .expect("something to do");
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never got there: {:?}", d.prompt());
}

fn main1_of(turn: u32) -> impl Fn(&Duel) -> bool {
    move |d: &Duel| d.turn == turn && d.phase == Phase::Main1 && idle(d)
}

/// Player 0's Battle Phase on turn 3 (monsters placed before can attack).
fn to_battle(d: &mut Duel) {
    d.turn = 3;
    while d.phase != Phase::Battle {
        d.apply(Action::NextPhase).unwrap();
    }
}

fn attack(d: &mut Duel, attacker: usize, target: AttackTarget) -> Vec<Event> {
    d.apply(Action::Attack { attacker, target }).unwrap()
}

/// Attack and pass every window through the end of the battle.
fn battle(d: &mut Duel, attacker: usize, target: AttackTarget) -> Vec<Event> {
    let mut ev = attack(d, attacker, target);
    ev.extend(pass(d));
    ev
}

/// Pass windows until the card at `r` may be activated.
fn until_can_activate(d: &mut Duel, r: CardRef) {
    for _ in 0..50 {
        if has_activation(d, r) {
            return;
        }
        assert!(matches!(d.prompt().kind, PromptKind::Window { .. }), "no window for {r:?}: {:?}", d.prompt().kind);
        d.apply(Action::Pass).unwrap();
    }
    panic!("never offered {r:?}");
}

fn rolls(ev: &[Event]) -> Vec<u8> {
    ev.iter()
        .filter_map(|e| match e {
            Event::DiceRolled { result, .. } => Some(*result),
            _ => None,
        })
        .collect()
}

fn mark(card: CardId, turn: u32) -> GraveMark {
    GraveMark { card, turn, battle: false, destroyed: true, by_opponent: false, from_monster_zone: true, fusion_material: false, by_continuous_spell: false }
}

fn monsters(d: &Duel, p: PlayerId) -> Vec<CardId> {
    d.players[p].monsters.iter().flatten().map(|m| m.card).collect()
}

// ------------------------------------------------------------------ data

#[test]
fn every_dark_crisis_effect_card_has_effects() {
    let db = db();
    let dcr = db.set("DCR").expect("DCR is in the database");
    assert_eq!(dcr.cards.len(), 106);
    for (id, _) in &dcr.cards {
        let c = db.get(*id).unwrap();
        let normal = c.kind == CardKind::Monster && c.subtypes.contains(&Subtype::Normal);
        assert!(normal || !c.effects.is_empty(), "{} has no effects", c.name);
    }
    let token = db.get(OJAMA_TOKEN).expect("Ojama Token");
    assert!(token.is_token());
    assert!(!db.ids().contains(&OJAMA_TOKEN));
}

// ------------------------------------------------------------- Guardians

#[test]
fn guardians_need_their_equip_spell_on_the_field() {
    let mut d = duel(&[ELMA, CELTIC]);
    let summons = |d: &Duel| d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { hand_idx: 0, .. }));
    assert!(!summons(&d), "no Butterfly Dagger - Elma");
    // Setting is no Summon condition... but it is a Normal Summon (Set): both blocked
    up(&mut d, 0, 0, CELTIC);
    equip(&mut d, 0, 0, DAGGER_ELMA, CardRef::monster(0, 0));
    assert!(summons(&d), "with it face-up");
}

#[test]
fn guardian_elma_equips_an_equip_spell_from_the_gy() {
    let mut d = duel(&[ELMA]);
    up(&mut d, 0, 1, CELTIC);
    equip(&mut d, 0, 0, DAGGER_ELMA, CardRef::monster(0, 1));
    d.players[0].graveyard.push(LEGENDARY_SWORD);
    d.players[0].graveyard.push(AXE);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    assert!(choosing(&d), "{:?}", d.prompt());
    let t = &[grave_ref(&d, 0, AXE)];
    choose(&mut d, t);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 2)), 1300 + 1000, "Axe of Despair equipped to Elma");
    assert!(!d.players[0].graveyard.contains(&AXE));
}

#[test]
fn butterfly_dagger_elma_boosts_and_returns_to_the_hand_when_destroyed() {
    let mut d = duel(&[DAGGER_ELMA, MST]);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, DAGGER_ELMA, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1700);
    let zone = d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == DAGGER_ELMA)).unwrap();
    activate(&mut d, MST, vec![CardRef::spell_trap(0, zone)]);
    pass(&mut d);
    if choosing(&d) || matches!(d.prompt().kind, PromptKind::Window { .. }) && has_activation(&d, grave_ref(&d, 0, DAGGER_ELMA)) {
        first(&mut d);
        pass(&mut d);
    }
    assert!(d.players[0].hand.contains(&DAGGER_ELMA), "back to the hand: {:?}", d.players[0].graveyard);
}

#[test]
fn guardian_ceal_sends_its_equip_to_destroy_a_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CEAL);
    equip(&mut d, 0, 0, BOW_CEAL, CardRef::monster(0, 0));
    up(&mut d, 1, 0, BEWD);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 700, "Shooting Star Bow: -1000");
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::spell_trap(0, 0), CardRef::monster(1, 0)]);
    pass(&mut d);
    assert!(d.players[1].monsters[0].is_none());
    assert!(d.players[0].graveyard.contains(&BOW_CEAL));
}

#[test]
fn shooting_star_bow_ceal_attacks_directly() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    equip(&mut d, 0, 0, BOW_CEAL, CardRef::monster(0, 0));
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    assert!(can_attack_target(&d, 0, AttackTarget::Direct));
    battle(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 8000 - 400);
}

#[test]
fn guardian_grarl_summons_itself_when_its_the_only_card_in_hand() {
    let mut d = duel(&[GRARL]);
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "not without Gravity Axe - Grarl");
    up(&mut d, 0, 1, CELTIC);
    equip(&mut d, 0, 0, AXE_GRARL, CardRef::monster(0, 1));
    d.players[0].hand = vec![GRARL, POT];
    assert!(!has_activation(&d, CardRef::hand(0, 0)), "not the only card in hand");
    d.players[0].hand = vec![GRARL];
    act(&mut d, CardRef::hand(0, 0), vec![]);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC, GRARL]);
}

#[test]
fn gravity_axe_grarl_boosts_and_locks_the_opponents_positions() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    equip(&mut d, 0, 0, AXE_GRARL, CardRef::monster(0, 0));
    up(&mut d, 1, 0, SILVER_FANG);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
    play_until(&mut d, main1_of(2));
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { .. })), "can't change position");
}

#[test]
fn guardian_baou_grows_and_negates_what_it_destroys() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BAOU);
    equip(&mut d, 0, 0, AXE, CardRef::monster(0, 0));
    up(&mut d, 1, 0, MARRON);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.atk(CardRef::monster(0, 0)), 800 + 1000 + 1000);
    // Marron's effect (return to the Deck) was negated.
    assert!(d.players[1].graveyard.contains(&MARRON));
}

#[test]
fn wicked_breaking_flamberge_baou_negates_destroyed_monsters() {
    let mut d = duel(&[FLAMBERGE, POT]);
    up(&mut d, 0, 0, CELTIC);
    let t = vec![hand_ref(&d, 0, POT), CardRef::monster(0, 0)];
    activate(&mut d, FLAMBERGE, t);
    pass(&mut d);
    assert!(d.players[0].graveyard.contains(&POT), "a card sent as cost");
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
    up(&mut d, 1, 0, MARRON);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(d.players[1].graveyard.contains(&MARRON), "Marron stays in the GY");

    // Without it, Marron goes back to the Deck.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, MARRON);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(!d.players[1].graveyard.contains(&MARRON));
}

#[test]
fn guardian_kayest_cant_be_attacked_or_hit_by_spells() {
    let mut d = duel(&[HINOTAMA]);
    up(&mut d, 1, 0, KAYEST);
    up(&mut d, 0, 0, BEWD);
    to_battle(&mut d);
    assert!(!can_attack_target(&d, 0, AttackTarget::Monster(0)));
    assert!(can_attack_target(&d, 0, AttackTarget::Direct));
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 1, 0, KAYEST);
    up(&mut d, 1, 1, CELTIC);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![KAYEST], "Dark Hole doesn't affect it");
}

#[test]
fn rod_of_silence_kayest_negates_spells_that_target_its_monster() {
    let mut d = duel(&[FISSURE]);
    let _ = d;
    // Fissure doesn't target; use Change of Heart instead.
    let mut d2 = duel(&[CHANGE_OF_HEART]);
    up(&mut d2, 1, 0, CELTIC);
    equip(&mut d2, 1, 0, ROD_KAYEST, CardRef::monster(1, 0));
    assert_eq!(d2.def(CardRef::monster(1, 0)), 1200 + 500);
    activate(&mut d2, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    pass(&mut d2);
    assert_eq!(monsters(&d2, 1), vec![CELTIC], "Change of Heart negated");
    d.players[0].hand.clear();
}

#[test]
fn guardian_tryce_returns_the_monster_tributed_for_it() {
    let mut d = duel(&[TRYCE]);
    up(&mut d, 0, 0, CELTIC);
    equip(&mut d, 0, 0, TWIN_SWORDS, CardRef::monster(0, 0));
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![TRYCE]);
    d.players[0].hand = vec![DARK_HOLE];
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC], "Celtic Guardian came back");
}

#[test]
fn twin_swords_of_flashing_light_tryce_attacks_twice() {
    let mut d = duel(&[TWIN_SWORDS, POT]);
    up(&mut d, 0, 0, BEWD);
    let t = vec![hand_ref(&d, 0, POT), CardRef::monster(0, 0)];
    activate(&mut d, TWIN_SWORDS, t);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2500);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    assert!(can_attack(&d, 0), "a second attack");
    battle(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 8000 - 5000);
}

// ------------------------------------------------------------- monsters

#[test]
fn vampire_lord_mills_the_declared_type_and_comes_back() {
    let mut d = duel(&[]);
    d.players[1].deck = vec![SILVER_FANG, POT, TRAP_HOLE];
    up(&mut d, 0, 0, VAMPIRE_LORD);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    pass(&mut d);
    declare(&mut d, "Spell");
    pass(&mut d);
    if picking(&d) {
        pick_card(&mut d, POT);
    }
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&POT));

    // Destroyed by the opponent's card effect: back in the next Standby Phase.
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 1, 0, VAMPIRE_LORD);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    play_until(&mut d, |d| d.turn == 2 && d.phase == Phase::Main1);
    assert_eq!(monsters(&d, 1), vec![VAMPIRE_LORD]);
}

#[test]
fn arsenal_summoner_searches_a_guardian() {
    let mut d = duel(&[]);
    d.players[0].deck.push(KAYEST);
    place(&mut d, 0, 0, ARSENAL_SUMMONER, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    let k = CardRef::new(0, Location::Deck, d.players[0].deck.len() - 1);
    choose(&mut d, &[k]);
    pass(&mut d);
    assert!(d.players[0].hand.contains(&KAYEST));
}

#[test]
fn cyber_raider_destroys_or_takes_an_equip() {
    let mut d = duel(&[CYBER_RAIDER]);
    up(&mut d, 1, 0, CELTIC);
    equip(&mut d, 1, 0, AXE, CardRef::monster(1, 0));
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    pass(&mut d);
    declare(&mut d, "Equip an Equip Card on the field to Cyber Raider");
    pass(&mut d);
    if picking(&d) {
        pick_card(&mut d, AXE);
    }
    pass(&mut d);
    let raider = CardRef::monster(0, 2);
    assert_eq!(d.atk(raider), 1400 + 1000, "Axe of Despair now on Cyber Raider");
    assert_eq!(d.atk(CardRef::monster(1, 0)), 1400);

    let mut d = duel(&[CYBER_RAIDER]);
    up(&mut d, 1, 0, CELTIC);
    equip(&mut d, 1, 0, AXE, CardRef::monster(1, 0));
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    pass(&mut d);
    declare(&mut d, "Destroy an Equip Card on the field");
    pass(&mut d);
    if picking(&d) {
        pick_card(&mut d, AXE);
    }
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&AXE));
}

#[test]
fn reflect_bounder_reflects_the_attackers_atk_then_is_destroyed() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, REFLECT_BOUNDER);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.players[0].lp, 8000 - 3000, "3000 reflected");
    assert!(d.players[1].monsters[0].is_none(), "destroyed by battle anyway");
    assert_eq!(d.players[1].lp, 8000 - 1300);

    // An attacker it would beat isn't destroyed... and it is destroyed after the battle.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SILVER_FANG);
    up(&mut d, 1, 0, REFLECT_BOUNDER);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.players[0].lp, 8000 - 1200 - 500);
    assert!(d.players[1].graveyard.contains(&REFLECT_BOUNDER));
}

#[test]
fn little_winguard_changes_position_in_your_end_phase() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, WINGUARD);
    play_until(&mut d, |d| d.turn == 2 || d.phase == Phase::End && (choosing(d) || !idle(d)));
    if d.turn == 1 {
        while !d.legal_actions().iter().any(|a| matches!(a, Action::Activate { .. })) {
            d.apply(Action::Pass).unwrap();
        }
        first(&mut d);
        pass(&mut d);
    }
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpDefense);
}

#[test]
fn des_feral_imp_shuffles_a_gy_card_into_the_deck() {
    let mut d = duel(&[]);
    d.players[0].graveyard.push(BEWD);
    place(&mut d, 0, 0, DES_FERAL_IMP, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    choose(&mut d, &[CardRef::grave(0, 0)]);
    pass(&mut d);
    assert!(d.players[0].deck.contains(&BEWD));
    assert!(d.players[0].graveyard.is_empty());
}

#[test]
fn different_dimension_dragon_survives_weak_attackers_and_untargeted_effects() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 1, 0, DD_DRAGON);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![DD_DRAGON]);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, NIN_KEN_DOG);
    up(&mut d, 1, 0, DD_DRAGON);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monsters(&d, 1), vec![DD_DRAGON], "1800 ATK can't destroy it");
    assert_eq!(monsters(&d, 0), vec![NIN_KEN_DOG]);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, DD_DRAGON);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(d.players[1].monsters[0].is_none(), "Blue-Eyes can");
}

#[test]
fn shinato_ritual_and_burn_for_a_defense_position_kill() {
    let mut d = duel(&[SHINATOS_ARK, SHINATO, BEWD]);
    let t = vec![hand_ref(&d, 0, SHINATO), hand_ref(&d, 0, BEWD)];
    activate(&mut d, SHINATOS_ARK, t);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![SHINATO]);
    place(&mut d, 1, 0, CELTIC, Position::FaceUpDefense);
    to_battle(&mut d);
    battle(&mut d, 2, AttackTarget::Monster(0));
    assert_eq!(d.players[1].lp, 8000 - 1400, "Celtic Guardian's original ATK");
}

#[test]
fn dark_flare_knight_takes_no_battle_damage_and_calls_mirage_knight() {
    let mut d = duel(&[POLY, DARK_MAGICIAN, FLAME_SWORDSMAN, MIRAGE_KNIGHT]);
    d.players[0].extra = vec![DARK_FLARE_KNIGHT];
    let t = vec![CardRef::extra(0, 0), hand_ref(&d, 0, DARK_MAGICIAN), hand_ref(&d, 0, FLAME_SWORDSMAN)];
    activate(&mut d, POLY, t);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![DARK_FLARE_KNIGHT]);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    battle(&mut d, z, AttackTarget::Monster(0));
    assert_eq!(d.players[0].lp, 8000, "no battle damage");
    if picking(&d) {
        pick_card(&mut d, MIRAGE_KNIGHT);
        pass(&mut d);
    }
    assert_eq!(monsters(&d, 0), vec![MIRAGE_KNIGHT]);
}

#[test]
fn mirage_knight_gains_the_opponents_atk_and_leaves_after_battling() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MIRAGE_KNIGHT);
    up(&mut d, 1, 0, BEWD);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(d.players[1].monsters[0].is_none(), "2800 + 3000 beats 3000");
    assert_eq!(d.players[1].lp, 8000 - 2800);
    play_until(&mut d, |d| d.turn == 4);
    assert!(d.players[0].banished.contains(&MIRAGE_KNIGHT));
    // It can't be Normal Summoned.
    let d = duel(&[MIRAGE_KNIGHT]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn berserk_dragon_attacks_every_monster_and_weakens() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BERSERK_DRAGON);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, SILVER_FANG);
    to_battle(&mut d);
    assert!(!can_attack_target(&d, 0, AttackTarget::Direct));
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(can_attack(&d, 0), "attacks again");
    battle(&mut d, 0, AttackTarget::Monster(1));
    assert!(monsters(&d, 1).is_empty());
    assert!(!can_attack(&d, 0), "no more monsters, no direct attack");
    play_until(&mut d, |d| d.turn == 4);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 3000);
}

#[test]
fn a_deal_with_dark_ruler_calls_berserk_dragon() {
    let mut d = duel(&[DEAL_DARK_RULER, BERSERK_DRAGON]);
    assert!(!has_activation(&d, hand_ref(&d, 0, DEAL_DARK_RULER)));
    d.players[0].graveyard.push(BEWD);
    d.players[0].grave_marks.push(mark(BEWD, d.turn));
    activate(&mut d, DEAL_DARK_RULER, vec![]);
    pass(&mut d);
    if picking(&d) {
        pick_card(&mut d, BERSERK_DRAGON);
        pass(&mut d);
    }
    assert_eq!(monsters(&d, 0), vec![BERSERK_DRAGON]);
}

#[test]
fn exodia_necross_is_summoned_by_contract_and_lives_off_the_gy() {
    let mut d = duel(&[CONTRACT_EXODIA, NECROSS]);
    d.players[0].graveyard = vec![EXODIA];
    d.players[0].graveyard.extend(EXODIA_PARTS);
    let t = vec![hand_ref(&d, 0, NECROSS)];
    activate(&mut d, CONTRACT_EXODIA, t);
    pass(&mut d);
    let n = CardRef::monster(0, d.players[0].monsters.iter().position(Option::is_some).unwrap());
    assert_eq!(card_at(&d, n), Some(NECROSS));
    // Not destroyed by battle or Spell effects.
    up(&mut d, 1, 0, BEWD);
    d.players[0].hand = vec![DARK_HOLE];
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert_eq!(card_at(&d, n), Some(NECROSS));
    // +500 each Standby Phase.
    play_until(&mut d, main1_of(3));
    assert_eq!(d.atk(n), 1800 + 500, "only in its controller's Standby Phase");
    // Without a piece in the GY it's destroyed.
    d.players[0].graveyard.retain(|&c| c != EXODIA);
    d.players[0].hand = vec![POT];
    activate(&mut d, POT, vec![]);
    pass(&mut d);
    assert!(card_at(&d, n).is_none());
}

#[test]
fn gyaku_gire_panda_grows_per_opponent_monster_and_pierces() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, PANDA);
    place(&mut d, 1, 0, DD_TRAINER, Position::FaceUpDefense);
    up(&mut d, 1, 1, OJAMA_GREEN);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1800);
    d.players[1].monsters[1] = None;
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1300);
    place(&mut d, 1, 0, OJAMA_GREEN, Position::FaceUpDefense);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.players[1].lp, 8000 - 300, "piercing");
}

#[test]
fn blindly_loyal_goblin_cant_change_control() {
    let mut d = duel(&[CHANGE_OF_HEART]);
    up(&mut d, 1, 0, LOYAL_GOBLIN);
    activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![LOYAL_GOBLIN]);
    assert!(monsters(&d, 0).is_empty());
    // Nor by an equip (Snatch Steal).
    let mut d = duel(&[SNATCH_STEAL]);
    up(&mut d, 1, 0, LOYAL_GOBLIN);
    if has_activation(&d, hand_ref(&d, 0, SNATCH_STEAL)) {
        activate(&mut d, SNATCH_STEAL, vec![CardRef::monster(1, 0)]);
        pass(&mut d);
    }
    assert_eq!(monsters(&d, 1), vec![LOYAL_GOBLIN]);
    assert!(monsters(&d, 0).is_empty());
}

#[test]
fn despair_and_fear_from_the_dark_rise_when_the_opponent_discards_them() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MEFIST);
    d.players[1].hand = vec![DESPAIR];
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![DESPAIR]);

    let mut d = duel(&[]);
    up(&mut d, 0, 0, MEFIST);
    d.players[1].hand = vec![FEAR];
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![FEAR]);
}

#[test]
fn maju_garzett_takes_the_atk_of_its_tributes() {
    let mut d = duel(&[MAJU]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    pass(&mut d);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    assert_eq!(d.atk(CardRef::monster(0, z)), 1400 + 1200);
}

#[test]
fn great_maju_garzett_doubles_its_tributes_atk() {
    let mut d = duel(&[GREAT_MAJU]);
    up(&mut d, 0, 0, CELTIC);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 2)), 2800);
}

#[test]
fn chick_the_yellow_returns_a_card_after_battle_damage() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CHICK);
    face_up_st(&mut d, 1, 0, MORALE_BOOST);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    declare(&mut d, "Return a card on the field to the hand");
    pass(&mut d);
    pick_card(&mut d, MORALE_BOOST);
    pass(&mut d);
    assert_eq!(d.players[1].hand.iter().filter(|&&c| c == MORALE_BOOST).count(), 1);
}

#[test]
fn gorg_the_strong_mills_or_spins_a_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GORG);
    d.players[1].deck = vec![CELTIC, POT];
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    declare(&mut d, "Send the top card of your opponent's Deck to the GY");
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&POT));

    let mut d = duel(&[]);
    up(&mut d, 0, 0, GORG);
    up(&mut d, 1, 0, SILVER_FANG);
    place(&mut d, 1, 1, CELTIC, Position::FaceUpDefense);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    declare(&mut d, "Return a monster your opponent controls to the top of their Deck");
    pass(&mut d);
    pick_card(&mut d, CELTIC);
    pass(&mut d);
    assert_eq!(d.players[1].deck.last(), Some(&CELTIC));
}

#[test]
fn meanae_the_thorn_adds_a_dark_scorpion() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MEANAE);
    d.players[0].deck.push(GORG);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    declare(&mut d, "Add a Dark Scorpion card from your Deck to your hand");
    pass(&mut d);
    pick_card(&mut d, GORG);
    pass(&mut d);
    assert!(d.players[0].hand.contains(&GORG));
}

#[test]
fn dd_warrior_lady_banishes_the_monster_it_battled() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, DD_WARRIOR_LADY);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    for _ in 0..20 {
        if has_activation(&d, CardRef::monster(1, 0)) || d.legal_actions().iter().any(|a| matches!(a, Action::Activate { source, .. } if d.card_at(*source) == Some(DD_WARRIOR_LADY) || source.player == 1 && source.loc == Location::Grave)) {
            break;
        }
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
    if d.prompt().player == 1 && d.legal_actions().iter().any(|a| matches!(a, Action::Activate { .. })) {
        let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).unwrap();
        d.apply(a).unwrap();
    }
    pass(&mut d);
    assert!(d.players[0].banished.contains(&BEWD), "Blue-Eyes banished");
    // Destroyed by the battle, D.D. Warrior Lady stays in the GY (simplified).
    assert!(d.players[1].graveyard.contains(&DD_WARRIOR_LADY));
}

#[test]
fn thousand_needles_destroys_a_weaker_attacker() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SILVER_FANG);
    place(&mut d, 1, 0, THOUSAND_NEEDLES, Position::FaceUpDefense);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(d.players[0].monsters[0].is_none(), "1200 < 1800: destroyed");
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    place(&mut d, 1, 0, THOUSAND_NEEDLES, Position::FaceUpDefense);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monsters(&d, 0), vec![BEWD]);
}

#[test]
fn kaiser_glider_survives_equal_atk_and_bounces_when_destroyed() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, KAISER_GLIDER);
    up(&mut d, 1, 0, KAISER_GLIDER);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(monsters(&d, 0), vec![KAISER_GLIDER]);
    assert_eq!(monsters(&d, 1), vec![KAISER_GLIDER]);

    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, KAISER_GLIDER);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    up(&mut d, 1, 0, BEWD);
    let mut d = duel(&[HINOTAMA]);
    up(&mut d, 1, 0, KAISER_GLIDER);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 0, 1, CELTIC);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(choosing(&d), "{:?}", d.prompt());
    choose(&mut d, &[CardRef::monster(0, 0)]);
    pass(&mut d);
    assert!(d.players[0].hand.contains(&BEWD));
}

#[test]
fn outstanding_dog_marron_goes_back_to_the_deck() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, MARRON);
    let before = d.players[0].deck.len();
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert!(!d.players[0].graveyard.contains(&MARRON));
    assert!(d.players[0].deck.contains(&MARRON));
    assert_eq!(d.players[0].deck.len(), before + 1);
}

#[test]
fn iron_blacksmith_kotetsu_searches_an_equip_spell() {
    let mut d = duel(&[]);
    d.players[0].deck.push(AXE);
    place(&mut d, 0, 0, KOTETSU, Position::FaceDownDefense);
    d.apply(Action::FlipSummon { zone: 0 }).unwrap();
    let r = CardRef::new(0, Location::Deck, d.players[0].deck.len() - 1);
    choose(&mut d, &[r]);
    pass(&mut d);
    assert!(d.players[0].hand.contains(&AXE));
}

#[test]
fn goblin_of_greed_stops_discard_costs() {
    let mut d = duel(&[COST_DOWN, POT]);
    assert!(has_activation(&d, hand_ref(&d, 0, COST_DOWN)));
    up(&mut d, 1, 0, GOBLIN_OF_GREED);
    assert!(!has_activation(&d, hand_ref(&d, 0, COST_DOWN)), "Cost Down discards as a cost");
}

#[test]
fn mefist_pierces_and_discards_at_random() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MEFIST);
    place(&mut d, 1, 0, SILVER_FANG, Position::FaceUpDefense);
    d.players[1].hand = vec![POT];
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert_eq!(d.players[1].lp, 8000 - 1000, "1800 - 800 piercing");
    assert!(d.players[1].hand.is_empty());
    assert!(d.players[1].graveyard.contains(&POT));
}

#[test]
fn pandemonium_watchbear_protects_pandemonium_from_the_opponent() {
    let mut d = duel(&[MST]);
    field_spell(&mut d, 1, PANDEMONIUM);
    up(&mut d, 1, 0, WATCHBEAR);
    activate(&mut d, MST, vec![CardRef::field_zone(1)]);
    pass(&mut d);
    assert!(d.players[1].field_zone.is_some(), "Pandemonium survives");
    let mut d = duel(&[MST]);
    field_spell(&mut d, 1, PANDEMONIUM);
    activate(&mut d, MST, vec![CardRef::field_zone(1)]);
    pass(&mut d);
    assert!(d.players[1].field_zone.is_none());
}

#[test]
fn sasuke_samurai_2_stops_spells_and_traps_this_turn() {
    let mut d = duel(&[POT]);
    up(&mut d, 0, 0, SASUKE_2);
    set_card(&mut d, 1, 0, TRAP_HOLE);
    act(&mut d, CardRef::monster(0, 0), vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 7200);
    assert!(!has_activation(&d, hand_ref(&d, 0, POT)));
    assert!(!has_activation(&d, CardRef::monster(0, 0)), "once per turn");
    play_until(&mut d, main1_of(2));
    d.players[1].hand = vec![POT];
    assert!(has_activation(&d, CardRef::hand(1, 0)), "only that turn");
}

// ------------------------------------------------------------- Archfiends

#[test]
fn archfiends_pay_each_standby_phase_unless_pandemonium() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SHADOWKNIGHT);
    up(&mut d, 0, 1, VILEPAWN);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].lp, 8000 - 900 - 500);
    d.players[0].lp = 600;
    play_until(&mut d, main1_of(5));
    assert_eq!(monsters(&d, 0), vec![VILEPAWN], "Shadowknight couldn't pay 900");
    assert_eq!(d.players[0].lp, 100);

    let mut d = duel(&[]);
    up(&mut d, 0, 0, SHADOWKNIGHT);
    field_spell(&mut d, 0, PANDEMONIUM);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].lp, 8000, "free under Pandemonium");
}

/// Player 0 targets player 1's monster at zone 0 with Change of Heart, for
/// seeds until both outcomes are seen: whether the die negated it per roll.
fn targeted_rolls(holder: CardId, other: Option<CardId>, target: CardId, negating: &[u8]) {
    let (mut hit, mut missed) = (false, false);
    for seed in 0..60 {
        let mut d = duel_seeded(&[CHANGE_OF_HEART], seed);
        up(&mut d, 1, 0, target);
        if target != holder {
            up(&mut d, 1, 1, holder);
        }
        if let Some(o) = other {
            up(&mut d, 1, 2, o);
        }
        let mut ev = activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
        ev.extend(pass(&mut d));
        let r = rolls(&ev);
        assert_eq!(r.len(), 1, "seed {seed}: one roll");
        let negated = negating.contains(&r[0]);
        assert_eq!(monsters(&d, 1).contains(&target), negated, "seed {seed}: roll {}", r[0]);
        if negated { hit = true } else { missed = true }
        if hit && missed {
            return;
        }
    }
    panic!("never saw both outcomes");
}

#[test]
fn vilepawn_archfiend_rolls_against_targeting_and_shields_archfiends() {
    targeted_rolls(VILEPAWN, None, VILEPAWN, &[3]);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, VILEPAWN);
    up(&mut d, 1, 1, ARCHFIEND_SOLDIER);
    to_battle(&mut d);
    assert!(!can_attack_target(&d, 0, AttackTarget::Monster(1)), "other Archfiends can't be attacked");
    assert!(can_attack_target(&d, 0, AttackTarget::Monster(0)));
}

#[test]
fn shadowknight_archfiend_halves_its_battle_damage() {
    targeted_rolls(SHADOWKNIGHT, None, SHADOWKNIGHT, &[3]);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SHADOWKNIGHT);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 8000 - 1000);
}

#[test]
fn darkbishop_archfiend_rolls_for_every_archfiend() {
    targeted_rolls(DARKBISHOP, None, ARCHFIEND_SOLDIER, &[1, 3, 6]);
}

#[test]
fn desrook_archfiend_revives_terrorking_destroyed_this_turn() {
    targeted_rolls(DESROOK, None, DESROOK, &[3]);
    let mut d = duel(&[DESROOK]);
    d.players[0].graveyard.push(TERRORKING);
    d.players[0].grave_marks.push(mark(TERRORKING, d.turn));
    act(&mut d, CardRef::hand(0, 0), vec![CardRef::grave(0, 0)]);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![TERRORKING]);
    assert!(d.players[0].graveyard.contains(&DESROOK));
}

#[test]
fn infernalqueen_archfiend_powers_up_an_archfiend_each_standby() {
    targeted_rolls(INFERNALQUEEN, None, INFERNALQUEEN, &[2, 5]);
    let mut d = duel(&[]);
    up(&mut d, 0, 0, INFERNALQUEEN);
    up(&mut d, 0, 1, ARCHFIEND_SOLDIER);
    field_spell(&mut d, 0, PANDEMONIUM);
    play_until(&mut d, |d| d.turn == 2 && choosing(d));
    assert_eq!(d.prompt().player, 0, "in either player's Standby Phase");
    choose(&mut d, &[CardRef::monster(0, 1)]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 1)), 2900);
}

#[test]
fn terrorking_archfiend_needs_an_archfiend_to_be_normal_summoned() {
    targeted_rolls(TERRORKING, None, TERRORKING, &[2, 5]);
    let mut d = duel(&[TERRORKING]);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::SetMonster { .. })), "it can be Set");
    up(&mut d, 0, 0, ARCHFIEND_SOLDIER);
    assert!(d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. })));
    // It negates the effects of monsters it destroys.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, TERRORKING);
    up(&mut d, 1, 0, MARRON);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(d.players[1].graveyard.contains(&MARRON));
}

#[test]
fn skull_archfiend_of_lightning_rolls_one_three_or_six() {
    targeted_rolls(SKULL_ARCHFIEND, None, SKULL_ARCHFIEND, &[1, 3, 6]);
}

#[test]
fn battle_scarred_makes_the_opponent_pay_too() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SHADOWKNIGHT);
    set_card(&mut d, 0, 0, BATTLE_SCARRED);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.equips_of(CardRef::monster(0, 0)).len(), 1);
    play_until(&mut d, main1_of(3));
    assert_eq!(d.players[0].lp, 7100);
    assert_eq!(d.players[1].lp, 7100);
    // It leaves with the monster.
    d.players[0].hand = vec![DARK_HOLE];
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert!(d.players[0].spell_traps[0].is_none());
}

#[test]
fn falling_down_takes_a_monster_while_you_have_an_archfiend() {
    let mut d = duel(&[FALLING_DOWN]);
    up(&mut d, 0, 0, ARCHFIEND_SOLDIER);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, FALLING_DOWN, vec![CardRef::monster(1, 0)]);
    pass(&mut d);
    assert!(monsters(&d, 0).contains(&BEWD));
    play_until(&mut d, main1_of(2));
    assert_eq!(d.players[0].lp, 7200, "800 in the opponent's Standby Phase");
    // Without an Archfiend it's destroyed and Blue-Eyes goes home.
    let z = d.players[0].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == ARCHFIEND_SOLDIER)).unwrap();
    d.players[0].monsters[z] = None;
    d.players[1].hand = vec![POT];
    act(&mut d, CardRef::hand(1, 0), vec![]);
    pass(&mut d);
    assert!(monsters(&d, 1).contains(&BEWD));
}

#[test]
fn checkmate_lets_terrorking_attack_directly() {
    let mut d = duel(&[CHECKMATE]);
    up(&mut d, 0, 0, TERRORKING);
    up(&mut d, 0, 1, ARCHFIEND_SOLDIER);
    up(&mut d, 1, 0, BEWD);
    field_spell(&mut d, 0, PANDEMONIUM);
    activate(&mut d, CHECKMATE, vec![CardRef::monster(0, 1), CardRef::monster(0, 0)]);
    pass(&mut d);
    assert!(d.players[0].graveyard.contains(&ARCHFIEND_SOLDIER));
    to_battle(&mut d);
    d.turn = 1;
    assert!(can_attack_target(&d, 0, AttackTarget::Direct));
    battle(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 6000);
}

#[test]
fn archfiends_oath_digs_for_a_declared_card() {
    let mut d = duel(&[]);
    face_up_st(&mut d, 0, 0, ARCHFIENDS_OATH);
    d.players[0].deck.push(BEWD);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    declare(&mut d, "Blue-Eyes White Dragon");
    pass(&mut d);
    assert!(d.players[0].hand.contains(&BEWD));
    assert_eq!(d.players[0].lp, 7500);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "once per turn");
    play_until(&mut d, main1_of(3));
    let top = *d.players[0].deck.last().unwrap();
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    declare(&mut d, "Blue-Eyes White Dragon");
    pass(&mut d);
    assert_eq!(d.players[0].graveyard.last(), Some(&top), "a miss goes to the GY");
}

#[test]
fn pandemonium_searches_a_lower_level_archfiend() {
    let mut d = duel(&[DARK_HOLE]);
    field_spell(&mut d, 1, PANDEMONIUM);
    up(&mut d, 1, 0, SKULL_ARCHFIEND);
    d.players[1].deck.extend([TERRORKING, SUMMONED_SKULL]);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    for _ in 0..10 {
        if picking(&d) {
            break;
        }
        if matches!(d.prompt().kind, PromptKind::Window { .. }) {
            d.apply(Action::Pass).unwrap();
        }
    }
    assert_eq!(d.prompt().player, 1);
    let opts: Vec<CardId> = d.pick_options().into_iter().filter_map(|r| d.card_at(r)).collect();
    assert!(!opts.contains(&SUMMONED_SKULL), "Level 6 isn't lower than 6");
    pick_card(&mut d, TERRORKING);
    pass(&mut d);
    assert!(d.players[1].hand.contains(&TERRORKING));
}

#[test]
fn archfiends_roar_revives_an_archfiend_for_the_turn() {
    let mut d = duel(&[]);
    d.players[0].graveyard.push(TERRORKING);
    set_card(&mut d, 0, 0, ARCHFIENDS_ROAR);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::grave(0, 0)]);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![TERRORKING]);
    assert_eq!(d.players[0].lp, 7500);
    play_until(&mut d, |d| d.turn == 2);
    assert!(monsters(&d, 0).is_empty(), "destroyed in the End Phase");
}

#[test]
fn dice_re_roll_rolls_the_next_die_again() {
    for seed in 0..5 {
        let mut d = duel_seeded(&[CHANGE_OF_HEART], seed);
        up(&mut d, 1, 0, VILEPAWN);
        set_card(&mut d, 0, 0, DICE_REROLL);
        act(&mut d, CardRef::spell_trap(0, 0), vec![]);
        pass(&mut d);
        let mut ev = activate(&mut d, CHANGE_OF_HEART, vec![CardRef::monster(1, 0)]);
        ev.extend(pass(&mut d));
        let r = rolls(&ev);
        assert_eq!(r.len(), 2, "rolled again");
        assert_eq!(monsters(&d, 1).contains(&VILEPAWN), r[1] == 3, "the second roll counts");
    }
}

// ------------------------------------------------------------- more monsters

#[test]
fn metallizing_parasite_lunatite_equips_and_shields_from_spells() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, LUNATITE);
    up(&mut d, 0, 1, CELTIC);
    act(&mut d, CardRef::monster(0, 0), vec![CardRef::monster(0, 1)]);
    pass(&mut d);
    assert!(d.players[0].monsters[0].is_none());
    assert_eq!(d.equips_of(CardRef::monster(0, 1)).len(), 1);
    d.players[1].hand = vec![DARK_HOLE];
    let _ = d;
    // Its monster isn't affected by the opponent's Spells.
    let mut d = duel(&[]);
    up(&mut d, 1, 1, CELTIC);
    equip(&mut d, 1, 0, LUNATITE, CardRef::monster(1, 1));
    // Equipped by its own Union effect.
    d.players[1].spell_traps[0].as_mut().unwrap().union = true;
    d.players[0].hand = vec![RAIGEKI];
    activate(&mut d, RAIGEKI, vec![]);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
    // It comes off again.
    play_until(&mut d, main1_of(2));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    pass(&mut d);
    assert!(monsters(&d, 1).contains(&LUNATITE));
}

#[test]
fn tsukuyomi_sets_a_monster_and_returns_to_the_hand() {
    let mut d = duel(&[TSUKUYOMI]);
    up(&mut d, 1, 0, BEWD);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![] }).unwrap();
    choose(&mut d, &[CardRef::monster(1, 0)]);
    pass(&mut d);
    assert_eq!(d.players[1].monsters[0].as_ref().unwrap().position, Position::FaceDownDefense);
    play_until(&mut d, |d| d.turn == 2);
    assert!(d.players[0].hand.contains(&TSUKUYOMI), "back in the End Phase");
    // It can't be Special Summoned.
    let mut d = duel(&[MONSTER_REBORN]);
    d.players[0].graveyard.push(TSUKUYOMI);
    assert!(!has_activation(&d, CardRef::hand(0, 0)));
}

#[test]
fn mudora_gains_200_per_fairy_in_the_gy() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MUDORA);
    d.players[0].graveyard = vec![KELBEK, ZOLGA, CELTIC];
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1900);
}

#[test]
fn keldo_shuffles_two_cards_from_the_opponents_gy() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, KELDO);
    d.players[0].graveyard = vec![POT, DARK_HOLE];
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(choosing(&d), "{:?}", d.prompt());
    choose(&mut d, &[CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    pass(&mut d);
    assert!(d.players[0].graveyard.is_empty());
    assert!(d.players[0].deck.contains(&POT) && d.players[0].deck.contains(&DARK_HOLE));
}

#[test]
fn kelbek_returns_its_attacker() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, KELBEK);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Monster(0));
    assert!(d.players[0].hand.contains(&BEWD));
}

#[test]
fn zolga_gains_2000_when_tributed() {
    let mut d = duel(&[BEWD]);
    up(&mut d, 0, 0, ZOLGA);
    up(&mut d, 0, 1, CELTIC);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    pass(&mut d);
    assert_eq!(d.players[0].lp, 10000);
}

#[test]
fn agido_revives_a_fairy_of_the_rolled_level() {
    let mut seen = false;
    for seed in 0..40 {
        let mut d = duel_seeded(&[], seed);
        up(&mut d, 0, 0, BEWD);
        up(&mut d, 1, 0, AGIDO);
        d.players[1].graveyard = vec![KELBEK];
        to_battle(&mut d);
        let ev = battle(&mut d, 0, AttackTarget::Monster(0));
        let r = rolls(&ev);
        assert_eq!(r.len(), 1);
        // Agido itself (Level 4) or Kelbek (Level 4) on a 4.
        if r[0] == 4 {
            assert!(picking(&d), "{:?}", d.prompt());
            pick_card(&mut d, KELBEK);
            pass(&mut d);
            assert_eq!(monsters(&d, 1), vec![KELBEK]);
            seen = true;
        } else {
            assert!(!picking(&d));
            assert!(monsters(&d, 1).is_empty());
        }
        if seen {
            return;
        }
    }
    panic!("never rolled a 4");
}

#[test]
fn legendary_flame_lord_counts_spells_and_wipes_the_field() {
    let mut d = duel(&[INCANDESCENT_ORDEAL, FLAME_LORD, BEWD]);
    let t = vec![hand_ref(&d, 0, FLAME_LORD), hand_ref(&d, 0, BEWD)];
    activate(&mut d, INCANDESCENT_ORDEAL, t);
    pass(&mut d);
    let z = d.players[0].monsters.iter().position(Option::is_some).unwrap();
    let lord = CardRef::monster(0, z);
    assert_eq!(card_at(&d, lord), Some(FLAME_LORD));
    up(&mut d, 1, 0, CELTIC);
    assert!(!has_activation(&d, lord));
    for _ in 0..3 {
        d.players[0].hand.push(HINOTAMA);
        activate(&mut d, HINOTAMA, vec![]);
        pass(&mut d);
    }
    assert_eq!(d.field_card(lord).unwrap().counter, 3);
    act(&mut d, lord, vec![]);
    pass(&mut d);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(card_at(&d, lord), Some(FLAME_LORD));
    assert_eq!(d.field_card(lord).unwrap().counter, 0);
}

#[test]
fn dark_master_zorc_rolls_to_destroy() {
    let mut d = duel(&[CONTRACT_DARK_MASTER, ZORC, BEWD]);
    let t = vec![hand_ref(&d, 0, ZORC), hand_ref(&d, 0, BEWD)];
    activate(&mut d, CONTRACT_DARK_MASTER, t);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![ZORC]);
    let mut outcomes = [false; 3];
    for seed in 0..60 {
        let mut d = duel_seeded(&[], seed);
        up(&mut d, 0, 0, ZORC);
        up(&mut d, 1, 0, CELTIC);
        up(&mut d, 1, 1, SILVER_FANG);
        let mut ev = act(&mut d, CardRef::monster(0, 0), vec![]);
        ev.extend(pass(&mut d));
        let r = rolls(&ev)[0];
        if picking(&d) {
            ev.extend(pick_card(&mut d, CELTIC));
            pass(&mut d);
        }
        match r {
            1 | 2 => {
                assert!(monsters(&d, 1).is_empty());
                outcomes[0] = true;
            }
            3..=5 => {
                assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
                outcomes[1] = true;
            }
            _ => {
                assert!(monsters(&d, 0).is_empty());
                assert_eq!(monsters(&d, 1).len(), 2);
                outcomes[2] = true;
            }
        }
        assert!(!has_activation(&d, CardRef::monster(0, 0)), "once per turn");
        if outcomes.iter().all(|&o| o) {
            return;
        }
    }
    panic!("not every outcome: {outcomes:?}");
}

#[test]
fn contract_with_the_abyss_summons_a_dark_ritual_monster() {
    let mut d = duel(&[CONTRACT_ABYSS, ZORC, FLAME_LORD, BEWD]);
    let opts: Vec<CardRef> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { source, targets } if d.card_at(source) == Some(CONTRACT_ABYSS) => targets.first().copied(),
            _ => None,
        })
        .collect();
    assert!(opts.iter().all(|&r| d.card_at(r) == Some(ZORC)), "Legendary Flame Lord is FIRE");
    let t = vec![hand_ref(&d, 0, ZORC), hand_ref(&d, 0, BEWD)];
    activate(&mut d, CONTRACT_ABYSS, t);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![ZORC]);
}

// ------------------------------------------------------------- spells

#[test]
fn precious_cards_from_beyond_draws_two_after_a_two_tribute_summon() {
    let mut d = duel(&[BEWD, SUMMONED_SKULL]);
    face_up_st(&mut d, 0, 0, PRECIOUS_CARDS);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    up(&mut d, 0, 2, NIN_KEN_DOG);
    d.apply(Action::NormalSummon { hand_idx: 1, tributes: vec![2] }).unwrap();
    pass(&mut d);
    assert_eq!(d.players[0].hand, vec![BEWD], "one Tribute: no draw");
    d.players[0].normal_summoned_this_turn = false;
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0, 1] }).unwrap();
    pass(&mut d);
    assert_eq!(d.players[0].hand.len(), 2);
}

#[test]
fn rod_of_the_minds_eye_makes_battle_damage_1000() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    equip(&mut d, 0, 0, MINDS_EYE, CardRef::monster(0, 0));
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn fairy_of_the_spring_returns_an_equip_spell_that_cant_be_used_this_turn() {
    let mut d = duel(&[FAIRY_SPRING]);
    up(&mut d, 0, 0, CELTIC);
    d.players[0].graveyard.push(AXE);
    activate(&mut d, FAIRY_SPRING, vec![CardRef::grave(0, 0)]);
    pass(&mut d);
    assert!(d.players[0].hand.contains(&AXE));
    assert!(!has_activation(&d, hand_ref(&d, 0, AXE)), "not this turn");
}

#[test]
fn token_thanksgiving_gains_800_per_token_and_destroys_them() {
    let mut d = duel(&[TOKEN_THANKSGIVING]);
    up(&mut d, 0, 0, OJAMA_TOKEN);
    up(&mut d, 1, 0, OJAMA_TOKEN);
    up(&mut d, 1, 1, CELTIC);
    activate(&mut d, TOKEN_THANKSGIVING, vec![]);
    pass(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
    // +1600, then each Ojama Token costs its controller 300.
    assert_eq!(d.players[0].lp, 8000 + 1600 - 300);
    assert_eq!(d.players[1].lp, 8000 - 300);
}

#[test]
fn morale_boost_heals_for_equips_and_hurts_when_they_leave() {
    let mut d = duel(&[LEGENDARY_SWORD, MST]);
    face_up_st(&mut d, 0, 0, MORALE_BOOST);
    up(&mut d, 0, 0, CELTIC);
    activate(&mut d, LEGENDARY_SWORD, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 9000);
    let z = d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == LEGENDARY_SWORD)).unwrap();
    activate(&mut d, MST, vec![CardRef::spell_trap(0, z)]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 8000);
}

#[test]
fn non_spellcasting_area_shields_non_effect_monsters_from_spells() {
    let mut d = duel(&[DARK_HOLE]);
    face_up_st(&mut d, 1, 0, NON_SPELLCASTING);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, KELBEK);
    activate(&mut d, DARK_HOLE, vec![]);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![CELTIC]);
}

#[test]
fn different_dimension_gate_returns_both_monsters_when_destroyed() {
    let mut d = duel(&[DD_GATE, MST]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, DD_GATE, vec![CardRef::monster(0, 0), CardRef::monster(1, 0)]);
    pass(&mut d);
    assert!(d.players[0].banished.contains(&CELTIC) && d.players[1].banished.contains(&BEWD));
    let z = d.players[0].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == DD_GATE)).unwrap();
    activate(&mut d, MST, vec![CardRef::spell_trap(0, z)]);
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert_eq!(monsters(&d, 1), vec![BEWD]);
}

#[test]
fn cost_down_lowers_levels_by_two_this_turn() {
    let mut d = duel(&[COST_DOWN, POT, SUMMONED_SKULL]);
    let t = vec![hand_ref(&d, 0, POT)];
    activate(&mut d, COST_DOWN, t);
    pass(&mut d);
    let skull = d.players[0].hand.iter().position(|&c| c == SUMMONED_SKULL).unwrap();
    d.apply(Action::NormalSummon { hand_idx: skull, tributes: vec![] }).unwrap();
    pass(&mut d);
    assert_eq!(monsters(&d, 0), vec![SUMMONED_SKULL], "Level 6 summoned without a Tribute");
}

#[test]
fn spell_reproduction_trades_two_spells_for_one_in_the_gy() {
    let mut d = duel(&[SPELL_REPRODUCTION, HINOTAMA, MST]);
    d.players[0].graveyard.push(RAIGEKI);
    let t = vec![hand_ref(&d, 0, HINOTAMA), hand_ref(&d, 0, MST), CardRef::grave(0, 0)];
    activate(&mut d, SPELL_REPRODUCTION, t);
    pass(&mut d);
    assert_eq!(d.players[0].hand, vec![RAIGEKI]);
}

#[test]
fn dragged_down_into_the_grave_swaps_a_discard_each() {
    let mut d = duel(&[DRAGGED_DOWN, BEWD, CELTIC]);
    d.players[1].hand = vec![POT, RAIGEKI];
    activate(&mut d, DRAGGED_DOWN, vec![]);
    pass(&mut d);
    pick_card(&mut d, RAIGEKI);
    assert_eq!(d.prompt().player, 1, "the opponent picks from your hand");
    pick_card(&mut d, BEWD);
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&RAIGEKI));
    assert!(d.players[0].graveyard.contains(&BEWD));
    assert_eq!(d.players[0].hand.len(), 2, "Celtic Guardian + a draw");
    assert_eq!(d.players[1].hand.len(), 2);
}

#[test]
fn cestus_of_dagla_turns_battle_damage_into_life() {
    let mut d = duel(&[CESTUS]);
    up(&mut d, 0, 0, KELBEK);
    up(&mut d, 0, 1, CELTIC);
    let opts: Vec<Vec<CardRef>> = d
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::Activate { targets, .. } => Some(targets),
            _ => None,
        })
        .collect();
    assert_eq!(opts, vec![vec![CardRef::monster(0, 0)]], "Fairies only");
    activate(&mut d, CESTUS, vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 2000);
    to_battle(&mut d);
    battle(&mut d, 0, AttackTarget::Direct);
    assert_eq!(d.players[1].lp, 6000);
    assert_eq!(d.players[0].lp, 10000);
}

#[test]
fn final_countdown_wins_after_20_turns() {
    let mut d = duel(&[FINAL_COUNTDOWN]);
    activate(&mut d, FINAL_COUNTDOWN, vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 6000);
    play_until(&mut d, |d| d.is_over() || d.turn == 20 && d.phase == Phase::End);
    assert!(!d.is_over(), "not yet");
    play_until(&mut d, |d| d.is_over());
    assert_eq!(d.turn, 20);
    assert!(matches!(d.result, Some(DuelResult::Win { winner: 0, reason: WinReason::FinalCountdown })), "{:?}", d.result);
}

#[test]
fn mustering_of_the_dark_scorpions_summons_scorpions_from_the_hand() {
    let mut d = duel(&[MUSTERING, CHICK, GORG, MEANAE]);
    assert!(!has_activation(&d, hand_ref(&d, 0, MUSTERING)), "needs Don Zaloog");
    // Don Zaloog is from a later set (Pharaonic Guardian).
    if db().get(76922029).is_none() {
        return;
    }
    up(&mut d, 0, 0, 76922029);
    activate(&mut d, MUSTERING, vec![]);
    pass(&mut d);
    while picking(&d) {
        first(&mut d);
    }
    pass(&mut d);
    let m = monsters(&d, 0);
    assert!(m.contains(&CHICK) && m.contains(&GORG) && m.contains(&MEANAE), "{m:?}");
}

// ------------------------------------------------------------- traps

#[test]
fn final_attack_orders_keeps_monsters_in_attack_position() {
    let mut d = duel(&[]);
    place(&mut d, 0, 0, CELTIC, Position::FaceUpDefense);
    set_card(&mut d, 0, 0, FINAL_ATTACK_ORDERS);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].monsters[0].as_ref().unwrap().position, Position::FaceUpAttack);
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::ChangePosition { .. })));
}

#[test]
fn staunch_defender_makes_the_opponent_attack_your_chosen_monster() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, CELTIC);
    up(&mut d, 1, 1, KELBEK);
    set_card(&mut d, 1, 0, STAUNCH_DEFENDER);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::monster(1, 1)]);
    pass(&mut d);
    d.players[0].monsters[1] = Some(FieldCard::new(NIN_KEN_DOG, Position::FaceUpAttack, 0));
    assert!(!can_attack_target(&d, 1, AttackTarget::Monster(0)), "only Kelbek can be attacked");
    assert!(can_attack_target(&d, 1, AttackTarget::Monster(1)) || monsters(&d, 1).len() < 2);
}

#[test]
fn ojama_trio_fills_the_opponents_field_with_tokens() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, OJAMA_TRIO);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    let tokens: Vec<&FieldCard> = d.players[1].monsters.iter().flatten().collect();
    assert_eq!(tokens.len(), 3);
    assert!(tokens.iter().all(|m| m.card == OJAMA_TOKEN && m.position == Position::FaceUpDefense));
    // They can't be Tributed for a Tribute Summon.
    play_until(&mut d, main1_of(2));
    d.players[1].hand = vec![SUMMONED_SKULL];
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::NormalSummon { .. } | Action::SetMonster { .. })));
}

#[test]
fn arsenal_robber_makes_the_opponent_mill_an_equip_spell() {
    let mut d = duel(&[]);
    d.players[1].deck.push(AXE);
    set_card(&mut d, 0, 0, ARSENAL_ROBBER);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    assert_eq!(d.prompt().player, 1);
    pick_card(&mut d, AXE);
    pass(&mut d);
    assert!(d.players[1].graveyard.contains(&AXE));
}

#[test]
fn skill_drain_negates_face_up_monster_effects() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, MUDORA);
    d.players[0].graveyard = vec![KELBEK];
    up(&mut d, 1, 0, KAYEST);
    up(&mut d, 0, 1, BEWD);
    set_card(&mut d, 0, 0, SKILL_DRAIN);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 7000);
    assert_eq!(d.atk(CardRef::monster(0, 0)), 1500, "Mudora's boost is gone");
    to_battle(&mut d);
    assert!(can_attack_target(&d, 1, AttackTarget::Monster(0)), "Kay'est can be attacked");
}

#[test]
fn really_eternal_rest_destroys_equipped_monsters() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, SILVER_FANG);
    equip(&mut d, 1, 0, AXE, CardRef::monster(1, 0));
    set_card(&mut d, 0, 0, REALLY_ETERNAL_REST);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    assert_eq!(monsters(&d, 1), vec![SILVER_FANG]);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
}

#[test]
fn interdimensional_matter_transporter_banishes_until_the_end_phase() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 0, 0, TRANSPORTER);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert!(d.players[0].banished.contains(&CELTIC));
    play_until(&mut d, |d| d.turn == 2);
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
}

#[test]
fn altar_for_tribute_gains_the_original_atk() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, CELTIC);
    equip(&mut d, 0, 1, AXE, CardRef::monster(0, 0));
    set_card(&mut d, 0, 0, ALTAR);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::monster(0, 0)]);
    pass(&mut d);
    assert_eq!(d.players[0].lp, 9400);
    assert!(d.players[0].graveyard.contains(&CELTIC));
}

#[test]
fn frozen_soul_skips_the_opponents_battle_phase() {
    let mut d = duel(&[]);
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 0, 0, FROZEN_SOUL);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)));
    d.players[0].lp = 5000;
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    play_until(&mut d, |d| d.turn == 2 && d.phase != Phase::Draw && d.phase != Phase::Standby && d.phase != Phase::Main1);
    assert_ne!(d.phase, Phase::Battle);
    assert_eq!(d.players[0].lp, 5000);
}

#[test]
fn dark_scorpion_combination_lets_all_five_hit_directly_for_400() {
    let mut d = duel(&[]);
    for (z, id) in [CHICK, GORG, MEANAE].into_iter().enumerate() {
        up(&mut d, 0, z, id);
    }
    set_card(&mut d, 0, 0, DS_COMBINATION);
    assert!(!has_activation(&d, CardRef::spell_trap(0, 0)), "all five are needed");
    // Don Zaloog and Cliff the Trap Remover are from a later set.
    if db().get(76922029).is_none() || db().get(6967870).is_none() {
        return;
    }
    let mut d = duel(&[]);
    for (z, id) in [76922029, 6967870, CHICK, GORG, MEANAE].into_iter().enumerate() {
        up(&mut d, 0, z, id);
    }
    up(&mut d, 1, 0, BEWD);
    set_card(&mut d, 0, 0, DS_COMBINATION);
    act(&mut d, CardRef::spell_trap(0, 0), vec![]);
    pass(&mut d);
    to_battle(&mut d);
    d.turn = 1;
    attack(&mut d, 2, AttackTarget::Direct);
    pass(&mut d);
    assert_eq!(d.players[1].lp, 7600);
}

#[test]
fn spell_vanishing_negates_a_spell_and_its_copies() {
    // Player 0 activates Pot of Greed with another copy in hand and one in
    // the Deck; player 1's copy is theirs, out of reach.
    let mut d = duel(&[POT, POT]);
    d.players[0].deck.push(POT);
    d.players[1].hand = vec![SILVER_FANG, CELTIC, POT];
    set_card(&mut d, 1, 0, SPELL_VANISHING);
    activate(&mut d, POT, vec![]);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::hand(1, 0), CardRef::hand(1, 1)]);
    pass(&mut d);
    assert!(d.players[0].hand.is_empty(), "Pot of Greed negated, the copy in hand destroyed: {:?}", d.players[0].hand);
    assert!(!d.players[0].deck.contains(&POT), "the copy in the Deck destroyed");
    assert_eq!(d.players[0].graveyard.iter().filter(|&&c| c == POT).count(), 3);
    assert_eq!(d.players[1].hand, vec![POT], "the user's own copy stays");
}

#[test]
fn sakuretsu_armor_destroys_the_attacker() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    set_card(&mut d, 1, 0, SAKURETSU);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    pass(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[1].lp, 8000);
}

#[test]
fn ray_of_hope_returns_two_light_monsters_to_the_deck() {
    let mut d = duel(&[]);
    d.players[0].graveyard = vec![BEWD, OJAMA_GREEN];
    set_card(&mut d, 0, 0, RAY_OF_HOPE);
    act(&mut d, CardRef::spell_trap(0, 0), vec![CardRef::grave(0, 0), CardRef::grave(0, 1)]);
    pass(&mut d);
    assert!(d.players[0].graveyard.iter().all(|&c| c == RAY_OF_HOPE));
    assert!(d.players[0].deck.contains(&BEWD));
}

#[test]
fn blast_held_by_a_tribute_answers_a_tribute_summoned_attacker() {
    let mut d = duel(&[SUMMONED_SKULL]);
    up(&mut d, 0, 0, CELTIC);
    up(&mut d, 0, 1, SILVER_FANG);
    d.apply(Action::NormalSummon { hand_idx: 0, tributes: vec![0] }).unwrap();
    pass(&mut d);
    set_card(&mut d, 1, 0, BLAST_TRIBUTE);
    to_battle(&mut d);
    attack(&mut d, 2, AttackTarget::Direct);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    act(&mut d, CardRef::spell_trap(1, 0), vec![]);
    pass(&mut d);
    assert!(monsters(&d, 0).is_empty(), "every Attack Position monster destroyed");
    assert_eq!(d.players[0].lp, 7000);

    // A monster that wasn't Tribute Summoned: no.
    let mut d = duel(&[]);
    up(&mut d, 0, 0, SUMMONED_SKULL);
    set_card(&mut d, 1, 0, BLAST_TRIBUTE);
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Direct);
    for _ in 0..10 {
        assert!(!has_activation(&d, CardRef::spell_trap(1, 0)));
        if !matches!(d.prompt().kind, PromptKind::Window { .. }) {
            break;
        }
        d.apply(Action::Pass).unwrap();
    }
}

#[test]
fn judgment_of_anubis_turns_spell_removal_back() {
    let mut d = duel(&[MST]);
    up(&mut d, 0, 0, BEWD);
    face_up_st(&mut d, 1, 1, MORALE_BOOST);
    set_card(&mut d, 1, 0, ANUBIS);
    d.players[1].hand = vec![SILVER_FANG];
    activate(&mut d, MST, vec![CardRef::spell_trap(1, 1)]);
    until_can_activate(&mut d, CardRef::spell_trap(1, 0));
    act(&mut d, CardRef::spell_trap(1, 0), vec![CardRef::hand(1, 0)]);
    pass(&mut d);
    pick_card(&mut d, BEWD);
    pass(&mut d);
    assert!(d.players[1].spell_traps[1].is_some(), "Morale Boost saved");
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(d.players[0].lp, 5000);
}

