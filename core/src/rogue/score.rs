use super::stats::DuelStats;

/// A part of the scorecard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Victory,
    Pace,
    Summoning,
    Battle,
    SpellsTraps,
    Feats,
    HiddenFeats,
    /// The cap on milestones and feats.
    Cap,
    /// Coins from sigils (Phoenix IOU, No Pain No Gain, Glass Shard).
    Sigils,
}

impl Section {
    /// Its heading, `called` as the run's mode has it.
    pub fn title(self, called: &super::Called) -> &'static str {
        match self {
            Section::Victory => "Victory",
            Section::Pace => "Pace",
            Section::Summoning => "Summoning",
            Section::Battle => "Battle",
            Section::SpellsTraps => "Spells & Traps",
            Section::Feats => "Feats",
            Section::HiddenFeats => "Hidden feats",
            Section::Cap => "Limit",
            Section::Sigils => called.titles,
        }
    }
}

/// A milestone: coins for each tier (`(at least, coins)`) its stat reaches;
/// the tiers stack.
pub struct Milestone {
    pub section: Section,
    pub name: &'static str,
    pub tiers: &'static [(u32, u32)],
    pub stat: fn(&DuelStats) -> u32,
}

const DAMAGE_TIERS: &[(u32, u32)] = &[
    (500, 1),
    (1500, 2),
    (3000, 3),
    (5000, 4),
    (8000, 5),
    (12000, 7),
    (16000, 9),
    (24000, 11),
    (32000, 13),
];
/// Effect damage and LP recovered.
const BIG_LP_TIERS: &[(u32, u32)] = &[
    (500, 5),
    (1500, 8),
    (3000, 9),
    (5000, 10),
    (8000, 12),
    (12000, 14),
    (16000, 16),
    (24000, 18),
    (32000, 20),
];

pub const MILESTONES: &[Milestone] = &[
    // Summoning
    Milestone {
        section: Section::Summoning,
        name: "Monsters summoned",
        tiers: &[(1, 1), (3, 2), (5, 3), (8, 8), (12, 12)],
        stat: |s| s.summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Normal Summons",
        tiers: &[(1, 1), (3, 2), (5, 5), (8, 12), (12, 15)],
        stat: |s| s.normal_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Special Summons",
        tiers: &[(1, 3), (3, 8), (5, 12), (8, 13), (12, 15)],
        stat: |s| s.special_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Tribute Summons",
        tiers: &[(1, 3), (3, 12), (5, 15), (8, 16), (12, 17)],
        stat: |s| s.tribute_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Flip Summons",
        tiers: &[(1, 5), (2, 12), (3, 15), (5, 16)],
        stat: |s| s.flip_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Fusion Monsters summoned",
        tiers: &[(1, 15), (2, 16), (3, 17), (5, 18)],
        stat: |s| s.fusion_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Ritual Monsters summoned",
        tiers: &[(1, 12), (2, 13), (3, 14), (5, 15)],
        stat: |s| s.ritual_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Normal Monsters summoned",
        tiers: &[(1, 2), (3, 5), (5, 8), (8, 12), (12, 15)],
        stat: |s| s.normal_monsters,
    },
    Milestone {
        section: Section::Summoning,
        name: "Effect Monsters summoned",
        tiers: &[(1, 2), (3, 3), (5, 5), (8, 12), (12, 15)],
        stat: |s| s.effect_monsters,
    },
    Milestone {
        section: Section::Summoning,
        name: "Level 5+ monsters summoned",
        tiers: &[(1, 2), (2, 5), (3, 8), (5, 12)],
        stat: |s| s.level5_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Level 8+ monsters summoned",
        tiers: &[(1, 12), (2, 15), (3, 16), (5, 17)],
        stat: |s| s.level8_summons,
    },
    Milestone {
        section: Section::Summoning,
        name: "Different monsters summoned",
        tiers: &[(1, 1), (2, 2), (3, 3), (5, 5)],
        stat: |s| s.monster_ids.len() as u32,
    },
    Milestone {
        section: Section::Summoning,
        name: "Different monster Types summoned",
        tiers: &[(2, 2), (3, 5), (4, 8), (6, 15)],
        stat: |s| s.races.len() as u32,
    },
    Milestone {
        section: Section::Summoning,
        name: "Different Attributes summoned",
        tiers: &[(2, 2), (3, 5), (4, 8), (6, 15)],
        stat: |s| s.attributes.len() as u32,
    },
    Milestone {
        section: Section::Summoning,
        name: "Face-up monsters controlled at once",
        tiers: &[(2, 1), (3, 3), (4, 5), (5, 8)],
        stat: |s| s.most_face_up,
    },
    // Battle
    Milestone {
        section: Section::Battle,
        name: "Attacks declared",
        tiers: &[(1, 1), (3, 2), (5, 3), (8, 4), (12, 5)],
        stat: |s| s.attacks,
    },
    Milestone {
        section: Section::Battle,
        name: "Damage dealt",
        tiers: DAMAGE_TIERS,
        stat: |s| s.damage,
    },
    Milestone {
        section: Section::Battle,
        name: "Largest damage hit",
        tiers: &[
            (1000, 1),
            (2000, 3),
            (3000, 12),
            (4000, 13),
            (6000, 15),
            (8000, 17),
            (10000, 19),
        ],
        stat: |s| s.largest_hit,
    },
    Milestone {
        section: Section::Battle,
        name: "Effect damage dealt",
        tiers: BIG_LP_TIERS,
        stat: |s| s.effect_damage,
    },
    Milestone {
        section: Section::Battle,
        name: "Highest face-up ATK",
        tiers: &[(2000, 2), (2500, 3), (3000, 8), (4000, 12), (5000, 15)],
        stat: |s| s.highest_atk,
    },
    Milestone {
        section: Section::Battle,
        name: "Highest face-up DEF",
        tiers: &[(2000, 3), (2500, 8), (3000, 9), (4000, 12), (5000, 15)],
        stat: |s| s.highest_def,
    },
    Milestone {
        section: Section::Battle,
        name: "Enemy cards destroyed by battle",
        tiers: &[(1, 1), (3, 2), (5, 3), (8, 8), (12, 15)],
        stat: |s| s.destroyed_battle,
    },
    Milestone {
        section: Section::Battle,
        name: "Enemy cards destroyed outside battle",
        tiers: &[(1, 2), (3, 5), (5, 8), (8, 12), (12, 13)],
        stat: |s| s.destroyed_other,
    },
    Milestone {
        section: Section::Battle,
        name: "Enemy cards destroyed",
        tiers: &[(1, 1), (3, 2), (5, 3), (8, 5), (12, 12)],
        stat: |s| s.destroyed(),
    },
    Milestone {
        section: Section::Battle,
        name: "Cards banished",
        tiers: &[(1, 5), (3, 12), (5, 15), (8, 16), (12, 17)],
        stat: |s| s.banished,
    },
    Milestone {
        section: Section::Battle,
        name: "LP recovered",
        tiers: BIG_LP_TIERS,
        stat: |s| s.recovered,
    },
    // Spells & Traps
    Milestone {
        section: Section::SpellsTraps,
        name: "Spells activated",
        tiers: &[(1, 1), (3, 3), (5, 5), (8, 8), (12, 15)],
        stat: |s| s.spells,
    },
    Milestone {
        section: Section::SpellsTraps,
        name: "Traps activated",
        tiers: &[(1, 3), (3, 8), (5, 12), (8, 13), (12, 15)],
        stat: |s| s.traps,
    },
    Milestone {
        section: Section::SpellsTraps,
        name: "Monster effects activated",
        tiers: &[(1, 3), (3, 5), (5, 8), (8, 12), (12, 13)],
        stat: |s| s.monster_effects,
    },
    Milestone {
        section: Section::SpellsTraps,
        name: "Cards set",
        tiers: &[(1, 1), (3, 2), (5, 3), (8, 5), (12, 8)],
        stat: |s| s.cards_set(),
    },
    Milestone {
        section: Section::SpellsTraps,
        name: "Monsters set",
        tiers: &[(1, 2), (3, 5), (5, 8), (8, 12), (12, 13)],
        stat: |s| s.monsters_set,
    },
    Milestone {
        section: Section::SpellsTraps,
        name: "Spells/Traps set",
        tiers: &[(1, 1), (3, 3), (5, 8), (8, 12), (12, 15)],
        stat: |s| s.spell_traps_set,
    },
    Milestone {
        section: Section::SpellsTraps,
        name: "Cards drawn beyond opening hand",
        tiers: &[(2, 1), (5, 2), (8, 3), (12, 5)],
        stat: |s| s.draws,
    },
];

/// Every victory pays this; with the pace, never less.
pub const VICTORY: u32 = 30;
/// Milestones and feats together pay at most this per duel.
pub const FEAT_CAP: u32 = 400;
/// Won by turn `n`: coins. Every tier from the winning turn on pays.
pub const PACE: &[(u32, u32)] = &[(2, 205), (4, 105), (6, 70), (8, 60), (10, 50), (20, 5)];
/// Feats, as (name, coins).
pub const EXACT_LETHAL: (&str, u32) = ("Exact lethal damage", 30);
pub const NO_DAMAGE: (&str, u32) = ("Win without taking damage", 5);
pub const LOW_LP: (&str, u32) = ("Win with 500 LP or less", 12);
pub const BOSS: (&str, u32) = ("Defeat a boss", 10);
pub const ONE_TURN_KILL: (&str, u32) = ("One Turn Kill", 50);
pub const AGAINST_ALL_ODDS: (&str, u32) = ("Against all odds", 20);
pub const TRIPLE_THREAT: (&str, u32) = ("Triple threat", 20);

/// The pace bonus for a win on `turn`, and the cost of the turns past 10
/// (7 each after turn 10, 12 after 20, 15 after 30, then 3 more every 10).
pub fn pace(turn: u32) -> (u32, u32) {
    let bonus = PACE
        .iter()
        .filter(|(by, _)| turn <= *by)
        .map(|(_, c)| c)
        .sum();
    let cost = (11..=turn)
        .map(|t| match t {
            ..=20 => 7,
            21..=30 => 12,
            _ => 15 + 3 * ((t - 31) / 10),
        })
        .sum();
    (bonus, cost)
}

/// One row of the scorecard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreLine {
    pub section: Section,
    pub label: String,
    /// What was reached (e.g. "7 · 3 of 5 tiers").
    pub detail: String,
    /// The value alone (e.g. "turn 7", "4,500"), for a table column.
    pub value: String,
    /// Tiers reached, of how many (milestones and the pace bonus).
    pub tiers: Option<(u32, u32)>,
    /// Negative for the turn cost and the cap.
    pub coins: i32,
}

/// The coins a duel earns, row by row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scorecard {
    pub lines: Vec<ScoreLine>,
    pub total: u32,
}

impl Scorecard {
    /// A single row (Story Mode's flat reward).
    pub fn flat(label: impl Into<String>, coins: u32) -> Self {
        let line = ScoreLine {
            section: Section::Victory,
            label: label.into(),
            detail: String::new(),
            value: String::new(),
            tiers: None,
            coins: coins as i32,
        };
        Self {
            lines: vec![line],
            total: coins,
        }
    }

    /// Milestone rows reached.
    pub fn milestones(&self) -> usize {
        self.lines
            .iter()
            .filter(|l| {
                matches!(
                    l.section,
                    Section::Summoning | Section::Battle | Section::SpellsTraps
                )
            })
            .count()
    }
}

/// The coins a duel earns. A loss pays nothing: the run is over. `boss`:
/// the opponent was a boss (a Shadow Duel round).
pub fn scorecard(won: bool, boss: bool, stats: &DuelStats) -> Scorecard {
    if !won {
        return Scorecard::default();
    }
    let line = |section, label: &str, detail: String, coins: i32| ScoreLine {
        section,
        label: label.to_string(),
        detail,
        value: String::new(),
        tiers: None,
        coins,
    };
    let mut lines = vec![line(
        Section::Victory,
        "Victory",
        String::new(),
        VICTORY as i32,
    )];

    let turn = stats.turn;
    let (bonus, cost) = pace(turn);
    let tiers = PACE.iter().filter(|(by, _)| turn <= *by).count();
    if bonus > 0 {
        lines.push(ScoreLine {
            value: format!("turn {turn}"),
            tiers: Some((tiers as u32, PACE.len() as u32)),
            ..line(
                Section::Pace,
                "Pace bonus",
                format!("turn {turn} · {tiers} of {} tiers", PACE.len()),
                bonus as i32,
            )
        });
    }
    // A slow win still pays the victory.
    let cost = cost.min(bonus);
    if cost > 0 {
        lines.push(ScoreLine {
            value: format!("turn {turn}"),
            ..line(
                Section::Pace,
                "Slow win",
                format!("{} turns past 10", turn - 10),
                -(cost as i32),
            )
        });
    }

    let mut extra = 0;
    for m in MILESTONES {
        let v = (m.stat)(stats);
        let reached: Vec<u32> = m
            .tiers
            .iter()
            .filter(|(at, _)| v >= *at)
            .map(|(_, c)| *c)
            .collect();
        if reached.is_empty() {
            continue;
        }
        let coins: u32 = reached.iter().sum();
        extra += coins;
        let value = if m.tiers[0].0 >= 500 {
            group(v)
        } else {
            v.to_string()
        };
        lines.push(ScoreLine {
            tiers: Some((reached.len() as u32, m.tiers.len() as u32)),
            value: value.clone(),
            ..line(
                m.section,
                m.name,
                format!("{value} · {} of {} tiers", reached.len(), m.tiers.len()),
                coins as i32,
            )
        });
    }

    let lp = stats.my_lp.unwrap_or(0);
    let feats = [
        (
            Section::Feats,
            EXACT_LETHAL,
            stats.opponent_lp == 0 && stats.overkill == 0 && stats.damage > 0,
        ),
        (Section::Feats, NO_DAMAGE, !stats.took_damage),
        (Section::Feats, LOW_LP, lp > 0 && lp <= 500),
        (Section::Feats, BOSS, boss),
        (Section::HiddenFeats, ONE_TURN_KILL, stats.one_turn_kill),
        (
            Section::HiddenFeats,
            AGAINST_ALL_ODDS,
            stats.monsters.1 > stats.monsters.0,
        ),
        (Section::HiddenFeats, TRIPLE_THREAT, stats.triple_threat),
    ];
    for (section, (name, coins), got) in feats {
        if got {
            extra += coins;
            lines.push(line(section, name, String::new(), coins as i32));
        }
    }
    if extra > FEAT_CAP {
        lines.push(line(
            Section::Cap,
            "Most from milestones and feats",
            format!("{} max", FEAT_CAP),
            -((extra - FEAT_CAP) as i32),
        ));
    }
    let total = VICTORY + bonus - cost + extra.min(FEAT_CAP);
    Scorecard { lines, total }
}

/// `n` with thousands separators.
fn group(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
