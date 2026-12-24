//! Building blocks the screens share: the Cyberse look (`cy`), controller
//! navigation (`nav`), card panels and icons, the card detail modal
//! (`card_zoom` in a `modal` frame), the menu backdrop and shared text
//! pieces (`text`), and a sliding one-line text (`marquee`).

pub mod backdrop;
pub mod card_detail;
pub mod card_tile;
pub mod card_zoom;
pub mod card_icons;
pub mod card_info;
pub mod cy;
pub mod deck_stats;
pub mod card_container;
pub mod card_size;
pub mod tabs;
pub mod toast;
pub mod hex_art;
pub mod marquee;
pub mod modal;
pub mod profiler;
pub mod nav;
pub mod sigil_list;
pub mod text;
pub mod tilted;
