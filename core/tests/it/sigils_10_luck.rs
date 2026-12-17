//! Rogue: Weighted Coins, Weighted Dice (`DuelConfig::luck`) and Let's Go
//! Gambling (tossing or rolling again), against the real card database.

use std::sync::OnceLock;

use duel_core::engine::PromptKind;
use duel_core::rogue::*;
use duel_core::state::FieldCard;
use duel_core::*;

const DB_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/cards/cards.db");
const ROGUE_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../assets/data/rogue");

const SILVER_FANG: CardId = 90357090; // EARTH beast normal L3 1200/800
const CELTIC: CardId = 91152256; // EARTH warrior normal L4 1400/1200
const BEWD: CardId = 89631139; // LIGHT dragon normal L8 3000/2500
const BARREL_DRAGON: CardId = 81480460; // 3 coins, 2 heads destroy
const TIME_WIZARD: CardId = 71625222; // a called coin
const SAND_GAMBLER: CardId = 50593156; // 3 coins counted
const GRACEFUL_DICE: CardId = 74137509; // a die for a turn's boost
const VILEPAWN: CardId = 73219648; // rolls a 3 against targeting
const CHANGE_OF_HEART: CardId = 4031928;

fn db() -> CardDb {
    static DB: OnceLock<CardDb> = OnceLock::new();
    DB.get_or_init(|| CardDb::load(DB_PATH).unwrap()).clone()
}

fn id(name: &str) -> CardId {
    let db = db();
    let mut ids: Vec<CardId> = db.ids().into_iter().filter(|&i| db.get(i).unwrap().name == name).collect();
    ids.sort();
    *ids.first().unwrap_or_else(|| panic!("no card named {name}"))
}

/// Player 0 in Main Phase 1 of turn 1 from `seed`, with each player's
/// luck, and Let's Go Gambling for the players in `gamblers`.
fn duel(seed: u64, luck: [Luck; 2], gamblers: [bool; 2], hand: &[CardId]) -> Duel {
    let data = RogueData::load(ROGUE_DIR).unwrap();
    let mut sigils: [Vec<SigilCard>; 2] = Default::default();
    for p in 0..2 {
        if gamblers[p] {
            sigils[p] = vec![data.sigil("lets_go_gambling").unwrap().duel_card().unwrap()];
        }
    }
    let cfg = DuelConfig { seed, first_player: 0, sigils, luck, ..Default::default() };
    let (mut d, _) = Duel::new(db(), [vec![SILVER_FANG; 40], vec![CELTIC; 40]], cfg).unwrap();
    while d.phase != Phase::Main1 {
        d.apply(Action::NextPhase).unwrap();
    }
    d.players[0].hand = hand.to_vec();
    d
}

fn plain(seed: u64) -> Duel {
    duel(seed, Default::default(), [false; 2], &[])
}

fn coin(face: bool, weight: u32) -> Luck {
    Luck { coin: Some((face, weight)), die: None }
}

fn die(n: u8, weight: u32) -> Luck {
    Luck { coin: None, die: Some((n, weight)) }
}

fn up(d: &mut Duel, p: PlayerId, zone: usize, id: CardId) {
    d.players[p].monsters[zone] = Some(FieldCard::new(id, Position::FaceUpAttack, 0));
}

fn tosses(ev: &[Event]) -> Vec<(PlayerId, Vec<bool>)> {
    ev.iter()
        .filter_map(|e| match e {
            Event::CoinToss { player, results } => Some((*player, results.clone())),
            _ => None,
        })
        .collect()
}

fn rolls(ev: &[Event]) -> Vec<(PlayerId, u8)> {
    ev.iter().filter_map(|e| if let Event::DiceRolled { player, result } = e { Some((*player, *result)) } else { None }).collect()
}

/// Pass every window until idle in a Main Phase, or a retry is offered.
fn settle(d: &mut Duel) -> Vec<Event> {
    let mut ev = Vec::new();
    for _ in 0..100 {
        if matches!(d.prompt().kind, PromptKind::Retry { .. }) {
            return ev;
        }
        let legal = d.legal_actions();
        if d.prompt().kind == PromptKind::Idle && legal.contains(&Action::NextPhase) {
            return ev;
        }
        let a = if legal.contains(&Action::Pass) { Action::Pass } else { legal[0].clone() };
        ev.extend(d.apply(a).unwrap());
    }
    panic!("never settled");
}

/// Barrel Dragon (player 0, zone 0) fires at a Blue-Eyes; what happened
/// until idle or a retry prompt.
fn fire_barrel(d: &mut Duel) -> Vec<Event> {
    up(d, 0, 0, BARREL_DRAGON);
    up(d, 1, 0, BEWD);
    let mut ev = d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
    ev.extend(settle(d));
    ev
}

fn barrel_hit(results: &[bool]) -> bool {
    results.iter().filter(|&&h| h).count() >= 2
}

// ------------------------------------------------------------- weighting

/// Upstream: choice_relics.py WEIGHTED, `Duel.SetRogueWeight(0, 'coin',
/// face, 2)`: the chosen face counts twice.
#[test]
fn weighted_coins_land_on_the_chosen_face_twice_as_often() {
    for face in [true, false] {
        let (mut hits, mut all) = (0, 0);
        for seed in 0..200 {
            let mut d = duel(seed, [coin(face, 2), Luck::default()], [false; 2], &[]);
            for (p, results) in tosses(&fire_barrel(&mut d)) {
                assert_eq!(p, 0);
                hits += results.iter().filter(|&&h| h == face).count();
                all += results.len();
            }
        }
        let share = hits as f64 / all as f64;
        assert!((0.58..0.75).contains(&share), "face {face}: {share} of {all}");
    }
}

/// Upstream: `Duel.SetRogueWeight(0, 'dice', n, 3)`: the chosen number
/// counts three times.
#[test]
fn weighted_dice_land_on_the_chosen_number_three_times_as_often() {
    let mut seen = [0usize; 7];
    for seed in 0..300 {
        let mut d = duel(seed, [die(4, 3), Luck::default()], [false; 2], &[GRACEFUL_DICE]);
        up(&mut d, 0, 0, CELTIC);
        let src = CardRef::hand(0, 0);
        let mut ev = d.apply(Action::Activate { source: src, targets: vec![] }).unwrap();
        ev.extend(settle(&mut d));
        let r = rolls(&ev);
        assert_eq!(r.len(), 1);
        seen[r[0].1 as usize] += 1;
        assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 100 * r[0].1 as i32, "the roll counts");
    }
    let share = |n: usize| seen[n] as f64 / 300.0;
    assert!((0.29..0.46).contains(&share(4)), "{seen:?}");
    for n in [1, 2, 3, 5, 6] {
        assert!((0.05..0.21).contains(&share(n)), "{n}: {seen:?}");
    }
}

/// Without luck, tosses draw exactly as they always have; luck on the
/// opponent doesn't touch the tosses a player makes.
#[test]
fn luck_weighs_only_its_own_players_tosses() {
    for seed in 0..20 {
        let mut a = plain(seed);
        let mut b = duel(seed, [Luck::default(), Luck { coin: Some((false, 9)), die: Some((1, 9)) }], [false; 2], &[]);
        assert_eq!(tosses(&fire_barrel(&mut a)), tosses(&fire_barrel(&mut b)), "seed {seed}");
    }
}

/// Dice Jar: each player rolls with their own luck.
#[test]
fn dice_jar_rolls_with_each_players_luck() {
    let jar = id("Dice Jar");
    let mut sixes = 0;
    let mut all = 0;
    for seed in 0..40 {
        let mut d = duel(seed, [Luck::default(), die(6, 50)], [true, true], &[]);
        d.players[0].monsters[0] = Some(FieldCard::new(jar, Position::FaceDownDefense, 0));
        let mut ev = d.apply(Action::FlipSummon { zone: 0 }).unwrap();
        ev.extend(settle(&mut d));
        assert_ne!(d.prompt().kind, PromptKind::Retry { card: jar }, "rolled until they differ: no retry");
        for (p, r) in rolls(&ev) {
            if p == 1 {
                all += 1;
                sixes += (r == 6) as usize;
            }
        }
    }
    assert!(sixes * 10 >= all * 8, "{sixes} of {all}");
}

// ------------------------------------------------------- Let's Go Gambling

#[test]
fn lets_go_gambling_offers_a_retry_after_a_toss() {
    let mut d = duel(1, Default::default(), [true, false], &[]);
    let ev = fire_barrel(&mut d);
    assert_eq!(d.prompt().player, 0);
    assert_eq!(d.prompt().kind, PromptKind::Retry { card: BARREL_DRAGON });
    assert_eq!(d.legal_actions(), vec![Action::Retry { again: true }, Action::Retry { again: false }]);
    assert_eq!(tosses(&ev).len(), 1, "tossed before asking");
    assert_eq!(d.players[1].monster_count(), 1, "nothing happened yet");
}

#[test]
fn keeping_the_toss_uses_the_first_result() {
    for seed in 0..12 {
        let mut d = duel(seed, Default::default(), [true, false], &[]);
        let first = tosses(&fire_barrel(&mut d))[0].1.clone();
        let mut ev = d.apply(Action::Retry { again: false }).unwrap();
        ev.extend(settle(&mut d));
        assert!(tosses(&ev).is_empty());
        assert_eq!(d.players[1].monster_count(), if barrel_hit(&first) { 0 } else { 1 }, "seed {seed}");
        assert_eq!(d.prompt().kind, PromptKind::Idle);
        assert!(d.chain().is_empty());
    }
}

#[test]
fn tossing_again_uses_the_new_result() {
    let mut outcomes = [false; 2];
    for seed in 0..16 {
        let mut d = duel(seed, Default::default(), [true, false], &[]);
        fire_barrel(&mut d);
        let mut ev = d.apply(Action::Retry { again: true }).unwrap();
        ev.extend(settle(&mut d));
        let t = tosses(&ev);
        assert_eq!(t.len(), 1, "one new toss, not asked again");
        let hit = barrel_hit(&t[0].1);
        outcomes[hit as usize] = true;
        assert_eq!(d.players[1].monster_count(), if hit { 0 } else { 1 }, "seed {seed}");
        assert_eq!(d.prompt().kind, PromptKind::Idle);
    }
    assert_eq!(outcomes, [true, true]);
}

/// Upstream: a flag effect reset at the End Phase, set only when the
/// player says yes.
#[test]
fn the_retry_is_once_per_turn_and_declining_keeps_it() {
    let mut d = duel(2, Default::default(), [true, false], &[]);
    fire_barrel(&mut d);
    d.apply(Action::Retry { again: false }).unwrap();
    settle(&mut d);
    // Declined: still there for the next toss this turn.
    d.players[0].monsters[0] = None;
    d.players[1].monsters[0] = None;
    fire_barrel(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::Retry { .. }), "asked again");
    d.apply(Action::Retry { again: true }).unwrap();
    settle(&mut d);
    // Used: not again this turn.
    d.players[0].monsters[0] = None;
    d.players[1].monsters[0] = None;
    let ev = fire_barrel(&mut d);
    assert_eq!(tosses(&ev).len(), 1);
    assert_eq!(d.prompt().kind, PromptKind::Idle, "used this turn");
    // A later turn: again.
    d.turn = 3;
    d.players[0].monsters[0] = None;
    d.players[1].monsters[0] = None;
    fire_barrel(&mut d);
    assert!(matches!(d.prompt().kind, PromptKind::Retry { .. }), "a new turn");
}

#[test]
fn only_the_sigils_owner_may_retry() {
    for seed in 0..6 {
        let mut d = duel(seed, Default::default(), [false, true], &[]);
        let ev = fire_barrel(&mut d);
        assert_eq!(tosses(&ev).len(), 1);
        assert_eq!(d.prompt().kind, PromptKind::Idle, "the opponent's sigil doesn't ask");
    }
}

/// A called coin (Time Wizard): called, tossed, retried, then resolved.
#[test]
fn a_called_toss_can_be_retried() {
    let mut outcomes = [false; 2];
    for seed in 0..12 {
        let mut d = duel(seed, Default::default(), [true, false], &[]);
        up(&mut d, 0, 0, TIME_WIZARD);
        up(&mut d, 0, 1, CELTIC);
        up(&mut d, 1, 0, BEWD);
        d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
        assert_eq!(d.prompt().kind, PromptKind::CallCoin { card: TIME_WIZARD });
        d.apply(Action::CallCoin { heads: true }).unwrap();
        settle(&mut d);
        assert_eq!(d.prompt().kind, PromptKind::Retry { card: TIME_WIZARD });
        let mut ev = d.apply(Action::Retry { again: true }).unwrap();
        ev.extend(settle(&mut d));
        let right = tosses(&ev)[0].1[0];
        outcomes[right as usize] = true;
        if right {
            assert_eq!(d.players[1].monster_count(), 0);
            assert_eq!(d.players[0].monster_count(), 2);
        } else {
            assert_eq!(d.players[0].monster_count(), 0);
            assert_eq!(d.players[1].monster_count(), 1);
        }
        assert!(d.chain().is_empty());
    }
    assert_eq!(outcomes, [true, true]);
}

/// Sand Gambler counts its heads (`CoinCount`).
#[test]
fn counted_coins_can_be_retried() {
    for seed in 0..8 {
        let mut d = duel(seed, Default::default(), [true, false], &[]);
        up(&mut d, 0, 0, SAND_GAMBLER);
        up(&mut d, 0, 1, CELTIC);
        up(&mut d, 1, 0, BEWD);
        d.apply(Action::Activate { source: CardRef::monster(0, 0), targets: vec![] }).unwrap();
        settle(&mut d);
        assert_eq!(d.prompt().kind, PromptKind::Retry { card: SAND_GAMBLER });
        let mut ev = d.apply(Action::Retry { again: true }).unwrap();
        ev.extend(settle(&mut d));
        let c = &tosses(&ev)[0].1;
        let heads = c.iter().filter(|&&h| h).count();
        assert_eq!(d.players[1].monster_count() == 0, heads == 3, "{c:?}");
        assert_eq!(d.players[0].monster_count() == 0, heads == 0, "{c:?}");
    }
}

#[test]
fn a_die_can_be_rolled_again() {
    for seed in 0..8 {
        let mut d = duel(seed, Default::default(), [true, false], &[GRACEFUL_DICE]);
        up(&mut d, 0, 0, CELTIC);
        d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![] }).unwrap();
        settle(&mut d);
        assert_eq!(d.prompt().kind, PromptKind::Retry { card: GRACEFUL_DICE });
        let mut ev = d.apply(Action::Retry { again: true }).unwrap();
        ev.extend(settle(&mut d));
        let r = rolls(&ev);
        assert_eq!(r.len(), 1);
        assert_eq!(d.atk(CardRef::monster(0, 0)), 1400 + 100 * r[0].1 as i32, "the new roll counts");
    }
}

/// The retry comes first; Second Coin Toss still redoes a toss that loses
/// after it (the operation runs on once the player answers).
#[test]
fn second_coin_toss_still_follows_a_kept_loss() {
    let toss = id("Second Coin Toss");
    let mut checked = false;
    for seed in 0..16 {
        let mut d = duel(seed, Default::default(), [true, false], &[]);
        d.players[0].spell_traps[1] = Some(FieldCard::new(toss, Position::FaceUpAttack, 0));
        let first = tosses(&fire_barrel(&mut d))[0].1.clone();
        let mut ev = d.apply(Action::Retry { again: false }).unwrap();
        ev.extend(settle(&mut d));
        let t = tosses(&ev);
        if barrel_hit(&first) {
            assert!(t.is_empty());
            assert_eq!(d.players[1].monster_count(), 0);
        } else {
            assert_eq!(t.len(), 1, "Second Coin Toss tosses again");
            assert_eq!(d.players[1].monster_count(), if barrel_hit(&t[0].1) { 0 } else { 1 });
            checked = true;
        }
    }
    assert!(checked);
}

/// Archfiend protection dice roll before the effect resolves, where
/// nothing can wait: a roll that fails its owner is rolled again at once.
/// Upstream: EVENT_TOSS_DICE_NEGATE asks with Duel.SelectYesNo.
#[test]
fn an_archfiends_failed_protection_roll_is_rolled_again() {
    let (mut again, mut once) = (false, false);
    for seed in 0..20 {
        let mut d = duel(seed, Default::default(), [false, true], &[CHANGE_OF_HEART]);
        up(&mut d, 1, 0, VILEPAWN);
        let mut ev = d.apply(Action::Activate { source: CardRef::hand(0, 0), targets: vec![CardRef::monster(1, 0)] }).unwrap();
        ev.extend(settle(&mut d));
        let r = rolls(&ev);
        assert!(r.iter().all(|&(p, _)| p == 1));
        if r[0].1 == 3 {
            assert_eq!(r.len(), 1);
            once = true;
        } else {
            assert_eq!(r.len(), 2, "seed {seed}: rolled again");
            again = true;
        }
        let kept = r.last().unwrap().1 == 3;
        assert_eq!(d.players[1].monsters[0].as_ref().is_some_and(|m| m.card == VILEPAWN), kept, "seed {seed}: {r:?}");
    }
    assert!(again && once);
}

/// The AI tosses again a toss that loses, and keeps one that wins.
#[test]
fn the_ai_retries_only_a_losing_toss() {
    use duel_core::ai::{Agent, RuleAgent};
    let mut seen = [false; 2];
    for seed in 0..12 {
        let mut d = duel(seed, Default::default(), [true, false], &[]);
        let first = tosses(&fire_barrel(&mut d))[0].1.clone();
        let legal = d.legal_actions();
        let a = RuleAgent::from_json_str(r#"{"rules":[]}"#).unwrap().choose(&d, &legal);
        assert_eq!(a, Action::Retry { again: !barrel_hit(&first) }, "{first:?}");
        seen[barrel_hit(&first) as usize] = true;
    }
    assert_eq!(seen, [true, true]);
}
