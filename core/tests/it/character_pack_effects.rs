//! Effects of the cards in the Yami Yugi and Seto Kaiba boosters
//! (`assets/data/cards/packs/YAMI-YUGI.json`, `SETO-KAIBA.json`) that came
//! in with them, from many products and eras, against the real card
//! database.

use duel_core::action::AttackTarget;
use duel_core::*;

use super::effect_helpers::*;

// Cards from earlier sets.
const BEWD: CardId = 89631139; // 3000/2500
const CELTIC: CardId = 91152256; // Level 4, 1400/1200
const KURIBOH: CardId = 40640057; // 300/200
const MILLENNIUM_SHIELD: CardId = 32012841; // 0/3000
const SUMMONED_SKULL: CardId = 70781052; // 2500/1200
const DARK_MAGICIAN: CardId = 46986414;
const GAZELLE: CardId = 5818798;
const RED_EYES: CardId = 74677422;
const METALMORPH: CardId = 68540058;
const TOON_WORLD: CardId = 15259703;
const SWORDS: CardId = 72302403;
const POT_OF_GREED: CardId = 55144522;
const DARK_HOLE: CardId = 53129443;
const OOKAZI: CardId = 19523799;
const GRACEFUL_CHARITY: CardId = 79571449;
const MST: CardId = 5318639;
const GREEN_GADGET: CardId = 41172955;
const RED_GADGET: CardId = 86445415;
const YELLOW_GADGET: CardId = 13839120;

// The booster cards.
const BERFOMET: CardId = 77207191;
const CHIMERA: CardId = 4796100;
const CARD_OF_SANCTITY: CardId = 42664989;
const EXCHANGE: CardId = 5556668;
const MAGIC_FORMULA: CardId = 67227834;
const MYSTIC_BOX: CardId = 25774450;
const MAKIU: CardId = 27827272;
const STRONGHOLD: CardId = 13955608;
const SWIFT_GAIA: CardId = 16589042;
const THE_TRICKY: CardId = 14778250;
const TRICKY_SPELL_4: CardId = 75622824;
const TRICKY_TOKEN: CardId = 75622825;
const REFPANEL: CardId = 35563539;
const GANDORA: CardId = 64681432;
const TOON_DMG: CardId = 90960358;
const VALKYRIA: CardId = 80304126;
const FAMILIAR_KNIGHT: CardId = 89731911;
const VIRUS_CANNON: CardId = 54591086;
const RARE_METAL_DRAGON: CardId = 25236056;
const CARD_OF_DEMISE: CardId = 59750328;
const SPELL_SHATTERING_ARROW: CardId = 93260132;
const REBMD: CardId = 64335804;

/// Where `p`'s monster `id` is.
fn at(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::monster(p, d.players[p].monsters.iter().position(|m| m.as_ref().is_some_and(|m| m.card == id)).unwrap())
}

/// Where `p`'s Spell/Trap `id` is.
fn st(d: &Duel, p: PlayerId, id: CardId) -> CardRef {
    CardRef::spell_trap(p, d.players[p].spell_traps.iter().position(|s| s.as_ref().is_some_and(|s| s.card == id)).unwrap())
}

/// Take the optional effect offered now.
fn accept(d: &mut Duel) {
    settle(d);
    let a = d.legal_actions().into_iter().find(|a| matches!(a, Action::Activate { .. })).expect("an effect to take");
    d.apply(a).unwrap();
}

#[test]
fn berfomet_adds_gazelle_when_summoned() {
    let mut d = duel_with(&[BERFOMET], &[GAZELLE]);
    up(&mut d, 0, 0, KURIBOH);
    summon(&mut d, BERFOMET, vec![0]);
    accept(&mut d);
    resolve(&mut d);
    assert!(hand(&d, 0).contains(&GAZELLE));
}

#[test]
fn chimera_destroyed_revives_berfomet() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, CHIMERA);
    d.players[0].graveyard = vec![BERFOMET];
    activate(&mut d, DARK_HOLE, vec![]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![BERFOMET]);
}

#[test]
fn chimera_banished_by_destruction_still_revives() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GANDORA);
    up(&mut d, 0, 1, CHIMERA);
    d.players[0].graveyard = vec![GAZELLE];
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert!(banished(&d, 0).contains(&CHIMERA));
    assert_eq!(monsters(&d, 0), vec![GANDORA, GAZELLE]);
}

#[test]
fn magic_formula_gives_700_and_1000_lp_when_it_goes() {
    let mut d = duel(&[MAGIC_FORMULA, MST]);
    up(&mut d, 0, 0, DARK_MAGICIAN);
    up(&mut d, 0, 1, KURIBOH);
    assert!(!options(&d, hand_ref(&d, 0, MAGIC_FORMULA)).contains(&vec![M0(1)]), "only Dark Magician (Girl)");
    activate(&mut d, MAGIC_FORMULA, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 3200);
    let formula = st(&d, 0, MAGIC_FORMULA);
    activate(&mut d, MST, vec![formula]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2500);
    assert_eq!(d.players[0].lp, 9000);
}

#[test]
fn makiu_destroys_what_the_skulls_atk_beats_and_skips_the_battle_phase() {
    let mut d = duel(&[MAKIU]);
    d.turn = 3; // a turn with a Battle Phase
    up(&mut d, 0, 0, SUMMONED_SKULL);
    up(&mut d, 1, 0, BEWD); // DEF 2500
    up(&mut d, 1, 1, MILLENNIUM_SHIELD); // DEF 3000
    set_monster(&mut d, 1, 2, KURIBOH);
    activate(&mut d, MAKIU, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 1), vec![MILLENNIUM_SHIELD]);
    d.apply(Action::NextPhase).unwrap();
    assert_ne!(d.phase, Phase::Battle);
}

#[test]
fn mystic_box_destroys_then_gives_control() {
    let mut d = duel(&[MYSTIC_BOX]);
    up(&mut d, 0, 0, KURIBOH);
    up(&mut d, 1, 0, BEWD);
    activate(&mut d, MYSTIC_BOX, vec![M1(0), M0(0)]);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(monsters(&d, 1), vec![KURIBOH]);
}

#[test]
fn stronghold_is_a_2000_def_wall_with_3000_more_atk_beside_the_gadgets() {
    let mut d = duel(&[]);
    set_card(&mut d, 0, 0, STRONGHOLD);
    use_at(&mut d, ST0(0));
    resolve(&mut d);
    let r = at(&d, 0, STRONGHOLD);
    assert_eq!((d.atk(r), d.def(r)), (0, 2000));
    let mut free = (0..5).filter(|&z| d.players[0].monsters[z].is_none());
    let (a, b, c) = (free.next().unwrap(), free.next().unwrap(), free.next().unwrap());
    up(&mut d, 0, a, GREEN_GADGET);
    up(&mut d, 0, b, RED_GADGET);
    assert_eq!(d.atk(r), 0, "all three Gadgets");
    up(&mut d, 0, c, YELLOW_GADGET);
    assert_eq!(d.atk(r), 3000);
}

#[test]
fn the_tricky_summons_itself_by_discarding() {
    let mut d = duel(&[THE_TRICKY, KURIBOH]);
    let tricky = hand_ref(&d, 0, THE_TRICKY);
    let kuriboh = hand_ref(&d, 0, KURIBOH);
    activate_at(&mut d, tricky, vec![kuriboh]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![THE_TRICKY]);
    assert_eq!(grave(&d, 0), vec![KURIBOH]);
}

#[test]
fn tricky_spell_4_makes_a_token_per_opposing_monster_that_cant_attack() {
    let mut d = duel(&[TRICKY_SPELL_4]);
    up(&mut d, 0, 0, THE_TRICKY);
    up(&mut d, 1, 0, KURIBOH);
    up(&mut d, 1, 1, CELTIC);
    activate(&mut d, TRICKY_SPELL_4, vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![TRICKY_TOKEN, TRICKY_TOKEN]);
    assert!(d.players[0].monsters.iter().flatten().all(|m| m.position == Position::FaceUpDefense));
    assert!(grave(&d, 0).contains(&THE_TRICKY));
    let z = at(&d, 0, TRICKY_TOKEN).idx;
    d.players[0].monsters[z].as_mut().unwrap().position = Position::FaceUpAttack;
    up(&mut d, 0, 4, KURIBOH);
    to_battle(&mut d);
    assert!(can_attack(&d, 4));
    assert!(!can_attack(&d, z));
}

#[test]
fn mystical_refpanel_makes_the_opponent_draw_for_pot_of_greed() {
    let mut d = duel(&[POT_OF_GREED]);
    set_card(&mut d, 1, 0, REFPANEL);
    let before = hand(&d, 1).len();
    activate(&mut d, POT_OF_GREED, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert!(hand(&d, 0).is_empty());
    assert_eq!(hand(&d, 1).len(), before + 2);
}

#[test]
fn mystical_refpanel_turns_ookazi_on_its_user() {
    let mut d = duel(&[OOKAZI]);
    set_card(&mut d, 1, 0, REFPANEL);
    activate(&mut d, OOKAZI, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert_eq!((d.players[0].lp, d.players[1].lp), (7200, 8000));
}

#[test]
fn mystical_refpanel_makes_the_opponent_use_graceful_charity() {
    let mut d = duel(&[GRACEFUL_CHARITY]);
    set_card(&mut d, 1, 0, REFPANEL);
    let before = hand(&d, 1).len();
    activate(&mut d, GRACEFUL_CHARITY, vec![]);
    play_until(&mut d, |d| d.prompt().player == 1 && has_activation(d, ST1(0)));
    use_at(&mut d, ST1(0));
    resolve(&mut d);
    assert!(hand(&d, 0).is_empty());
    assert_eq!(hand(&d, 1).len(), before + 1);
    assert_eq!(grave(&d, 1).len(), 3, "2 discards and Refpanel");
}

#[test]
fn mystical_refpanel_doesnt_answer_dark_hole() {
    let mut d = duel(&[DARK_HOLE]);
    up(&mut d, 0, 0, KURIBOH);
    set_card(&mut d, 1, 0, REFPANEL);
    activate(&mut d, DARK_HOLE, vec![]);
    let mut offered = false;
    for _ in 0..20 {
        if idle(&d) {
            break;
        }
        offered |= has_activation(&d, ST1(0));
        d.apply(Action::Pass).unwrap();
    }
    assert!(!offered);
}

#[test]
fn gandora_pays_half_and_banishes_the_field_gaining_300_each() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, GANDORA);
    up(&mut d, 0, 1, KURIBOH);
    up(&mut d, 1, 0, BEWD);
    up(&mut d, 1, 1, CELTIC);
    set_card(&mut d, 1, 0, REFPANEL);
    use_at(&mut d, M0(0));
    resolve(&mut d);
    assert_eq!(d.players[0].lp, 4000);
    assert_eq!(monsters(&d, 0), vec![GANDORA]);
    assert!(monsters(&d, 1).is_empty());
    assert_eq!(banished(&d, 0), vec![KURIBOH]);
    assert_eq!(banished(&d, 1).len(), 3);
    assert_eq!(d.atk(M0(0)), 1200);
}

#[test]
fn gandora_normal_summoned_goes_to_the_gy_in_the_end_phase() {
    let mut d = duel(&[GANDORA]);
    up(&mut d, 0, 0, KURIBOH);
    up(&mut d, 0, 1, CELTIC);
    summon(&mut d, GANDORA, vec![0, 1]);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![GANDORA]);
    to(&mut d, 2, Phase::Main1);
    assert!(grave(&d, 0).contains(&GANDORA));
}

#[test]
fn toon_dark_magician_girl_needs_toon_world_and_counts_dark_magicians() {
    let mut d = duel(&[TOON_DMG]);
    up(&mut d, 0, 0, KURIBOH);
    let tdmg = hand_ref(&d, 0, TOON_DMG);
    assert!(!has_activation(&d, tdmg), "no Toon World");
    face_up(&mut d, 0, 0, TOON_WORLD);
    activate_at(&mut d, tdmg, vec![M0(0)]);
    resolve(&mut d);
    let r = at(&d, 0, TOON_DMG);
    assert_eq!(d.atk(r), 2000);
    d.players[1].graveyard = vec![DARK_MAGICIAN];
    assert_eq!(d.atk(r), 2300);
}

#[test]
fn magicians_valkyria_shields_the_other_spellcasters() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, BEWD);
    up(&mut d, 1, 0, VALKYRIA);
    up(&mut d, 1, 1, DARK_MAGICIAN);
    up(&mut d, 1, 2, KURIBOH);
    to_battle(&mut d);
    let legal = d.legal_actions();
    let can = |z| legal.contains(&Action::Attack { attacker: 0, target: AttackTarget::Monster(z) });
    assert!(can(0), "Valkyria herself");
    assert!(!can(1), "Dark Magician");
    assert!(can(2), "not a Spellcaster");
}

#[test]
fn familiar_knight_lets_each_player_summon_a_level_4() {
    let mut d = duel(&[CELTIC]);
    up(&mut d, 0, 0, FAMILIAR_KNIGHT);
    up(&mut d, 1, 0, BEWD);
    d.players[1].hand = vec![CELTIC];
    to_battle(&mut d);
    attack(&mut d, 0, AttackTarget::Monster(0));
    resolve(&mut d);
    assert!(grave(&d, 0).contains(&FAMILIAR_KNIGHT));
    assert_eq!(monsters(&d, 0), vec![CELTIC]);
    assert_eq!(monsters(&d, 1), vec![BEWD, CELTIC]);
}

#[test]
fn virus_cannon_mills_a_spell_per_tribute() {
    let mut d = duel(&[]);
    up(&mut d, 0, 0, KURIBOH);
    up(&mut d, 0, 1, CELTIC);
    set_card(&mut d, 0, 0, VIRUS_CANNON);
    for _ in 0..3 {
        d.players[1].deck.push(POT_OF_GREED);
    }
    let both = options(&d, ST0(0)).into_iter().max_by_key(|t| t.len()).unwrap();
    assert_eq!(both.len(), 2);
    activate_at(&mut d, ST0(0), both);
    resolve(&mut d);
    assert!(monsters(&d, 0).is_empty());
    assert_eq!(grave(&d, 1), vec![POT_OF_GREED, POT_OF_GREED]);
}

#[test]
fn exchange_swaps_a_card_each_way() {
    let mut d = duel(&[EXCHANGE, KURIBOH]);
    d.players[1].hand = vec![BEWD];
    activate(&mut d, EXCHANGE, vec![]);
    resolve(&mut d);
    assert_eq!(hand(&d, 0), vec![BEWD]);
    assert_eq!(hand(&d, 1), vec![KURIBOH]);
}

#[test]
fn rare_metal_dragon_and_red_eyes_black_metal_dragon_cant_be_normal_summoned() {
    let mut d = duel(&[RARE_METAL_DRAGON, REBMD]);
    up(&mut d, 0, 0, KURIBOH);
    up(&mut d, 0, 1, CELTIC);
    assert!(!can_summon(&d, RARE_METAL_DRAGON, vec![]));
    assert!(!can_summon(&d, REBMD, vec![0, 1]));
}

/// Red-Eyes Black Metal Dragon in the Deck, if `p` has one.
fn rebmd_in_deck(d: &Duel, p: PlayerId) -> Option<CardRef> {
    d.players[p].deck.iter().position(|&c| c == REBMD).map(|i| CardRef::new(p, Location::Deck, i))
}

#[test]
fn red_eyes_black_metal_dragon_summons_itself_from_the_deck_tributing_a_metalmorphed_red_eyes() {
    let mut d = duel_with(&[], &[REBMD]);
    up(&mut d, 0, 0, RED_EYES);
    set_card(&mut d, 0, 0, METALMORPH);
    assert!(!has_activation(&d, rebmd_in_deck(&d, 0).unwrap()), "not before Metalmorph");
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert_eq!(d.atk(M0(0)), 2700);
    let rebmd = rebmd_in_deck(&d, 0).unwrap();
    use_at(&mut d, rebmd);
    resolve(&mut d);
    assert_eq!(monsters(&d, 0), vec![REBMD]);
    assert!(grave(&d, 0).contains(&RED_EYES));
    assert!(grave(&d, 0).contains(&METALMORPH));
    assert!(rebmd_in_deck(&d, 0).is_none());
}

#[test]
fn red_eyes_black_metal_dragon_needs_red_eyes_under_metalmorph() {
    let mut d = duel_with(&[], &[REBMD]);
    up(&mut d, 0, 0, CELTIC);
    set_card(&mut d, 0, 0, METALMORPH);
    activate_at(&mut d, ST0(0), vec![M0(0)]);
    resolve(&mut d);
    assert!(!has_activation(&d, rebmd_in_deck(&d, 0).unwrap()));
}

#[test]
fn swift_gaia_needs_no_tribute_only_alone() {
    let mut d = duel(&[SWIFT_GAIA]);
    up(&mut d, 0, 0, KURIBOH);
    assert!(can_summon(&d, SWIFT_GAIA, vec![]));
    assert!(!d.legal_actions().iter().any(|a| matches!(a, Action::SetMonster { tributes, .. } if tributes.is_empty())), "not Set");
    d.players[0].hand.push(CELTIC);
    assert!(!can_summon(&d, SWIFT_GAIA, vec![]));
}

#[test]
fn card_of_sanctity_banishes_the_rest_and_draws_to_2() {
    let mut d = duel(&[CARD_OF_SANCTITY, KURIBOH, CELTIC]);
    up(&mut d, 0, 0, BEWD);
    activate(&mut d, CARD_OF_SANCTITY, vec![]);
    resolve(&mut d);
    let mut gone = banished(&d, 0);
    gone.sort();
    let mut want = vec![BEWD, KURIBOH, CELTIC];
    want.sort();
    assert_eq!(gone, want);
    assert_eq!(hand(&d, 0).len(), 2);
}

#[test]
fn card_of_sanctity_banishes_as_a_cost_with_only_a_hand() {
    let mut d = duel(&[CARD_OF_SANCTITY, KURIBOH]);
    activate(&mut d, CARD_OF_SANCTITY, vec![]);
    assert_eq!(banished(&d, 0), vec![KURIBOH], "banished on activation");
    resolve(&mut d);
    assert_eq!(hand(&d, 0).len(), 2);
}

#[test]
fn card_of_sanctity_needs_another_card() {
    let d = duel(&[CARD_OF_SANCTITY]);
    assert!(!has_activation(&d, hand_ref(&d, 0, CARD_OF_SANCTITY)));
}

#[test]
fn spell_shattering_arrow_burns_500_per_face_up_spell() {
    let mut d = duel(&[SPELL_SHATTERING_ARROW]);
    face_up(&mut d, 1, 0, TOON_WORLD);
    face_up(&mut d, 1, 1, SWORDS);
    set_card(&mut d, 1, 2, POT_OF_GREED);
    activate(&mut d, SPELL_SHATTERING_ARROW, vec![]);
    resolve(&mut d);
    assert_eq!(spell_traps(&d, 1), vec![POT_OF_GREED]);
    assert_eq!(d.players[1].lp, 7000);
}

#[test]
fn card_of_demise_draws_to_3_then_loses_the_hand_and_locks_special_summons() {
    let mut d = duel(&[CARD_OF_DEMISE]);
    activate(&mut d, CARD_OF_DEMISE, vec![]);
    resolve(&mut d);
    assert_eq!(hand(&d, 0).len(), 3);
    assert!(!d.may_summon(0, KURIBOH, true));
    assert!(d.may_summon(0, KURIBOH, false));
    to(&mut d, 2, Phase::Main1);
    assert!(hand(&d, 0).is_empty());
    assert_eq!(grave(&d, 0).len(), 4);
}

#[test]
fn card_of_demise_cant_follow_a_special_summon() {
    let mut d = duel(&[CARD_OF_DEMISE, THE_TRICKY, KURIBOH]);
    let tricky = hand_ref(&d, 0, THE_TRICKY);
    let kuriboh = hand_ref(&d, 0, KURIBOH);
    activate_at(&mut d, tricky, vec![kuriboh]);
    resolve(&mut d);
    assert!(!has_activation(&d, hand_ref(&d, 0, CARD_OF_DEMISE)));
}

