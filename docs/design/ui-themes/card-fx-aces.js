// Monsters that get the ace entrance (card-fx.html): for each duelist or deck,
// [card, name, Level, ATK, DEF, attribute, how it's usually Summoned, cards for
// that]. ATK or DEF -1 is "?". How: tribute ("!": it can't be Special Summoned
// here), hand / deck / grave (a Special Summon from there), fusion (and its
// materials), ritual (and its Ritual Spell), flip, or opponent (Tributes the
// opponent's monsters and lands on their field). The duelists' are from their
// loadouts and opponent decks; the first is their signature monster.
window.CARD_FX_ACES = [
  ["Yami Yugi", [
    [46986414, "Dark Magician", 7, 2500, 2100, "dark", "tribute"],
    [98502113, "Dark Paladin", 8, 2900, 2400, "dark", "fusion", [46986414, 78193831]],
    [40737112, "Dark Magician of Chaos", 8, 2800, 2600, "dark", "tribute"],
  ]],
  ["Seto Kaiba", [
    [89631139, "Blue-Eyes White Dragon", 8, 3000, 2500, "light", "tribute"],
    [23995346, "Blue-Eyes Ultimate Dragon", 12, 4500, 3800, "light", "fusion", [89631139, 89631139, 89631139]],
    [91998119, "XYZ-Dragon Cannon", 8, 2800, 2600, "light", "fusion", [62651957, 65622692, 64500000]],
  ]],
  ["Joey Wheeler", [
    [74677422, "Red-Eyes Black Dragon", 7, 2400, 2000, "dark", "tribute"],
    [11901678, "Black Skull Dragon", 9, 3200, 2500, "dark", "fusion", [70781052, 74677422]],
    [57046845, "Gearfried the Swordmaster", 7, 2600, 2200, "light", "deck"],
    [45231177, "Flame Swordsman", 5, 1800, 1600, "fire", "fusion", [34460851, 44287299]],
  ]],
  ["Mai Valentine", [
    [52040216, "Harpie's Pet Dragon", 7, 2000, 2500, "wind", "tribute"],
    [12206212, "Harpie Lady Sisters", 6, 1950, 2100, "wind", "deck"],
  ]],
  ["Yugi Muto", [
    [37267041, "Silent Swordsman LV7", 7, 2800, 1000, "light", "deck"],
    [72443568, "Silent Magician LV8", 8, 3500, 1000, "light", "deck"],
    [78193831, "Buster Blader", 7, 2600, 2300, "earth", "tribute"],
    [31560081, "Magician of Faith", 1, 300, 400, "light", "flip"],
  ]],
  ["Maximillion Pegasus", [
    [53183600, "Blue-Eyes Toon Dragon", 8, 3000, 2500, "light", "hand"],
    [64631466, "Relinquished", 1, 0, 0, "dark", "ritual", [41426869]],
    [63519819, "Thousand-Eyes Restrict", 1, 0, 0, "dark", "fusion", [64631466, 27125110]],
  ]],
  ["Yami Bakura", [
    [31829185, "Dark Necrofear", 8, 2200, 2800, "dark", "hand"],
  ]],
  ["Ryou Bakura", [
    [97642679, "Dark Master - Zorc", 8, 2700, 1500, "dark", "ritual", [96420087]],
    [33508719, "Morphing Jar", 2, 700, 600, "earth", "flip"],
    [54652250, "Man-Eater Bug", 2, 450, 600, "earth", "flip"],
  ]],
  ["Marik Ishtar", [
    [10000010, "The Winged Dragon of Ra", 10, -1, -1, "divine", "tribute!"],
    [10000000, "Obelisk the Tormentor", 10, 4000, 4000, "divine", "tribute!"],
    [10000020, "Slifer the Sky Dragon", 10, -1, -1, "divine", "tribute!"],
  ]],
  ["Yami Marik", [
    [102380, "Lava Golem", 8, 3000, 2500, "fire", "opponent"],
  ]],
  ["Bandit Keith", [
    [81480460, "Barrel Dragon", 7, 2600, 2200, "dark", "tribute"],
    [18891691, "Perfect Machine King", 8, 2700, 1500, "earth", "tribute"],
  ]],
  ["Rex Raptor", [
    [38670435, "Black Tyranno", 7, 2600, 1800, "earth", "tribute"],
    [65287621, "Dark Driceratops", 6, 2400, 1500, "earth", "tribute"],
  ]],
  ["Weevil Underwood", [
    [91512835, "Insect Queen", 7, 2200, 2400, "earth", "tribute"],
    [48579379, "Perfectly Ultimate Great Moth", 8, 3500, 3000, "earth", "hand"],
    [19877898, "Ultimate Insect LV7", 7, 2600, 1200, "wind", "deck"],
  ]],
  ["Mako Tsunami", [
    [37721209, "Levia-Dragon - Daedalus", 7, 2600, 1500, "water", "tribute"],
    [3643300, "The Legendary Fisherman", 5, 1850, 1600, "water", "tribute"],
    [93920745, "Penguin Soldier", 2, 750, 500, "water", "flip"],
  ]],
  ["Espa Roba", [
    [77585513, "Jinzo", 6, 2400, 1500, "dark", "tribute"],
  ]],
  ["Arkana", [
    [88619463, "Sorcerer of Dark Magic", 9, 3200, 2800, "dark", "hand"],
    [50725996, "Dark Magician Knight", 7, 2500, 2100, "dark", "deck"],
  ]],
  ["Bonz", [
    [53839837, "Vampire Lord", 5, 2000, 1500, "dark", "grave"],
    [22056710, "Vampire Genesis", 8, 3000, 2100, "dark", "hand"],
    [29155212, "Pumpking the King of Ghosts", 6, 1800, 2000, "dark", "tribute"],
  ]],
  ["Lumis and Umbra", [
    [48948935, "Masked Beast Des Gardius", 8, 3300, 2500, "dark", "hand"],
    [49064413, "The Masked Beast", 8, 3200, 1800, "dark", "ritual", [94377247]],
  ]],
  ["Odion", [
    [89194033, "Mystical Beast of Serket", 6, 2500, 2000, "earth", "deck"],
  ]],
  ["Ishizu Ishtar", [
    [98745000, "Mystical Knight of Jackal", 7, 2700, 1200, "light", "tribute"],
    [62473983, "Gravekeeper's Chief", 5, 1900, 1200, "dark", "tribute"],
  ]],
  ["Noah Kaiba", [
    [86327225, "Shinato, King of a Higher Plane", 8, 3300, 3000, "light", "ritual", [60365591]],
    [76862289, "Yamata Dragon", 7, 2600, 3100, "fire", "tribute!"],
    [75745607, "Hino-Kagu-Tsuchi", 8, 2800, 2900, "fire", "tribute!"],
  ]],
  ["Mokuba Kaiba", [
    [48229808, "Horus the Black Flame Dragon LV8", 8, 3000, 1800, "fire", "deck"],
    [73879377, "Armed Dragon LV7", 7, 2800, 1000, "wind", "deck"],
    [54752875, "Twin-Headed Thunder Dragon", 7, 2800, 2100, "light", "fusion", [31786629, 31786629]],
  ]],
  ["Paradox Brothers", [
    [25833572, "Gate Guardian", 11, 3750, 3400, "dark", "hand"],
    [75347539, "Valkyrion the Magna Warrior", 8, 3500, 3850, "earth", "hand"],
  ]],
  ["Serenity Wheeler", [
    [21175632, "St. Joan", 7, 2800, 2000, "light", "fusion", [84080938, 57579381]],
    [18378582, "Archlord Zerato", 8, 2800, 2300, "light", "deck"],
  ]],
  ["Téa Gardner", [
    [68007326, "Guardian Angel Joan", 7, 2800, 2000, "light", "tribute"],
  ]],
  ["Tristan Taylor", [
    [39674352, "Gogiga Gagagigo", 8, 2950, 2800, "water", "tribute"],
  ]],
  ["Duke Devlin", [
    [92377303, "Dark Sage", 9, 2800, 3200, "dark", "deck"],
  ]],
  ["Rebecca Hawkins", [
    [30778711, "Shadow Ghoul", 5, 1600, 1300, "dark", "tribute"],
  ]],
  ["Rafael", [
    [47150851, "Guardian Grarl", 5, 2500, 1000, "earth", "hand"],
  ]],
  ["Dartz", [
    [53982768, "Dark Ruler Ha Des", 6, 2450, 1600, "dark", "tribute!"],
  ]],
  ["Shadi", [
    [76232340, "Sengenjin", 8, 2750, 2500, "earth", "tribute"],
  ]],
  ["PaniK", [
    [62121, "Castle of Dark Illusions", 4, 920, 1930, "dark", "flip"],
  ]],
  ["Anubis", [
    [87997872, "Theinen the Great Sphinx", 10, 3500, 3000, "light", "deck"],
    [15013468, "Andro Sphinx", 10, 3000, 2500, "light", "hand"],
  ]],
  ["Decks: Chaos", [
    [72989439, "Black Luster Soldier - Envoy of the Beginning", 8, 3000, 2500, "light", "hand"],
    [82301904, "Chaos Emperor Dragon - Envoy of the End", 8, 3000, 2500, "dark", "hand"],
  ]],
  ["Decks: Monarchs", [
    [26205777, "Thestalos the Firestorm Monarch", 6, 2400, 1000, "fire", "tribute"],
    [4929256, "Mobius the Frost Monarch", 6, 2400, 1000, "water", "tribute"],
    [51945556, "Zaborg the Thunder Monarch", 5, 2400, 1000, "light", "tribute"],
  ]],
  ["Decks: Fusion", [
    [99267150, "Five-Headed Dragon", 12, 5000, 5000, "dark", "fusion", [89631139, 74677422, 28279543, 11091375, 31553716]],
    [27134689, "Master of Oz", 9, 4200, 3700, "earth", "fusion", [42129512, 78613627]],
    [66889139, "Gaia the Dragon Champion", 7, 2600, 2100, "wind", "fusion", [6368038, 28279543]],
  ]],
  ["Decks: Rituals", [
    [5405694, "Black Luster Soldier", 8, 3000, 2500, "earth", "ritual", [55761792]],
    [30208479, "Magician of Black Chaos", 8, 2800, 2600, "dark", "ritual", [76792184]],
  ]],
  ["Decks: others", [
    [61441708, "Sacred Phoenix of Nephthys", 8, 2400, 1600, "fire", "grave"],
    [70781052, "Summoned Skull", 6, 2500, 1200, "dark", "tribute"],
    [36354007, "Gilford the Lightning", 8, 2800, 1400, "light", "tribute"],
    [38999506, "Cosmo Queen", 8, 2900, 2450, "dark", "tribute"],
  ]],
];
