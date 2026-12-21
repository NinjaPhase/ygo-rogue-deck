//! The integration tests, as one test binary: one build and one link after
//! each change to the engine, not one per file. A new test file needs a
//! `mod` line here.

mod ai_executor;
mod card_identity;
mod chain;
mod challenge;
mod characters;
mod curses;
mod duel_log;
mod effect_helpers;
mod hand_limit;
mod ocg_sets;
mod partial_sets;
mod offer_weights;
mod phases;
mod relations;
mod replay;
mod rogue;
mod rogue_lp;
mod rogue_packs;
mod save;
mod scenarios;
mod spoils;
mod shop_packs;
mod ygoscript_vol1;
mod ygoscript_vol2;
mod ygoscript_vol3;
mod ygoscript_vol4;
mod ygoscript_vol5;
mod ygoscript_premium_pack;
mod ygoscript_premium_pack_3;
mod ygoscript_vol6;
mod ygoscript_vol7;
mod ygoscript_booster1;
mod ygoscript_booster2;
mod ygoscript_booster3;
mod ygoscript_booster4;
mod ygoscript_booster5;
mod ygoscript_booster6;
mod ygoscript_booster7;
mod ygoscript_g4;
mod ygoscript_g5;
mod ygoscript_promos;
mod ygoscript_series2;
mod ygoscript_series3;
mod ygoscript_starter_box;
