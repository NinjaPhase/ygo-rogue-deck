//! The card sizes the UI draws cards at: widths in design px (1280x800),
//! the height following from `card_detail::CARD_RATIO`. Pick one of these
//! rather than a width of your own.
//!
//! | size   | width | for |
//! |--------|-------|-----|
//! | `XS`   | 26    | a thumbnail in a text row (Related list) |
//! | `SM`   | 44    | a dense grid (the Trunk's Deck) |
//! | `MD`   | 66    | a browsing grid (the Trunk, a pile's cards in a duel) |
//! | `LG`   | 92    | a card to pick or read at a glance (duel picks, shop, info art) |
//! | `XL`   | 150   | the card a panel is about (shop info, pack opening) |
//! | flex   | -     | sized from the space there is (the duel's pick grid): [`flex`] |
//! | full   | -     | as big as its box allows (card zoom, showcases) |

/// A thumbnail in a text row.
pub const XS: f32 = 26.0;
/// A dense grid.
pub const SM: f32 = 44.0;
/// A browsing grid: the Trunk's cards.
pub const MD: f32 = 66.0;
/// A card to pick or read at a glance.
pub const LG: f32 = 92.0;
/// The card a panel is about.
pub const XL: f32 = 150.0;

/// A width from the space there is: `share` of the window's height `h`
/// (design px), kept between `min` and `max`.
pub fn flex(h: f32, share: f32, min: f32, max: f32) -> f32 {
    (share * h).clamp(min, max)
}
