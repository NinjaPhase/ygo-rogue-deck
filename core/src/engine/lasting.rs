//! What effects leave behind that outlives their card, and the rules face-up
//! cards put on both players' fields and GYs (Necrovalley, Kaiser Colosseum,
//! Rivalry of Warlords).

use super::*;
use crate::script::op::rule;

/// A Type a player's monsters are for a turn (D. Tribe).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TurnRace {
    pub(super) player: PlayerId,
    /// An index in `effects::RACES`.
    pub(super) race: usize,
    pub(super) turn: u32,
    /// The DNA Surgeries face-up then: one that came after goes first.
    pub(super) seen: Vec<Tracked>,
}

/// A rule for the rest of a turn (`this_turn(...)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TurnRule {
    /// `op::rule::*`.
    pub(super) kind: u16,
    pub(super) player: PlayerId,
    pub(super) card: CardId,
    /// Its filter in the card's script.
    pub(super) pred: u16,
    pub(super) turn: u32,
    /// Part of a cost: gone if that activation is negated.
    pub(super) oath: bool,
    /// Only these cards, those it held for as it resolved (Amazoness Scouts).
    pub(super) only: Option<Vec<Tracked>>,
}

/// The state behind this file's rules, each entry with the turn it is for.
#[derive(Debug, Clone, Default)]
pub(super) struct Lasting {
    pub(super) sigils: super::sigils::SigilState,
    /// Equip Cards sent to the GY instead (Dented Shield).
    pub(super) shield: super::sigil_shield::Shield,
    pub(super) unmarked: super::graves::Unmarked,
    /// The monster a Normal Summon under way took from the GY (Skull
    /// Servant): banished when it leaves the field.
    pub(super) summoned_from_grave: Option<crate::pile::Uid>,
    /// The cards an effect destroys together that nothing protected as it
    /// began.
    pub(super) exposed: Vec<crate::pile::Uid>,
    /// A player's own hand size limit (Hieroglyph Lithograph).
    pub(super) hand_limit: [Option<usize>; 2],
    pub(super) races: Vec<TurnRace>,
    pub(super) rules: Vec<TurnRule>,
    /// No Normal Summon or Set (Lava Golem).
    pub(super) no_normal: Vec<(PlayerId, u32)>,
    /// No Normal Summon, Set or Special Summon (Non Aggression Area).
    pub(super) no_summons: Vec<(PlayerId, u32)>,
    /// Who Normal Summoned or Set, and when.
    pub(super) normal_summons: Vec<(PlayerId, u32)>,
    /// Who Special Summoned, and when (Card of Demise).
    pub(super) special_summons: Vec<(PlayerId, u32)>,
    /// No Special Summon for the rest of the turn (Card of Demise).
    pub(super) no_special: Vec<(PlayerId, u32)>,
    /// The turn that goes to its End Phase (Neko Mane King).
    pub(super) to_end_phase: Option<u32>,
    /// The damage a chain link would deal a player: to the other player
    /// (Barrel Behind the Door), or none (Trap of Board Eraser).
    pub(super) diverted: Vec<(usize, PlayerId, bool)>,
    /// The chain link resolving deals damage as this card.
    pub(super) damage_by: Option<CardId>,
    /// Fire Princess's damage for LP gained is being dealt.
    pub(super) burning: bool,
    /// The card whose effect deals the damage about to be dealt with no
    /// chain: told (`Event::Applies`) if it is.
    pub(super) applying: Option<CardRef>,
    /// Banished face-down, with the card that keeps it (Different Dimension
    /// Capsule).
    pub(super) set_aside: Vec<(Tracked, Uid)>,
    pub(super) declared_name: Option<CardId>,
    /// `declare_name` is asking: Monster Cards only, or any.
    pub(super) declaring_name: Option<bool>,
    pub(super) declared_number: i32,
    /// In a GY because battle destroyed them (Helpoemer), and whether in
    /// Attack Position (Winged Sage Falcos).
    pub(super) died_in_battle: Vec<(Tracked, bool)>,
    /// Of those, the ones face-up at the start of the Damage Step they were
    /// destroyed in (Fox Fire).
    pub(super) died_face_up: Vec<Tracked>,
    /// Normal Summoned without the Tributes their Level needs (Mist
    /// Archfiend: `summoned_without_tributes`).
    pub(super) untributed_summons: Vec<Tracked>,
    /// (player, turn): they can't Normal Summon or Flip Summon in that turn,
    /// Normal Set and Special Summon still (Tour of Doom).
    pub(super) no_normal_flip: Vec<(PlayerId, u32)>,
    /// (monster, player, turn): destroyed in that player's first Standby
    /// Phase after that turn, no chain, if it is still on the field
    /// (Cybernetic Zone).
    pub(super) doomed: Vec<(Tracked, PlayerId, u32)>,
    /// (card, turn): the card that wasn't destroyed by a card effect that
    /// turn, once (The Seal of Orichalcos).
    pub(super) spared_once: Vec<(crate::pile::Uid, u32)>,
    /// (player, turn): they used an `extra_tribute_summon` (Legion the
    /// Fiend Jester) that turn.
    pub(super) extra_summoned: Vec<(PlayerId, u32)>,
    /// What the last Counter Trap that negated an opponent's activation
    /// negated: (its player, the Counter Trap, card types 1 Spell 2 Trap 4
    /// monster, claimed). Van'Dalgyon the Dark Dragon Lord.
    pub(super) counter_negated: Option<(PlayerId, Tracked, u8, bool)>,
    /// (player, turn): a Cybernetic Fusion Support of theirs not used yet.
    pub(super) fusion_support: Vec<(PlayerId, u32)>,
    /// The coins the effect of each chain link (by its place) tossed, this
    /// chain (Lucky Chance, Proton Blast).
    pub(super) coin_log: Vec<(usize, Vec<bool>)>,
    /// Lucky Chance's calls: (chain link, its player, Heads, the card).
    pub(super) lucky: Vec<(usize, PlayerId, bool, Tracked)>,
    /// The chain links whose coins are all Heads (Proton Blast).
    pub(super) all_heads: Vec<usize>,
    /// (player, turn): their Ms. Judge was used that turn.
    pub(super) judged: Vec<(PlayerId, u32)>,
    /// (card, turn): that Proton Blast was used that turn.
    pub(super) coin_aftermath: Vec<(crate::pile::Uid, u32)>,
    /// What `coin_heads()` and `judged_card()` read, as those effects
    /// resolve.
    pub(super) coin_heads: i32,
    pub(super) judged_card: Option<CardRef>,
    /// Ms. Judge and Proton Blast, face-up as the chain link (by its
    /// place) was activated: (link, the card).
    pub(super) judges: Vec<(usize, Tracked)>,
    pub(super) coin_watch: Vec<(usize, Tracked)>,
    /// The Winged Dragon of Ra: the chain its Normal Summon trigger starts
    /// takes no other card's effects.
    pub(super) own_chain: Option<Tracked>,
    /// Tiki Soul's question about monsters destroyed by battle: asked,
    /// and the answer.
    pub(super) tiki_asked: bool,
    pub(super) tiki_answer: Option<bool>,
    /// Lucky Chance cards whose effect was activated this chain.
    pub(super) lucky_used: Vec<crate::pile::Uid>,
    /// Of those, the ones flipped face-up at some time while on the field
    /// (Batteryman Micro-Cell).
    pub(super) died_flipped: Vec<Tracked>,
    /// Destroyed by battle, the Damage Step ending now.
    pub(super) dying: Vec<(CardRef, CardId)>,
    /// The monster last Tribute Summoned (Gravekeeper's Chief).
    pub(super) tribute_summoned: Option<Tracked>,
    /// The monster whose direct attack last dealt battle damage.
    pub(super) direct_hit: Option<Tracked>,
    /// Buster Ranchers whose ATK their monster has for this damage
    /// calculation.
    pub(super) calc_boosted: Vec<(Tracked, i32)>,
    /// The effects a card with more than one offers its player now (a Union
    /// Monster that is an Equip Card).
    pub(super) effect_choice: Option<(CardRef, Vec<usize>)>,
    /// Cards sent to the GY by one step are one batch (Coffin Seller).
    pub(super) batch: u32,
    pub(super) batches: Vec<(Tracked, u32)>,
    /// The cards one effect is destroying: none of them is destroyed
    /// instead of another.
    pub(super) destroying: Vec<CardRef>,
    /// The monsters face-up as a chain link targeted them (Spirit Reaper).
    pub(super) face_up_targets: Vec<(usize, Tracked)>,
    /// Links whose activation was negated.
    pub(super) unactivated: Vec<usize>,
    /// Each player's Normal Summons and Sets under each Narrow Pass.
    pub(super) narrow: Vec<(Tracked, [u8; 2])>,
    /// Gravekeeper's Chiefs seen face-up: a newcomer goes.
    pub(super) chiefs: Vec<Tracked>,
    /// The Type each player keeps under Rivalry of Warlords.
    pub(super) kept_type: [Option<String>; 2],
    /// This player is choosing it.
    pub(super) choosing_type: Option<PlayerId>,
    /// The Ritual Monster whose Tributes are being picked, and whether their
    /// Levels must be exactly its own (Contract with the Abyss).
    pub(super) ritual: Option<CardId>,
    /// A Tribute Summoned monster that left the field (as the card it
    /// became, one move on) and its Tributes (`FieldCard::tributed`):
    /// Guardian Tryce's `tribute_materials()`.
    pub(super) tribute_mats: Vec<(Tracked, Vec<(Option<Tracked>, i32)>)>,
    /// Monsters that must attack in that turn, if able (Amazoness
    /// Archers, Diffusion Wave-Motion).
    pub(super) must_attack: Vec<(Tracked, u32)>,
    /// A player's monsters must all attack in that turn's Battle Phase, and
    /// only that monster while it is on the field (Staunch Defender).
    pub(super) attack_only: Option<(PlayerId, Tracked, u32)>,
    /// Monsters that can attack each of the opponent's monsters once in
    /// that turn (Diffusion Wave-Motion).
    pub(super) attack_all_turn: Vec<(Tracked, u32)>,
    /// The only monster of its controller's that can attack in that turn
    /// (Diffusion Wave-Motion): (the player, the monster, the turn).
    pub(super) only_attacker: Vec<(PlayerId, Tracked, u32)>,
    /// Monsters whose battles in that turn negate the monsters they
    /// destroy, and keep their effects from activating (Diffusion
    /// Wave-Motion).
    pub(super) negating_attacker: Vec<(Tracked, u32)>,
    /// Banished monsters that go back to the field (`returns.rs`).
    pub(super) kept: Vec<super::returns::Kept>,
    /// Monsters that go back to the Extra Deck in that turn's End Phase
    /// (Magical Scientist).
    pub(super) to_extra_at_end: Vec<(Tracked, u32)>,
    /// Monsters that can't attack directly while they stay (Magical
    /// Scientist's).
    pub(super) no_direct: Vec<Tracked>,
    /// The card whose effect is resolving (Exodia Necross: a Spell's or
    /// Trap's).
    pub(super) effect_card: Option<CardId>,
    /// Original ATK set till the end of that turn (Amazoness Spellcaster).
    pub(super) turn_base_atk: Vec<(Tracked, u32, i32)>,
    /// DEF set till the end of that turn (Unity).
    pub(super) turn_def: Vec<(Tracked, u32, i32)>,
    /// A monster's original DEF as an effect made it for a turn (Curse of
    /// Anubis, Thousand Energy).
    pub(super) turn_base_def: Vec<(Tracked, u32, i32)>,
    /// Cards that can't be activated in that turn (Fairy of the Spring's
    /// Equip Spell).
    pub(super) no_activation: Vec<(Tracked, u32)>,
    /// From the start of a Damage Step to its damage calculation (Cat's
    /// Ear Tribe).
    pub(super) in_damage_step: bool,
    /// Cards made that many Levels lower in that turn, in the hand and once
    /// Summoned (Cost Down).
    pub(super) level_down: Vec<(crate::pile::Uid, u32, i32)>,
    /// Cards whose Level is a number for the turn (Level Conversion Lab):
    /// (the card, the turn, its Level).
    pub(super) level_set: Vec<(crate::pile::Uid, u32, u8)>,
    /// Cards leaving their owner's hand by an effect of the opponent's, on
    /// their way to the GY (Despair from the Dark).
    pub(super) opp_from_hand: Vec<CardId>,
    /// Cards taken out of a hand and not yet put anywhere (Night Assailant:
    /// sent from the hand to the GY).
    pub(super) from_hand: Vec<crate::pile::Uid>,
    pub(super) ritual_exact: bool,
    /// Cards one event happened to at once (banished, destroyed or drawn
    /// together), by the first of them: `$event.cards`.
    pub(super) groups: Vec<(u32, EventKind, PlayerId, Vec<Tracked>)>,
    /// What set off the link resolving now.
    pub(super) resolving_event: Option<Tracked>,
    /// Cards banished, and when (D.D. Scout Plane).
    pub(super) banished_turn: Vec<(Tracked, u32)>,
    /// Who used an effect this turn, and who may use no other, with the
    /// card whose oath it is (Chaos Emperor Dragon).
    pub(super) activated: Vec<(PlayerId, u32)>,
    pub(super) no_activations: Vec<(PlayerId, u32, CardId)>,
    /// No monster effects (Judgment of the Pharaoh).
    pub(super) no_monster_effects: Vec<(PlayerId, u32)>,
    /// No Spell/Trap Cards or effects of theirs activated (Sasuke Samurai
    /// #2), or none Set, or those on their field negated (Judgment of the
    /// Pharaoh).
    pub(super) no_spell_trap_use: Vec<(PlayerId, u32)>,
    pub(super) no_spell_trap_sets: Vec<(PlayerId, u32)>,
    /// No Trap Cards activated by them this turn (Forced Ceasefire), and
    /// the Traps on their field negated (Triangle Ecstasy Spark).
    pub(super) no_trap_cards: Vec<(PlayerId, u32)>,
    /// They can't declare an attack in that turn (Teva).
    pub(super) no_attacks: Vec<(PlayerId, u32)>,
    /// Their effect damage is none this turn (Pikeru's Circle of Enchantment).
    pub(super) no_effect_damage: Vec<(PlayerId, u32)>,
    /// Cards that can't be activated while the second, a face-up card, stays
    /// on the field (Xing Zhen Hu).
    pub(super) locked_activation: Vec<(Tracked, Tracked)>,
    /// The Rare Metalmorphs that negated a Spell effect already.
    pub(super) first_negated: Vec<Tracked>,
    /// A player's monsters of a name have this ATK in a turn (Mokey Mokey
    /// Smackdown).
    pub(super) name_atk: Vec<(PlayerId, String, u32, i32)>,
    pub(super) negated_traps: Vec<(PlayerId, u32)>,
    /// The monster Normal Summoned last, if it holds `no_traps_on_normal_summon`:
    /// no Trap Card is activated in answer to that summon (Eagle Eye).
    pub(super) summon_trap_lock: Option<(CardRef, Tracked)>,
    /// That is a sigil's doing: it holds whatever becomes of the monster
    /// (Tactical Espionage).
    pub(super) sigil_trap_lock: bool,
    /// `spell_trap_immune` is being worked out: what it reads (a monster's
    /// name, which being negated can change) doesn't ask it again.
    pub(super) asking_immune: std::cell::Cell<bool>,
    pub(super) negated_spell_traps: Vec<(PlayerId, u32)>,
    /// Their monsters' effects negated (Judgment of the Pharaoh, as EDOPro
    /// has it: rule `judgment-of-the-pharaoh`).
    pub(super) negated_monsters: Vec<(PlayerId, u32)>,
    /// Names a player can't activate cards of any more (Cursed Seal of the
    /// Forbidden Spell).
    pub(super) forbidden_names: Vec<(PlayerId, String)>,
    /// Monsters that can't be Tributed (Archfiend's Roar), or can't attack
    /// (Silent Doom), while they stay as they are.
    pub(super) no_tribute: Vec<Tracked>,
    pub(super) no_attack: Vec<Tracked>,
    /// Monsters that can't be Tributed in that turn (Mind Control).
    pub(super) no_tribute_turn: Vec<(Tracked, u32)>,
    /// Monsters that gave up attacking to use their effect (Chaos
    /// Sorcerer): lifted if its activation is negated.
    pub(super) attack_oaths: Vec<(Tracked, u32)>,
    /// What a direct attack by them does this turn (Dark Scorpion
    /// Combination).
    pub(super) direct_damage: Vec<(Tracked, i32, u32)>,
    /// Who may have a die rolled again this turn (Dice Re-Roll).
    pub(super) dice_redo: Vec<(PlayerId, u32)>,
    /// Final Countdowns: whose, the card, and the turns passed.
    pub(super) countdowns: Vec<Countdown>,
    /// The normal draw is being done.
    pub(super) normal_draw: bool,
    /// Tokens destroyed with another monster (Cloning).
    pub(super) along_with: Vec<(Tracked, Tracked)>,
    /// Whose Spell Card each card last got a counter for (Tower of Babel).
    pub(super) counted_for: Vec<(Tracked, PlayerId)>,
    /// The monster attacked in the damage calculation just done.
    pub(super) defended: Option<Tracked>,
    /// The original ATK of the monsters Tributed for a Tribute Summon, by
    /// the monster summoned (Great Maju Garzett), till it leaves the field
    /// or is turned face-down.
    pub(super) tributed_atk: Vec<(Tracked, Vec<i32>)>,
    /// The ATK the monsters Tributed for a Tribute Summon had by `grow`, by
    /// the monster Summoned (Beanstalk).
    pub(super) tributed_growth: Vec<(crate::pile::Uid, Vec<(CardId, i32)>)>,
    /// That of the monsters just Tributed, till the monster is placed.
    pub(super) growth_paid: Vec<(CardId, i32)>,
    /// Which cards' effects already answered what happened at once.
    pub(super) answered: Vec<(Tracked, usize, u32)>,
    /// `picking` is the cards over Spatial Collapse's limit.
    pub(super) choosing_excess: bool,
    /// Coins or dice a player is asked about, and the card that lets them
    /// have dice rolled again.
    pub(super) rolling: Option<super::luck::Rolling>,
    pub(super) redo_card: CardId,
    /// Dora of Fate: who, the Level selected, the turn it applies in, the
    /// card.
    pub(super) dora: Vec<(PlayerId, i32, u32, CardId)>,
    /// Level 2 or lower Normal Monsters destroyed by battle: their
    /// controller and the turn (Human-Wave Tactics).
    pub(super) low_losses: Vec<(PlayerId, u32)>,
    /// The "Archfiend" dice already rolled for the link resolving.
    pub(super) archfiend_rolls: usize,
    /// Cards leaving the field that are banished wherever they go (Dark
    /// Magician of Chaos).
    pub(super) banish_leaving: Vec<Uid>,
    /// Monsters whose Summon was negated: they never were on the field.
    pub(super) unsummoned: Vec<Tracked>,
    /// Cards properly summoned once, taken from where they were now, and
    /// those of them that are banished (Dimension Fusion).
    pub(super) taken_proper: Vec<Uid>,
    pub(super) banished_proper: Vec<Uid>,
    /// The monsters destroyed on the field this turn, as they were.
    pub(super) fell: Vec<Fell>,
    /// How many cards of the last discard went to a GY, not elsewhere
    /// (Beckoning Light).
    pub(super) discarded_to_grave: u32,
    /// The declarations made so far (`FieldCard::declared_at`).
    pub(super) declares: u32,
    /// The monsters that declared an attack this turn, by name, and their
    /// controller then (Burst Stream of Destruction).
    pub(super) attacked: Vec<(PlayerId, String)>,
    /// The battle whose damage was last calculated.
    pub(super) fought: Option<Fought>,
    /// The Levels of the monsters that just battled, by whose they are, from
    /// damage calculation until the Damage Step is over (`battle_levels`).
    pub(super) fought_levels: Option<[u8; 2]>,
    /// Who can't activate Spell Cards, and the last turn of it (Sonic
    /// Jammer).
    pub(super) no_spells: Vec<(PlayerId, u32)>,
    /// The End Phase effects that had their chance this turn.
    pub(super) end_seen: Vec<(Tracked, usize)>,
    /// The attack is a direct one only by a `can_attack_directly(...)`.
    pub(super) direct_by_rule: bool,
    /// The attacker whose attack used a `can_attack_directly(...)` with a
    /// `limit:`.
    pub(super) direct_by_limit: Option<Tracked>,
    /// The card of the link last resolved, wherever it is now.
    pub(super) resolving: Option<Uid>,
    /// The monsters a player's monsters must attack if they attack in that
    /// turn, while each stays on the field (Taunt): (the attacking
    /// player, the monster, the turn).
    pub(super) taunts: Vec<(PlayerId, Tracked, u32)>,
    /// A player's monsters' attacks become direct attacks in that turn
    /// (Absolute End).
    pub(super) direct_attacks: Vec<(PlayerId, u32)>,
    /// A player takes no damage from the opponent's cards in that turn
    /// (Hallowed Life Barrier).
    pub(super) no_opponent_damage: Vec<(PlayerId, u32)>,
    /// The effects of Defense Position monsters are negated in that turn
    /// (Gorgon's Eye).
    pub(super) defense_negated: Option<u32>,
    /// The monster that can attack again in a row: the turn, and the
    /// battle it won (the next attack declared, by any monster, ends it)
    /// (Element Dragon).
    pub(super) chain_attack: Option<(Tracked, u32, u32)>,
    /// The cards whose activations resolved, in order (Enervating Mist and
    /// Infinite Cards: the last applies).
    pub(super) resolved_order: Vec<Uid>,
    /// The links whose draws send the cards from the Deck to the GY
    /// instead (Muko).
    pub(super) draws_milled: Vec<usize>,
    /// Cards drawn by card effects while a Greed was face-up: (that card,
    /// the player, the turn, how many).
    pub(super) effect_draws: Vec<(Uid, PlayerId, u32, u32)>,
}

/// What happened to the cards of one of [`Lasting::groups`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EventKind {
    Banished,
    Destroyed,
    Drawn,
}

/// A Final Countdown under way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Countdown {
    pub(super) player: PlayerId,
    /// The card, in the GY as a rule (Pyro Clock of Destiny finds it).
    pub(super) uid: crate::pile::Uid,
    pub(super) turns: u32,
    /// The turn at whose end its player wins: the 20th (Time Limit,
    /// amplified: the 15th).
    pub(super) of: u32,
}

impl Lasting {
    /// A new turn, `turn`: what held for the last one is over.
    pub(super) fn new_turn(&mut self, turn: u32) {
        self.groups.clear();
        self.activated.clear();
        self.no_activations.clear();
        self.attack_oaths.clear();
        for l in [&mut self.no_monster_effects, &mut self.no_spell_trap_use, &mut self.no_spell_trap_sets, &mut self.negated_spell_traps, &mut self.no_trap_cards, &mut self.no_attacks, &mut self.no_effect_damage, &mut self.negated_traps, &mut self.negated_monsters, &mut self.dice_redo] {
            l.retain(|&(_, t)| t >= turn);
        }
        self.banished_turn.clear();
        self.direct_damage.clear();
        self.name_atk.retain(|e| e.2 >= turn);
    }
}

impl Duel {
    /// The monster at `r` must attack now, if able (rule `must-attack`).
    pub(super) fn must_attack(&self, r: CardRef) -> bool {
        let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) else { return false };
        self.lasting.must_attack.contains(&(t, self.turn))
            || self.lasting.attack_only.is_some_and(|(p, _, turn)| p == r.player && turn == self.turn && self.field_card(r).is_some_and(|f| f.position.is_face_up()))
    }

    /// The turn player has a monster that must attack and can: the Battle
    /// Phase can't end yet.
    pub(super) fn forced_attack_pending(&self) -> bool {
        let tp = self.turn_player;
        (0..MONSTER_ZONES).any(|z| {
            let r = CardRef::monster(tp, z);
            self.must_attack(r) && self.has_attacks_left(r) && self.may_attack(r) && !self.attack_targets(z).is_empty()
        })
    }

    /// The monster at `r` can attack each of the opponent's monsters once
    /// this turn (Asura Priest's rule, or Diffusion Wave-Motion's).
    pub(super) fn attacks_all(&self, r: CardRef) -> bool {
        self.rule_on(rule::ATTACK_ALL, r) || self.tracked(r).is_some_and(|t| self.lasting.attack_all_turn.contains(&(t, self.turn)))
    }

    /// Another monster of its controller's is the only one that can attack
    /// this turn (Diffusion Wave-Motion).
    pub(super) fn not_the_only_attacker(&self, r: CardRef) -> bool {
        let t = self.tracked(r);
        self.lasting.only_attacker.iter().any(|&(p, only, turn)| p == r.player && turn == self.turn && Some(only) != t)
    }

    /// The monsters Taunt keeps the turn player's attacks to, while each is
    /// still on the opponent's field.
    pub(super) fn taunted_targets(&self) -> Vec<usize> {
        let p = self.turn_player;
        self.lasting
            .taunts
            .iter()
            .filter(|&&(q, _, turn)| q == p && turn == self.turn)
            .filter_map(|&(_, t, _)| self.find(t))
            .filter(|r| r.loc == Location::Monster && r.player != p)
            .map(|r| r.idx)
            .collect()
    }

    /// Absolute End: the turn player's attacks become direct attacks.
    pub(super) fn attacks_direct_now(&self) -> bool {
        self.lasting.direct_attacks.contains(&(self.turn_player, self.turn))
    }

    /// The attack under way becomes a direct attack (Toon Defense, Absolute
    /// End).
    pub(super) fn make_attack_direct(&mut self, ev: &mut Vec<Event>) {
        let Some((a, now)) = self.attacking() else { return };
        if now == AttackTarget::Direct {
            return;
        }
        if let Some(at) = self.attack.as_mut() {
            at.1 = AttackTarget::Direct;
        }
        for t in self.todo.iter_mut().chain(self.spawned.iter_mut()) {
            if let Todo::DamageStart { attacker, target, defender, .. } = t
                && *attacker == a.idx
            {
                *target = AttackTarget::Direct;
                *defender = None;
            }
        }
        self.attack_field = self.opponent_monsters();
        ev.push(Event::AttackChanged { player: a.player, attacker: a.idx, target: AttackTarget::Direct, own: false });
    }

    /// `p` takes no damage from the opponent's cards now (Hallowed Life
    /// Barrier).
    pub(super) fn opponent_damage_spared(&self, p: PlayerId) -> bool {
        self.lasting.no_opponent_damage.contains(&(p, self.turn))
    }

    /// The monster at `r` can attack again in a row now (Element Dragon).
    pub(super) fn chain_attack_ready(&self, r: CardRef) -> bool {
        self.lasting.chain_attack.is_some_and(|(t, turn, battle)| turn == self.turn && battle == self.battles && self.tracked(r) == Some(t))
    }

    /// Monsters that became face-up on the field since the last look:
    /// their `becomes_face_up(this)` effects apply, with no chain (Ojama
    /// King's zones). A face-down one's chance comes again.
    pub(super) fn became_face_up(&mut self) {
        for p in 0..2 {
            for z in 0..MONSTER_ZONES {
                let r = CardRef::monster(p, z);
                let Some(f) = self.field_card(r) else { continue };
                let (face_up, seen, card) = (f.position.is_face_up(), f.faced_up, f.card);
                if face_up == seen {
                    continue;
                }
                if let Some(f) = self.field_card_mut(r) {
                    f.faced_up = face_up;
                    if !face_up {
                        f.locks.clear();
                    }
                }
                if !face_up || self.negated_at(r) {
                    continue;
                }
                let Some(effect) = self.card(card).and_then(|c| c.effects.iter().position(|e| e.trigger == Trigger::BecomesFaceUp)) else { continue };
                let is = self.tracked(r);
                self.spawned.push(Todo::Unchained(Pending { player: p, source: r, card, trigger: Trigger::BecomesFaceUp, trigger_card: None, is, trigger_id: None, effect, news: News::default(), order: 0 }));
            }
        }
    }

    /// Staunch Defender's monster, while it is on the field: the only
    /// attack target the turn player's monsters have.
    pub(super) fn attack_only_target(&self) -> Option<usize> {
        let (p, t, turn) = self.lasting.attack_only?;
        if p != self.turn_player || turn != self.turn {
            return None;
        }
        self.find(t).filter(|r| r.loc == Location::Monster && r.player != p).map(|r| r.idx)
    }
}

/// A monster destroyed on the field, as it was there (Balloon Lizard, Atomic
/// Firefly, Backfire).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Fell {
    pub(super) uid: Uid,
    pub(super) turn: u32,
    /// Destroyed with the others of this batch.
    pub(super) batch: u32,
    pub(super) controller: PlayerId,
    pub(super) face_up: bool,
    pub(super) counters: u32,
    /// Whose card destroyed it: the effect's, or the monster it battled.
    pub(super) by: Option<PlayerId>,
    /// The attack that destroyed it found it face-down.
    pub(super) flipped: bool,
    /// The card whose effect Special Summoned it (Dark Mimic LV3).
    pub(super) summoned_by: Option<CardId>,
}

/// A battle between two monsters, as its damage was calculated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Fought {
    pub(super) defender: Uid,
    pub(super) in_defense: bool,
    pub(super) atk: i32,
    pub(super) def: i32,
}

impl Duel {
    /// Whether some `this_turn(...)` rule of `kind` holds for the monster at
    /// `r` now.
    pub(super) fn turn_rule(&self, kind: u16, r: CardRef) -> bool {
        !self.unaffected(r) && self.lasting.rules.iter().any(|t| {
            t.kind == kind && t.turn == self.turn && !self.spell_trap_immune(r, t.player, t.card) && t.only.as_ref().is_none_or(|v| self.tracked(r).is_some_and(|x| v.contains(&x))) && self.turn_pred(t.player, t.card, t.pred, r)
        })
    }

    /// `p`'s GY is under Necrovalley: nothing in it is banished or moved,
    /// unless a card of theirs leaves it unaffected (Gravekeeper's Chief).
    pub(super) fn grave_locked(&self, p: PlayerId) -> bool {
        !self.live_rules(rule::GRAVEYARD_LOCKED).is_empty() && !self.live_rules(rule::GRAVEYARD_UNAFFECTED).iter().any(|&(at, _)| at.player == p)
    }

    /// The most monsters `p` can have by placing one (Kaiser Colosseum).
    fn monster_limit(&self, p: PlayerId) -> Option<usize> {
        let theirs = self.players[opponent(p)].monsters.iter().flatten().count();
        (theirs > 0 && self.live_rules(rule::OPPONENT_MONSTER_LIMIT).iter().any(|&(at, _)| at.player == opponent(p))).then_some(theirs)
    }

    /// `p` could place a monster once `freed` of their monsters are gone:
    /// a zone for it, and no more than Kaiser Colosseum lets them have.
    pub(super) fn has_room(&self, p: PlayerId, freed: usize) -> bool {
        let have = self.players[p].monsters.iter().flatten().count().saturating_sub(freed);
        (freed > 0 || self.players[p].free_monster_zone().is_some()) && self.monster_limit(p).is_none_or(|n| have < n) && self.field_room(p).saturating_add(freed) > 0
    }

    /// `p` can't place the monster `id` on their field (face-up or not),
    /// once the cards at `freed` are gone: Kaiser Colosseum, a second
    /// Gravekeeper's Chief, another Type under Rivalry of Warlords.
    pub(super) fn cannot_place(&self, p: PlayerId, id: CardId, face_up: bool, freed: &[CardRef]) -> bool {
        let races = self.races_in(p, Location::Monster, id);
        self.cannot_place_as(p, id, &races, face_up, freed)
    }

    /// [`Self::cannot_place`] of a monster with these Types.
    pub(super) fn cannot_place_as(&self, p: PlayerId, id: CardId, races: &[String], face_up: bool, freed: &[CardRef]) -> bool {
        let mine = |r: &&CardRef| r.player == p && r.loc == Location::Monster;
        if let Some(limit) = self.monster_limit(p)
            && self.players[p].monsters.iter().flatten().count().saturating_sub(freed.iter().filter(mine).count()) >= limit
        {
            return true;
        }
        // Spatial Collapse.
        if self.field_room(p).saturating_add(freed.iter().filter(|r| r.player == p && is_field(r.loc)).count()) == 0 {
            return true;
        }
        face_up && self.cannot_be_face_up(p, id, races, freed)
    }

    /// `p` can't have the monster `id` face-up, with these Types, besides
    /// their face-up monsters but those at `freed`: a second Gravekeeper's
    /// Chief, or another Type under Rivalry of Warlords. For a Flip Summon
    /// too, which Kaiser Colosseum allows.
    pub(super) fn cannot_be_face_up(&self, p: PlayerId, id: CardId, races: &[String], freed: &[CardRef]) -> bool {
        let up: Vec<CardRef> = (0..MONSTER_ZONES)
            .map(|z| CardRef::monster(p, z))
            .filter(|r| !freed.contains(r) && self.field_card(*r).is_some_and(|f| f.position.is_face_up()))
            .collect();
        if self.has_rule(id, rule::CONTROL_ONLY_ONE) && up.iter().any(|&r| self.card_at(r).is_some_and(|c| self.name_key(c) == self.name_key(id)) && !self.negated_at(r)) {
            return true;
        }
        // Prohibited by a Type of theirs still there.
        !self.live_rules(rule::ONE_TYPE_EACH).is_empty() && up.iter().any(|&r| !self.races_of(r).iter().any(|t| races.iter().any(|x| x.eq_ignore_ascii_case(t))))
    }

    /// The card `id` has a rule of `kind`.
    pub(super) fn has_rule(&self, id: CardId, kind: u16) -> bool {
        self.card(id).is_some_and(|c| c.effects.iter().flat_map(|e| &e.continuous).any(|c| matches!(c, Continuous::Rule { kind: k, .. } if *k == kind)))
    }

    /// `p` can't Normal Summon or Set now: this turn (Lava Golem, Non
    /// Aggression Area), or they used up a Narrow Pass's two.
    pub(super) fn normal_summons_banned(&self, p: PlayerId) -> bool {
        self.lasting.no_normal.contains(&(p, self.turn))
            || self.lasting.no_summons.contains(&(p, self.turn))
            || self.live_rules(rule::TWO_NORMAL_SUMMONS).iter().any(|&(at, _)| {
                self.tracked(at).is_some_and(|t| self.lasting.narrow.iter().any(|(n, used)| *n == t && used[p] >= 2))
            })
    }

    /// `p` Normal Summoned or Set a monster.
    pub(super) fn note_normal_summon(&mut self, p: PlayerId) {
        self.lasting.normal_summons.retain(|&(_, t)| t == self.turn);
        self.lasting.normal_summons.push((p, self.turn));
        for (at, _) in self.live_rules(rule::TWO_NORMAL_SUMMONS) {
            let Some(t) = self.tracked(at) else { continue };
            match self.lasting.narrow.iter_mut().find(|(n, _)| *n == t) {
                Some((_, used)) => used[p] = used[p].saturating_add(1),
                None => {
                    let mut used = [0; 2];
                    used[p] = 1;
                    self.lasting.narrow.push((t, used));
                }
            }
        }
    }

    /// The face-up cards that make every monster a declared Type (DNA
    /// Surgery).
    pub(super) fn race_declarers(&self) -> Vec<Tracked> {
        self.players
            .iter()
            .flat_map(|p| p.spell_traps.iter().flatten())
            .filter(|f| {
                f.position.is_face_up() && !self.unresolved_card(f) && f.declared.is_some() && self.card(f.card).is_some_and(|c| c.effects.iter().flat_map(|e| &e.continuous).any(|c| *c == Continuous::RaceDeclared))
            })
            .map(FieldCard::tracked)
            .collect()
    }

    /// The Type `p`'s face-up monsters are this turn (D. Tribe), unless a
    /// DNA Surgery came after it.
    pub(super) fn turn_race(&self, p: PlayerId) -> Option<usize> {
        let r = self.lasting.races.iter().rev().find(|r| r.player == p && r.turn == self.turn)?;
        (self.race_declarers().iter().all(|t| r.seen.contains(t))).then_some(r.race)
    }

    /// Who takes the effect damage the link at `link` deals `p`: `None`,
    /// nobody (Trap of Board Eraser).
    pub(super) fn damage_to(&self, p: PlayerId, link: Option<usize>) -> Option<PlayerId> {
        match self.lasting.diverted.iter().find(|&&(l, q, _)| Some(l) == link && q == p) {
            Some(&(_, _, true)) => Some(opponent(p)),
            Some(_) => None,
            None => Some(p),
        }
    }

    /// `p` took effect damage: the face-up cards that answer it (Dark Room
    /// of Nightmare), but not from a card of their own name.
    pub(super) fn effect_damage_taken(&mut self, p: PlayerId, n: i32) {
        self.sigils_hear(crate::script::op::event::EFFECT_DAMAGE, p, u16::from(self.effect_player == Some(opponent(p))) | u16::from(!self.damage_echo_resolving()) << 1, None, News::amount(n));
        if self.effect_player == Some(opponent(p)) {
            self.sigils_hear(crate::script::op::event::INFLICTED_DAMAGE, opponent(p), 0, None, News::amount(n));
        }
        // Dark Room of Nightmare and Damage Echo would answer each other
        // forever (rule `damage-echo-and-scorched-hourglass`).
        if self.damage_echo_resolving() {
            return;
        }
        let by = self.lasting.damage_by.map(|id| self.name_key(id));
        for (at, id, whose) in self.watchers(Trigger::EffectDamage) {
            if whose.contains(&p) && by.as_ref() != Some(&self.name_key(id)) {
                self.spawn_trigger(at, id, Trigger::EffectDamage, None);
            }
        }
    }

    /// Curses of Darkness: the player of a Spell Card, resolved now, takes
    /// their damage, with no chain, from each that was face-up as it was
    /// activated and still is (not if its activation was negated).
    pub(super) fn spell_curses(&mut self, link: &Link, ev: &mut Vec<Event>) {
        if link.curses.is_empty() || self.lasting.unactivated.contains(&self.chain.len()) {
            return;
        }
        for (_, at, c) in self.continuous() {
            if let Continuous::SpellActivationDamage { n } | Continuous::TrapActivationDamage { n } = c
                && self.tracked(at).is_some_and(|t| link.curses.contains(&t))
            {
                self.lasting.damage_by = self.card_at(at);
                self.applied_damage(Some(at), at.player, link.player, n, ev);
                self.lasting.damage_by = None;
            }
        }
    }

    /// The face-up cards that will damage the player of a Spell Card
    /// activated now.
    pub(super) fn curses(&self, kind: CardKind) -> Vec<Tracked> {
        self.continuous()
            .into_iter()
            .filter(|(_, _, c)| match c {
                Continuous::SpellActivationDamage { .. } => kind == CardKind::Spell,
                Continuous::TrapActivationDamage { .. } => kind == CardKind::Trap,
                _ => false,
            })
            .filter_map(|(_, at, _)| self.tracked(at))
            .collect()
    }

    /// The monster at `r` battled a monster that holds it (The Unhappy
    /// Girl, still in face-up Attack Position): it can't attack or change
    /// its position.
    pub(super) fn pinned(&self, r: CardRef) -> bool {
        let Some(t) = self.tracked(r).filter(|_| r.loc == Location::Monster) else { return false };
        (0..2)
            .flat_map(|p| (0..MONSTER_ZONES).map(move |z| CardRef::monster(p, z)))
            .any(|g| self.field_card(g).is_some_and(|f| f.position == Position::FaceUpAttack && f.pinned.contains(&t)) && !self.negated_at(g))
    }

    /// Dora of Fate: a Normal Summon, in the turn after it was used, of a
    /// monster 1 Level lower than the one selected: damage, once.
    pub(super) fn dora_summoned(&mut self, group: &[(CardRef, CardId)], kind: SummonKind, ev: &mut Vec<Event>) {
        let turn = self.turn;
        self.lasting.dora.retain(|&(_, _, t, _)| t >= turn);
        if kind != SummonKind::Normal || self.lasting.dora.is_empty() {
            return;
        }
        for &(r, _) in group {
            let level = self.level_of(r) as i32;
            if let Some(k) = self.lasting.dora.iter().position(|&(p, l, t, _)| p == r.player && t == turn && l - 1 == level) {
                let (p, l, _, card) = self.lasting.dora.remove(k);
                self.lasting.damage_by = Some(card);
                self.applied_damage(self.seen_at(None, card, p), p, opponent(p), l * 500, ev);
                self.lasting.damage_by = None;
            }
        }
    }

    /// Protector of the Sanctuary: `p` can't draw now, outside the Draw
    /// Phase, while the opponent controls one.
    pub(super) fn draw_barred(&self, p: PlayerId) -> bool {
        // Penalty Game!: their next Draw Phase.
        if self.phase == Phase::Draw && self.turn_player == p && self.draw_locks[p].is_some_and(|t| t < self.turn) {
            return true;
        }
        // Ashen Droll, amplified: the normal draw only.
        if self.only_normal_draws(p) && !self.lasting.normal_draw {
            return true;
        }
        self.phase != Phase::Draw && self.live_rules(rule::OPPONENT_DRAWS_IN_DRAW_PHASE).iter().any(|&(at, _)| at.player != p)
    }

    /// Spell Economics: `p` pays no LP to activate the Spell Card `id`.
    pub(super) fn spell_economics_for(&self, p: PlayerId, id: CardId) -> bool {
        self.card(id).is_some_and(|c| c.kind == CardKind::Spell) && self.live_rules(rule::SPELL_ECONOMICS).iter().any(|&(at, _)| at.player == p)
    }

    /// The monster at `r` was flipped face-up: each face-up card with
    /// `pins_flipped_monsters` on the field holds it (Judgment of the Desert).
    /// The sigils that answer a flip trigger too.
    pub(super) fn mark_flipped(&mut self, r: CardRef) {
        self.sigils_hear(crate::script::op::event::TURNED_FACE_UP, r.player, 0, Some(r), super::sigils::News::default());
        if r.loc != Location::Monster || self.rules(rule::PINS_FLIPPED).is_empty() {
            return;
        }
        let holders: Vec<Tracked> = self.live_rules(rule::PINS_FLIPPED).into_iter().filter(|&(at, _)| !self.unresolved(at)).filter_map(|(at, _)| self.tracked(at)).collect();
        if let Some(m) = self.field_card_mut(r) {
            for t in holders {
                if !m.desert.contains(&t) {
                    m.desert.push(t);
                }
            }
        }
    }

    /// The face-up monster at `r` was flipped face-up under a card of
    /// `pins_flipped_monsters` that is still on the field: its controller
    /// can't change its position (Judgment of the Desert).
    pub(super) fn desert_pinned(&self, r: CardRef) -> bool {
        let Some(m) = self.field_card(r).filter(|m| r.loc == Location::Monster && m.position.is_face_up() && !m.desert.is_empty()) else { return false };
        self.live_rules(rule::PINS_FLIPPED).into_iter().any(|(at, _)| self.tracked(at).is_some_and(|t| m.desert.contains(&t)))
    }

    /// Control of the monster at `r` can't switch now (Mataza the Zapper).
    pub(super) fn control_locked(&self, r: CardRef) -> bool {
        self.rule_on(rule::CONTROL_LOCKED, r)
    }

    /// What `check_state` keeps true for the cards of this file.
    pub(super) fn check_lasting(&mut self, ev: &mut Vec<Event>) {
        for p in 0..2 {
            for m in self.players[p].monsters.iter_mut().flatten() {
                if m.position != Position::FaceUpAttack && !m.pinned.is_empty() {
                    m.pinned.clear();
                }
                if !m.position.is_face_up() && !m.desert.is_empty() {
                    m.desert.clear();
                }
            }
        }
        // Snatch Steal on a Gora Turtle of Illusion that no longer negates
        // it: it takes control now.
        for p in 0..2 {
            for z in 0..SPELL_TRAP_ZONES {
                let at = CardRef::spell_trap(p, z);
                if !self.field_card(at).is_some_and(|f| f.position.is_face_up() && f.tie.control) {
                    continue;
                }
                let Some(m) = self.equipped_monster(at).filter(|m| m.loc == Location::Monster && m.player != p) else { continue };
                if self.guards_from_targeting(m) && !self.negated_at(at) {
                    self.move_control(m, p, None, ev);
                }
            }
        }
    }

    /// The monster at `r` has a `negate_opponents_targeting(...)`, negated
    /// or not (Gora Turtle of Illusion).
    pub(super) fn guards_from_targeting(&self, r: CardRef) -> bool {
        self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.continuous().any(|c| matches!(c, Continuous::Rule { kind: rule::NEGATE_OPPONENTS_TARGETING, .. })))
    }

    /// Xing Zhen Hu: the card at `r` was selected by one that is still face-up
    /// on the field.
    pub(super) fn activation_locked(&self, r: CardRef) -> bool {
        let Some(t) = self.tracked(r) else { return false };
        self.lasting.locked_activation.iter().any(|&(locked, by)| locked == t && self.find(by).is_some_and(|b| self.field_card(b).is_some_and(|f| f.position.is_face_up()) && !self.negated_at(b)))
    }

    /// `p` can't activate a Trap Card now (not the effect of a face-up one):
    /// Forced Ceasefire's turn, or the answer to a summon Eagle Eye made.
    pub(super) fn traps_locked(&self, p: PlayerId, cause: Option<WindowCause>) -> bool {
        if self.lasting.no_trap_cards.contains(&(p, self.turn)) {
            return true;
        }
        let Some((r, is)) = self.lasting.summon_trap_lock else { return false };
        let at = match cause {
            Some(WindowCause::Summon(r)) => Some(r),
            Some(WindowCause::Chain) => match self.chain_cause {
                Some(WindowCause::Summon(r)) => Some(r),
                _ => None,
            },
            _ => None,
        };
        at == Some(r) && (self.lasting.sigil_trap_lock || self.tracked(r) == Some(is) && self.own_rule(r, rule::NO_TRAPS_ON_SUMMON))
    }

    /// `p` can't activate a Spell or Trap at `r` for the opponent's
    /// `opponent_cannot_activate(<filter>)` (Invader of Darkness), or a
    /// Spell Card at all (Sonic Jammer).
    pub(super) fn activation_banned_for(&self, p: PlayerId, r: CardRef, spell: bool) -> bool {
        spell && self.lasting.no_spells.iter().any(|&(q, until)| q == p && self.turn <= until)
            || self.activation_locked(r)
            || self.name_locked(p, r)
            || self.live_rules(rule::OPPONENT_NO_ACTIVATION).into_iter().any(|(at, pred)| at.player != p && self.script_pred_on(at, pred, r))
    }

    /// The effects a monster in a Monster Zone (or a sigil) offers its player as they
    /// act freely, when it has more than one to start by hand: those with a
    /// way to use them (Orca Mega-Fortress of Darkness). `None`: it has not.
    pub(super) fn ignition_choice(&self, source: CardRef, id: CardId) -> Option<Vec<usize>> {
        let ignition = |e: &EffectDecl| e.trigger == Trigger::Ignition && !e.from_union;
        if !matches!(source.loc, Location::Monster | Location::SpellTrap | Location::FieldZone | Location::Sigil) || self.window.is_some() || !self.chain.is_empty() || self.card(id)?.effects.iter().filter(|e| ignition(e)).count() < 2 {
            return None;
        }
        let usable = self.union_effects(source, id);
        let effects = &self.card(id)?.effects;
        Some(usable.into_iter().filter(|&i| ignition(&effects[i]) && !self.target_options(&effects[i], source.player, source, None).is_empty()).collect())
    }

    /// The End Phase effects of cards that came where they work during this
    /// End Phase (Manticore of Darkness discarded for the hand size limit,
    /// a monster Summoned in it): they start now. Whether any did.
    pub(super) fn late_end_effects(&mut self) -> bool {
        if self.phase != Phase::End {
            return false;
        }
        let before = self.spawned.len();
        self.phase_triggers(self.turn_player, Trigger::EndPhase);
        self.spawned.len() > before
    }

    /// A monster went to `owner`'s GY: the face-up cards that answer it
    /// (Coffin Seller), once for those sent together.
    pub(super) fn monster_to_grave(&mut self, owner: PlayerId, at: CardRef) {
        for (seller, id, whose) in self.watchers(Trigger::MonstersToGrave) {
            let Some(t) = self.tracked(seller).filter(|_| whose.contains(&owner)) else { continue };
            let batch = (t, self.lasting.batch);
            if !self.lasting.batches.contains(&batch) {
                self.lasting.batches.retain(|(_, b)| *b == self.lasting.batch);
                self.lasting.batches.push(batch);
                self.spawn_trigger(seller, id, Trigger::MonstersToGrave, Some(at));
            }
        }
    }

    /// The Trap Card that is a monster at `trap` battled the opponent's
    /// monster `other`, which is still on the field: the other face-up
    /// monsters of its controller that answer it (Tiki Curse), if their
    /// conditions hold.
    pub(super) fn trap_monster_battled(&mut self, trap: CardRef, other: CardRef) {
        let p = trap.player;
        for z in 0..MONSTER_ZONES {
            let watcher = CardRef::monster(p, z);
            if watcher == trap {
                continue;
            }
            let Some(f) = self.field_card(watcher).filter(|f| f.position.is_face_up()) else { continue };
            let id = f.card;
            let Some(e) = self.card(id).and_then(|c| c.effects.iter().find(|e| e.trigger == Trigger::TrapMonsterBattled)).cloned() else { continue };
            if !players_for(e.whose, p).contains(&p) || !self.script_conditions_hold(&e, p, Some(watcher), Some(other)) {
                continue;
            }
            self.spawn_trigger(watcher, id, Trigger::TrapMonsterBattled, Some(other));
        }
    }

    /// A face-up monster went from a Monster Zone to `owner`'s GY as the Type
    /// it is there: the face-up monsters that answer it (Gigantic
    /// Cephalotus), once for those sent together, if their conditions hold.
    pub(super) fn monster_left_field(&mut self, owner: PlayerId, at: CardRef) {
        for p in [self.turn_player, opponent(self.turn_player)] {
            for z in 0..MONSTER_ZONES {
                let watcher = CardRef::monster(p, z);
                let Some(f) = self.field_card(watcher).filter(|f| f.position.is_face_up()) else { continue };
                let id = f.card;
                let Some(e) = self.card(id).and_then(|c| c.effects.iter().find(|e| e.trigger == Trigger::MonstersLeftField)).cloned() else { continue };
                if !players_for(e.whose, p).contains(&owner) || !self.script_conditions_hold(&e, p, Some(watcher), Some(at)) {
                    continue;
                }
                let Some(t) = self.tracked(watcher) else { continue };
                let batch = (t, self.lasting.batch);
                if !self.lasting.batches.contains(&batch) {
                    self.lasting.batches.retain(|(_, b)| *b == self.lasting.batch);
                    self.lasting.batches.push(batch);
                    self.spawn_trigger(watcher, id, Trigger::MonstersLeftField, Some(at));
                }
            }
        }
    }

    /// The face-up Spells and Traps with a `trigger` effect, whose own
    /// activation isn't still on the chain: where, the card, and whose
    /// events it answers (a sigil hears them in `engine/sigils.rs`).
    pub(super) fn watchers(&self, trigger: Trigger) -> Vec<(CardRef, CardId, Vec<PlayerId>)> {
        let mut out = Vec::new();
        for p in [self.turn_player, opponent(self.turn_player)] {
            for at in (0..SPELL_TRAP_ZONES).map(|z| CardRef::spell_trap(p, z)) {
                let Some(f) = self.field_card(at).filter(|f| f.position.is_face_up()) else { continue };
                let Some(e) = self.card(f.card).and_then(|c| c.effects.iter().find(|e| e.trigger == trigger)) else { continue };
                if !self.unresolved(at) {
                    out.push((at, f.card, players_for(e.whose, p).to_vec()));
                }
            }
        }
        out
    }

    /// The last link's targets that are face-up monsters on the field now
    /// (Spirit Reaper).
    pub(super) fn note_face_up_targets(&mut self) {
        let Some(l) = self.chain.last() else { return };
        let costs = self.link_cost_picks(l);
        let up: Vec<Tracked> = l.targets[costs..]
            .iter()
            .filter(|(r, _, _)| r.loc == Location::Monster && self.field_card(*r).is_some_and(|f| f.position.is_face_up()))
            .map(|&(_, _, t)| t)
            .collect();
        let li = self.chain.len() - 1;
        self.lasting.face_up_targets.retain(|&(k, _)| k != li);
        self.lasting.face_up_targets.extend(up.into_iter().map(|t| (li, t)));
    }

    /// The link that was at `li` resolved: the face-up monsters it targeted
    /// that can't stand it are destroyed (Spirit Reaper), and those a card
    /// keeps targeting (Call of the Haunted). In damage calculation, at the
    /// end of the Damage Step.
    pub(super) fn destroy_targeted(&mut self, li: usize, ev: &mut Vec<Event>) {
        let mut hit: Vec<Tracked> = Vec::new();
        self.lasting.face_up_targets.retain(|&(k, t)| {
            if k == li {
                hit.push(t);
            }
            k != li
        });
        let unactivated = self.lasting.unactivated.contains(&li);
        self.lasting.unactivated.retain(|&k| k != li);
        if unactivated {
            hit.clear();
        }
        let rules = self.live_rules(rule::DESTROYED_WHEN_TARGETED);
        if rules.is_empty() {
            return;
        }
        for f in self.players.iter().flat_map(|p| p.spell_traps.iter().flatten()) {
            if f.position.is_face_up() && (f.tie.bound_leaves || f.tie.bound_destroyed) {
                hit.extend(f.equipped_to);
            }
        }
        for t in hit {
            let Some(r) = self.find(t).filter(|&r| r.loc == Location::Monster && self.field_card(r).is_some_and(|f| f.position.is_face_up())) else { continue };
            if !rules.iter().any(|&(at, pred)| self.script_pred_on(at, pred, r)) {
                continue;
            }
            if self.in_damage_calc {
                self.doomed_at_damage_end.push(t);
            } else {
                self.destroy(r, false, ev);
            }
        }
    }

    /// The Union Monster equipped to the monster at `r` that is destroyed
    /// instead of it.
    pub(super) fn union_shield(&self, r: CardRef, battle: bool) -> Option<CardRef> {
        self.unions_on(r).into_iter().find(|&at| {
            let own = self.field_card(at).is_some_and(|f| f.union == crate::state::UNION_OWN && f.position.is_face_up());
            let id = self.card_at(at).unwrap_or_default();
            own && !self.negated_at(at)
                && !self.lasting.destroying.contains(&at)
                && (self.has_rule(id, rule::DESTROYED_INSTEAD) || battle && self.has_rule(id, rule::DESTROYED_INSTEAD_IN_BATTLE))
        })
    }

    /// The battle damage the monster at `by` deals its opponent `to` is
    /// effect damage (Gravekeeper's Vassal).
    pub(super) fn damage_as_effect(&self, by: CardRef, to: PlayerId) -> bool {
        by.player != to && self.rule_holds(rule::BATTLE_DAMAGE_AS_EFFECT, by)
    }

    /// `me`'s effect with the one target `r` can't be used: a card of the
    /// opponent's lets it target only another monster (Metalsilver Armor).
    pub(super) fn cannot_target_one(&self, me: PlayerId, r: CardRef) -> bool {
        let monster = r.loc == Location::Monster || r.loc == Location::Grave && self.card_at(r).and_then(|id| self.card(id)).is_some_and(|c| c.is_monster());
        monster && self.live_rules(rule::OPPONENT_CANNOT_TARGET_ONE).iter().any(|&(at, pred)| at.player != me && self.script_pred_on(at, pred, r))
    }

    /// A card banished face-down: only its owner knows it.
    pub fn banished_face_down(&self, r: CardRef) -> bool {
        r.loc == Location::Banished && self.tracked(r).is_some_and(|t| self.lasting.set_aside.iter().any(|&(s, _)| s == t))
    }

    /// `p`'s GY can't be looked at now: their opponent is naming the
    /// monster at the bottom of it (Question).
    pub fn grave_hidden(&self, p: PlayerId) -> bool {
        use crate::script::op::{Op, calls};
        let Some((who, card, DeclareKind::Name, _, _)) = &self.declaring else { return false };
        if *who == p {
            return false;
        }
        let bottom = calls::QUERIES.iter().position(|q| q.0 == "bottom_monster");
        self.db.script(*card).is_some_and(|s| {
            s.effects.iter().any(|e| {
                let mut pos = e.resolution as usize;
                std::iter::from_fn(|| crate::script::load::decode(&s.bytes, &mut pos).ok())
                    .take_while(|i| i.op != Op::Ret)
                    .any(|i| i.op == Op::Query && Some(i.args[0].int() as usize) == bottom)
            })
        })
    }

    /// Whether the duel waits for a player's answer.
    pub(super) fn awaiting(&self) -> bool {
        self.window.is_some()
            || self.choosing.is_some()
            || self.picking.is_some()
            || self.replaying.is_some()
            || self.choosing_position.is_some()
            || self.choosing_player.is_some()
            || self.choosing_summon.is_some()
            || self.calling_coin.is_some()
            || self.asking.is_some()
            || self.declaring.is_some()
    }

    /// The rules on which monsters a player may control: a second
    /// Gravekeeper's Chief is destroyed, and under Rivalry of Warlords the
    /// monsters of other Types go to the GY.
    pub(super) fn check_monster_rules(&mut self, ev: &mut Vec<Event>) {
        if self.is_over() {
            return;
        }
        let mut now = Vec::new();
        for p in 0..2 {
            let ones: Vec<CardRef> = self.live_rules(rule::CONTROL_ONLY_ONE).into_iter().map(|(at, _)| at).filter(|r| r.player == p && r.loc == Location::Monster).collect();
            let mut kept: Vec<(String, CardRef)> = Vec::new();
            // Those there before first: a newcomer goes.
            let (old, new): (Vec<CardRef>, Vec<CardRef>) = ones.into_iter().partition(|&r| self.tracked(r).is_some_and(|t| self.lasting.chiefs.contains(&t)));
            for r in old.into_iter().chain(new) {
                let key = self.card_at(r).map(|id| self.name_key(id)).unwrap_or_default();
                if kept.iter().any(|(k, _)| *k == key) {
                    self.destroy(r, false, ev);
                } else {
                    kept.push((key, r));
                    now.extend(self.tracked(r));
                }
            }
        }
        self.lasting.chiefs = now;
        if self.live_rules(rule::ONE_TYPE_EACH).is_empty() {
            self.lasting.kept_type = [None, None];
            return;
        }
        if self.awaiting() || !self.chain.is_empty() {
            return;
        }
        for p in [self.turn_player, opponent(self.turn_player)] {
            let up = self.face_up_monsters(p);
            let mut types: Vec<String> = up.iter().flat_map(|&r| self.races_of(r)).collect();
            types.sort();
            types.dedup();
            if types.len() < 2 {
                self.lasting.kept_type[p] = types.pop();
                continue;
            }
            // A Type they all have, of several (Genetic Override).
            if types.iter().any(|t| up.iter().all(|&r| self.races_of(r).contains(t))) {
                self.lasting.kept_type[p] = None;
                continue;
            }
            match self.lasting.kept_type[p].clone().filter(|t| types.contains(t)) {
                Some(t) => self.keep_type(p, &t, ev),
                // Their choice: a monster of the Type they keep.
                None => {
                    self.lasting.choosing_type = Some(p);
                    let source = self.live_rules(rule::ONE_TYPE_EACH).first().and_then(|&(at, _)| self.card_at(at)).unwrap_or_default();
                    self.picking = Some(Picking {
                        player: p,
                        card: source,
                        prompt: "Choose a monster of the Type to keep".into(),
                        good: true,
                        shown: false,
                        options: up,
                        min: 1,
                        max: 1,
                        hand_limit: false,
                        picked: Vec::new(),
                        ordered: false,
                        ritual: None,
                        sum_exact: false,
                        attack: None,
                        distinct: false,
                        fusion: None,
                        aside: false,
                    });
                    return;
                }
            }
        }
    }

    fn face_up_monsters(&self, p: PlayerId) -> Vec<CardRef> {
        (0..MONSTER_ZONES).map(|z| CardRef::monster(p, z)).filter(|&r| self.field_card(r).is_some_and(|f| f.position.is_face_up())).collect()
    }

    /// `p` picked the monster at `r` for the Type they keep.
    pub(super) fn type_picked(&mut self, p: PlayerId, r: CardRef, ev: &mut Vec<Event>) {
        if let Some(t) = self.races_of(r).into_iter().next() {
            self.keep_type(p, &t, ev);
            self.lasting.kept_type[p] = Some(t);
        }
    }

    /// `p`'s face-up monsters of other Types go to the GY together.
    fn keep_type(&mut self, p: PlayerId, keep: &str, ev: &mut Vec<Event>) {
        let go: Vec<CardRef> = self.face_up_monsters(p).into_iter().filter(|&r| !self.races_of(r).iter().any(|t| t.eq_ignore_ascii_case(keep))).collect();
        self.lasting.batch += 1;
        for (r, moved, proper, owner) in self.take_all(&go, ev) {
            self.put_in_grave(owner, moved, proper);
            ev.push(Event::SentToGrave { player: r.player, card: moved.id });
        }
    }

    /// The turn goes to its End Phase now (Neko Mane King): what battle
    /// was under way is over. Whether it did.
    pub(super) fn skip_to_end_phase(&mut self, ev: &mut Vec<Event>) -> bool {
        if self.lasting.to_end_phase != Some(self.turn) || !self.chain.is_empty() {
            return false;
        }
        if self.phase == Phase::End {
            self.lasting.to_end_phase = None;
            return false;
        }
        // What already happened is dealt with first; the fight isn't.
        self.todo.retain(|t| !matches!(t, Todo::DamageStart { .. } | Todo::DamageFlip { .. } | Todo::DamageCalc { .. } | Todo::DamageFaceDown { .. } | Todo::Window { .. }));
        if !self.todo.is_empty() {
            return false;
        }
        self.lasting.to_end_phase = None;
        self.end_battle_step();
        if self.phase == Phase::Battle {
            ev.push(Event::BattlePhaseEnded { player: self.turn_player });
        }
        self.enter_phase(Phase::End, ev);
        self.flush_spawned();
        true
    }
}
