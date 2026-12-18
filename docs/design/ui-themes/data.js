// Real content for the mockups: names, numbers and art the game actually uses
// (assets/data/cards/cards.db, assets/data/rogue/*.json, assets/img/*). Paths are relative to this folder.
window.IMG = window.IMG || '../../../assets/img';
// Card faces: drawn by make_cards.py (the game draws them as it goes).
window.CARDS = window.CARDS || 'cards';
window.TEX = window.TEX || '../../../assets/textures/linkevo/Textures';

window.DATA = {
  title: 'Duel Simulator',
  modes: [
    { key: 'story', name: 'Story Mode', icon: 'menu_book', sub: 'Collect · Duel · Earn coins' },
    { key: 'rogue', name: 'Rogue Mode', icon: 'casino', sub: 'Lose once, start over' },
  ],
  heroCards: [46986414, 89631139, 74677422],

  slots: [
    { n: 1, kind: 'rogue', round: 3, rounds: 9, duelist: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png' }, shadow: true, sigils: ['warriorblade', 'dragoncrest', 'chaosorb'], coins: 340 },
    { n: 2, kind: 'rogue', round: 6, rounds: 9, duelist: { name: 'Joey Wheeler', portrait: 'JoeyWheeler.png' }, shadow: false, sigils: ['beastfang', 'fiendhorn', 'chaosorb', 'ancientgear', 'tideorb'], coins: 1120 },
    { n: 3, kind: 'empty' },
    { n: 4, kind: 'empty' },
  ],
  // The same slots with more sigils than fit in a row (cursed: shown red).
  slotsMany: [
    { n: 1, kind: 'rogue', round: 5, rounds: 9, duelist: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png' }, shadow: true, coins: 620,
      sigils: ['warriorblade', 'dragoncrest', 'chaosorb', 'BlueEyesRadiance', 'CrackedSword', 'LoadedPurse', 'tributepower'], cursed: ['CrackedSword'] },
    { n: 2, kind: 'rogue', round: 8, rounds: 9, duelist: { name: 'Joey Wheeler', portrait: 'JoeyWheeler.png' }, shadow: false, coins: 24800,
      sigils: ['beastfang', 'fiendhorn', 'chaosorb', 'ancientgear', 'tideorb', 'DiceJar', 'JestersCoin', 'BerserkersPact', 'galeorb', 'GoldenScale', 'RedMedicine', 'SecondWind', 'TitansCharge', 'LuckyLoot'], cursed: ['BerserkersPact'] },
    { n: 3, kind: 'empty' },
    { n: 4, kind: 'empty' },
  ],

  run: {
    // lp: yours, kept between rounds; over 8,000 it overflows (a second bar).
    round: 3, rounds: 9, shadow: true, coins: 340, deck: 40, deckMin: 20, sigils: ['warriorblade', 'dragoncrest', 'chaosorb'], lp: 9350,
    opp: { name: 'Yugi Muto', portrait: 'YugiMuto.png', lp: 4500, cards: 40, theme: 'Spellcaster, Fairy', ace: 46986414 },
    // duelist: the character you picked for the run (characters[]); the VS intro
    // shows their portrait. ace: the card shown instead with the 'card' option.
    you: { note: 'Slot 1 · 40 cards', ace: 89631139, duelist: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png' } },
    // Your deck on the hub: how many of each kind.
    mine: { mon: 22, spl: 12, trp: 6 },
  },
  // The same hub one round earlier: an ordinary (non-shadow) duel.
  runNormal: {
    round: 2, rounds: 9, shadow: false, coins: 180, deck: 40, deckMin: 20, sigils: ['warriorblade', 'dragoncrest', 'darkorb'], lp: 6150,
    opp: { name: 'Tristan Taylor', portrait: 'TristanTaylor.png', lp: 4000, cards: 40, theme: 'Warrior, Dinosaur', ace: 6368038 },
    you: { note: 'Slot 1 · 40 cards', ace: 89631139, duelist: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png' } },
    mine: { mon: 22, spl: 12, trp: 6 },
  },

  // Owned sigils: icon, name, and what it does in SigilDef::text's wording
  // (shown only under Sigil info).
  ownedSigils: [
    { icon: 'warriorblade', name: 'Warrior Blade', text: 'Warrior and Beast-Warrior monsters you control gain 300 ATK.' },
    { icon: 'dragoncrest', name: 'Dragon Crest', text: 'Dragon monsters you control gain 400 ATK/DEF.' },
    { icon: 'darkorb', name: 'Dark Orb', text: 'DARK monsters you control gain 200 ATK/DEF.' },
    { icon: 'chaosorb', name: 'Chaos Orb', text: 'LIGHT and DARK monsters you control gain 400 ATK.' },
    { icon: 'fiendhorn', name: 'Fiend Horn', text: 'Fiend monsters you control gain 300 ATK.' },
    { icon: 'beastfang', name: 'Beast Fang', text: 'Beast and Beast-Warrior monsters you control gain 300 ATK.' },
    { icon: 'ancientgear', name: 'Ancient Gear', text: 'Machine monsters you control gain 300 ATK.' },
    { icon: 'galeorb', name: 'Gale Orb', text: 'WIND monsters you control gain 200 ATK/DEF.' },
    { icon: 'graniteheart', name: 'Granite Heart', text: 'Rock monsters you control gain 300 ATK.' },
    { icon: 'magicianstaff', name: "Magician Staff", text: 'Spellcaster and "Dark Magician" monsters you control gain 300 ATK. "Dark Magician" monsters you control gain 300 more ATK.' },
    { icon: 'tinycourage', name: 'Tiny Courage', text: 'Level 3 or lower monsters you control gain 400 ATK.' },
    { icon: 'tributepower', name: 'Tribute Power', text: 'Level 5 or higher monsters you control gain 400 ATK.' },
    { icon: 'normalpower', name: 'Normal Power', text: 'Normal Monsters you control gain 400 ATK.' },
    // A cursed sigil (taken after a Shadow Duel win): a boon and a curse
    // instead of one text.
    { icon: 'CrackedSword', name: 'Cracked Sword', cursed: true,
      boon: 'Monsters you control gain 300 ATK.', curse: 'Monsters you control lose 1000 DEF.' },
    // The longest cursed text (for the long-text examples). long: more than
    // the hub's SIGIL INFO box holds, so it scrolls (a bar, a fade).
    { icon: 'BerserkersPact', name: "Berserker's Pact", cursed: true, long: true,
      boon: 'Monsters you control can make 1 more attack during each Battle Phase than they otherwise could.',
      curse: 'You cannot Set monsters or Special Summon them in Defense Position. Monsters you control must attack, if able. You must conduct your Battle Phase, if able.' },
    { icon: 'emberorb', name: 'Ember Orb', text: 'FIRE monsters you control gain 200 ATK/DEF.' },
  ],

  // Sigil fusions (assets/data/rogue/sigils/*.json "fusion"): owning every
  // sigil in `of` turns them into `id`. A sigil can be in more than one
  // (Ember Orb: Four Elements, Wildfire, Inferno Crown).
  fusions: [
    { id: 'chaosorb', name: 'Chaos Orb', of: ['lightorb', 'darkorb'] },
    { id: 'ImmortalDarkMagic', name: 'Immortal Dark Magic', of: ['magicianstaff', 'MagiciansBond', 'MasterAndApprentice', 'BlackChaosRite'] },
    { id: 'FourElements', name: 'Four Elements', of: ['emberorb', 'tideorb', 'galeorb', 'earthorb'] },
    { id: 'Wildfire', name: 'Wildfire', of: ['LightningFire', 'emberorb'] },
    { id: 'BannerOfTheVanguard', name: 'Banner of the Vanguard', of: ['warriorblade', 'VanguardCall'] },
    { id: 'PackOfTyrants', name: 'Pack of Tyrants', of: ['scalesandclaws', 'Stampede'] },
    { id: 'RallyingBanner', name: 'Rallying Banner', of: ['veteransmight', 'UnderdogsEmblem', 'TwinBanner'] },
    { id: 'InfernoCrown', name: 'Inferno Crown', of: ['emberorb', 'FuneralPyre'] },
  ],
  // The game-wide save (profile, not a run): the fusions made at least once,
  // in any run. Their icons show in colour; the rest are black silhouettes.
  fused: ['chaosorb', 'Wildfire'],
  // Names of the materials the shop's fusion notes mention.
  sigilNames: { lightorb: 'Light Orb', FuneralPyre: 'Funeral Pyre', LightningFire: 'Lightning Fire', tideorb: 'Tide Orb', galeorb: 'Gale Orb', earthorb: 'Earth Orb' },

  // Rogue shop (core rogue::SHOP_CARDS 10, GUIDED_CARDS 5, SHOP_PACKS 3,
  // SHOP_SIGILS 3): the guided category's row, a general row, packs and sigils.
  shop: {
    coins: 340, reroll: 40,
    theme: { name: 'Staple Cards' },
    staples: [
      { id: 83764718, name: 'Monster Reborn', price: 180, rarity: 'Ultra' },
      { id: 53129443, name: 'Dark Hole', price: 140, rarity: 'Super' },
      { id: 4206964, name: 'Trap Hole', price: 90, rarity: 'Rare', sold: true },
      { id: 5318639, name: 'Mystical Space Typhoon', price: 180, rarity: 'Ultra' },
      { id: 72302403, name: 'Swords of Revealing Light', price: 140, rarity: 'Super' },
    ],
    cards: [
      { id: 46986414, name: 'Dark Magician', price: 180, rarity: 'Ultra' },
      { id: 70781052, name: 'Summoned Skull', price: 140, rarity: 'Super' },
      { id: 15025844, name: 'Mystical Elf', price: 90, rarity: 'Rare' },
      { id: 17358176, name: 'Lady of Faith', price: 30, rarity: 'Common' },
      { id: 91152256, name: 'Celtic Guardian', price: 30, rarity: 'Common' },
    ],
    packs: [
      { img: 'LOB-BoosterEN.webp', code: 'LOB', name: 'Legend of Blue Eyes White Dragon', price: 150 },
      { img: 'MRD-BoosterEN.png', code: 'MRD', name: 'Metal Raiders', price: 150 },
      { img: 'MRL-BoosterNA.png', code: 'MRL', name: 'Spell Ruler', price: 150 },
    ],
    sigils: [
      { icon: 'beastfang', name: 'Beast Fang', price: 220 },
      { icon: 'ancientgear', name: 'Ancient Gear', price: 200 },
      { icon: 'darkorb', name: 'Dark Orb', price: 220 },
    ],
    // The side panel for a focused card (Dark Magician, general row)...
    focus: { id: 46986414, name: 'Dark Magician', attr: 'DARK', race: 'Spellcaster', level: 7, atk: 2500, def: 2100, text: 'The ultimate wizard in terms of attack and defense.', price: 180, owned: 0, rarity: 'Ultra Rare' },
    // ...a focused pack (Spell Ruler; assets/data/cards/cards.db sets + set_cards)...
    packFocus: {
      i: 2, code: 'MRL', name: 'Spell Ruler', year: 2002, img: 'MRL-BoosterNA.png', price: 150,
      perPack: 9, inSet: 104,
      odds: [['Rare', 75], ['Super', 16], ['Ultra', 8], ['Secret', 1]],
      chase: [5318639, 45986603, 22046459],
    },
    // The run's sigils (for the fusion counts): Light Orb, so Dark Orb completes Chaos Orb.
    owned: ['warriorblade', 'lightorb', 'dragoncrest'],
    // ...and a focused sigil (Dark Orb; assets/data/rogue/sigils.json), which fuses with an owned one.
    sigilFocus: {
      i: 2, icon: 'darkorb', name: 'Dark Orb', price: 220, atk: 200, def: 200,
      who: [['attributes/att_dark.png', 'DARK']],
      text: 'DARK monsters you control gain 200 ATK/DEF.',
      fuse: { with: 'lightorb', withName: 'Light Orb', into: 'chaosorb', intoName: 'Chaos Orb', text: '+400 ATK · LIGHT & DARK' },
    },
  },

  // Printed stats of the monsters face-up on the battle mockups' fields
  // (cards.db: attribute, race, ATK, DEF), for their ATK/DEF plates.
  fieldStats: {
    17358176: ['light', 'spellcaster', 1100, 800], // Lady of Faith
    85705804: ['wind', 'winged', 800, 800], // Kurama
    46986414: ['dark', 'spellcaster', 2500, 2100], // Dark Magician
    70781052: ['dark', 'fiend', 2500, 1200], // Summoned Skull
    89631139: ['light', 'dragon', 3000, 2500], // Blue-Eyes White Dragon
    73752131: ['dark', 'spellcaster', 1900, 1700], // Skilled Dark Magician
  },
  // What the runs' sigils give (assets/data/rogue/sigils.json): your monsters
  // of these races / attributes gain atk / def.
  sigilBonus: {
    warriorblade: { races: ['warrior', 'beast-warrior'], atk: 300, def: 0 },
    dragoncrest: { races: ['dragon'], atk: 400, def: 400 },
    darkorb: { attrs: ['dark'], atk: 200, def: 200 },
    ImmortalDarkMagic: { races: ['spellcaster'], atk: 600, def: 0 },
    chaosorb: { attrs: ['light', 'dark'], atk: 400, def: 0 },
  },

  battle: {
    turn: 3, phase: 'M1',
    // You play a character (characters[]): the HUD shows their name and portrait.
    you: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png', lp: 6150, max: 8000, hand: 5, deck: 29, gy: 2 },
    opp: { name: 'Yugi Muto', portrait: 'YugiMuto.png', lp: 3300, max: 4500, hand: 4, deck: 31, gy: 3 },
    hand: [70781052, 46130346, 4206964, 17358176, 89631139],
    handFocus: 4,
    // Field: [card id or 'back', position 'atk'|'def'] per zone, null for empty.
    oppMon: [null, [17358176, 'atk'], ['back', 'def'], [85705804, 'atk'], null],
    oppST: [null, ['back', 'set'], null, null, null],
    youMon: [null, [46986414, 'atk'], null, [70781052, 'def'], null],
    youST: [['back', 'set'], null, [44209392, 'up'], null, null],
    detail: { id: 89631139, name: 'Blue-Eyes White Dragon', attr: 'LIGHT', race: 'Dragon', level: 8, atk: 3000, def: 2500, text: 'This legendary dragon is a powerful engine of destruction. Virtually invincible, very few have faced this awesome creature and lived to tell the tale.' },
    actions: [{ label: 'Tribute Summon', icon: 'north_east', key: 'a' }, { label: 'Set', icon: 'layers', key: 'x' }, { label: 'Cancel', icon: 'close', key: 'b', cls: 'cancel' }],
    damage: -1200,
  },

  // The run's sigils (runNormal: Warrior Blade, Dragon Crest, Dark Orb) in
  // the hand and the card info: the focused hand card (Blue-Eyes, a Dragon)
  // previews what Dragon Crest would make it once summoned, raised figures in
  // green (card_icons.rs RAISED). (Every battle shows the field's plates.)
  battleSigils: {
    battle: {
      handRaise: { atk: 3400, def: 2900 },
      detail: { id: 89631139, name: 'Blue-Eyes White Dragon', attr: 'LIGHT', race: 'Dragon', level: 8, atk: 3000, def: 2500,
        raised: { atk: 3400, def: 2900 },
        sigils: [{ icon: 'dragoncrest', name: 'Dragon Crest', bonus: '+400 ATK/DEF' }],
        text: 'This legendary dragon is a powerful engine of destruction. Virtually invincible, very few have faced this awesome creature and lived to tell the tale.' },
      damage: 0,
    },
  },

  // A sigil's optional effect, asked in its own words. Immortal Dark Magic:
  // "When you Normal Summon a Spellcaster monster: You can Special Summon 1
  // "Dark Magician" monster from your Deck, and add 1 card that mentions
  // "Dark Magician" from your Deck to your hand. When a "Dark Magician"
  // monster you control is destroyed and sent to the GY: You can Special
  // Summon 1 monster that mentions "Dark Magician" from your Deck or Extra
  // Deck." Today the game asks "Activate the effect of a card?" and Yes
  // outlines a blank card at the side; here the prompt names the sigil and
  // asks what the effect does (Yes / No in a row), and Yes opens a grid of
  // the cards it can take. Where they can come from more than one place,
  // each card says which at its bottom right (DECK, HAND, GY, EXTRA).
  sigilAct: {
    sigil: { icon: 'ImmortalDarkMagic', name: 'Immortal Dark Magic' },
    run: {
      round: 4, rounds: 9, shadow: false, coins: 220, deck: 40, deckMin: 20, sigils: ['ImmortalDarkMagic', 'darkorb'], lp: 8000,
      opp: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png', lp: 8000, cards: 40, theme: 'Dragon', ace: 89631139 },
      you: { note: 'Slot 1 · 40 cards', ace: 46986414, duelist: { name: 'Yami Yugi', portrait: 'YamiYugi.png' } },
      mine: { mon: 20, spl: 13, trp: 7 },
    },
    battle: {
      turn: 3, phase: 'M1',
      you: { name: 'Yami Yugi', portrait: 'YamiYugi.png', lp: 8000, max: 8000, hand: 4, deck: 31, gy: 1 },
      opp: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png', lp: 6800, max: 8000, hand: 4, deck: 30, gy: 2 },
      hand: [63391643, 99789342, 2314238, 13604200],
      handFocus: -1,
      oppMon: [null, null, [89631139, 'atk'], null, null],
      oppST: [null, ['back', 'set'], null, null, null],
      youMon: [null, null, [73752131, 'atk', 'just-in'], null, null],
      youST: [null, ['back', 'set'], null, null, null],
      detail: { id: 73752131, name: 'Skilled Dark Magician', attr: 'DARK', race: 'Spellcaster', level: 4, atk: 1900, def: 1700,
        raised: { atk: 2700, def: 1900 },
        sigils: [{ icon: 'ImmortalDarkMagic', name: 'Immortal Dark Magic', bonus: '+600 ATK' }, { icon: 'darkorb', name: 'Dark Orb', bonus: '+200 ATK/DEF' }],
        text: 'Each time a Spell Card is activated, place 1 Spell Counter on this card when that Spell resolves (max. 3). You can Tribute this card with 3 Spell Counters on it; Special Summon 1 "Dark Magician" from your hand, Deck, or GY.' },
      actions: [], damage: 0,
      ribbon: [['a', 'Select'], ['dpad', 'Move'], ['y', 'Details']],
    },
    // First effect, as it triggers: what happened, then the effect's question.
    ask: {
      event: 'You Normal Summoned <b class="mg">Skilled Dark Magician</b>.',
      title: 'Special Summon a "Dark Magician" monster?',
      more: 'Then add 1 card that mentions "Dark Magician" from your Deck to your hand.',
      focus: 1,
    },
    // Yes: its first pick (of two), every card from one place (the Deck), so no tags.
    pick: {
      title: 'Choose a "Dark Magician" monster to Special Summon',
      from: 'From your Deck', step: [1, 2], focus: 0,
      cards: [
        { id: 46986414, loc: 'deck' }, { id: 36996508, loc: 'deck' }, { id: 38033121, loc: 'deck' },
        { id: 40737112, loc: 'deck' }, { id: 73752131, loc: 'deck' },
      ],
      ribbon: [['a', 'Special Summon'], ['dpad', 'Move'], ['y', 'Details'], ['b', 'Back']],
    },
    // Second effect: Dark Magician was destroyed; the cards come from the Deck
    // and the Extra Deck, so each says where it is.
    pickMulti: {
      title: 'Choose a monster that mentions "Dark Magician" to Special Summon',
      from: 'From your Deck or Extra Deck', focus: 4,
      cards: [
        { id: 38033121, loc: 'deck' }, { id: 40737112, loc: 'deck' }, { id: 50725996, loc: 'deck' },
        { id: 92377303, loc: 'deck' }, { id: 98502113, loc: 'extra' }, { id: 13722870, loc: 'extra' },
      ],
      battle: {
        youMon: [null, null, null, null, null],
        you: { name: 'Yami Yugi', portrait: 'YamiYugi.png', lp: 7400, max: 8000, hand: 3, deck: 30, gy: 3 },
        detail: { id: 98502113, name: 'Dark Paladin', attr: 'DARK', race: 'Spellcaster', level: 8, atk: 2900, def: 2400,
          text: '"Dark Magician" + "Buster Blader". Must be Fusion Summoned. When a Spell Card is activated (Quick Effect): You can discard 1 card; negate the activation, and if you do, destroy it. Gains 500 ATK for each Dragon monster on the field and in the GY.' },
      },
      ribbon: [['a', 'Special Summon'], ['dpad', 'Move'], ['y', 'Details'], ['b', 'Back']],
    },
    // Lots to pick from: Dark Lotus ("Once per Duel, at the start of your
    // first Standby Phase: You can Special Summon 1 monster from your Deck or
    // Extra Deck"), every monster in a 40-card deck and its Extra Deck.
    // Copies in the same place share a cell (x2 at its top right); Level,
    // then ATK, highest first. Two rows show and the third peeks in, faded;
    // past that the grid scrolls a row at a time (scroll bar at its right,
    // "n / total" in the head). From more than one place: tabs (LB / RB),
    // All first, its cards tagged; a one-place tab drops the tags.
    lotusCards: [{id: 6150044, loc: "extra"}, {id: 88619463, loc: "deck"}, {id: 72989439, loc: "deck"}, {id: 98502113, loc: "extra"}, {id: 40737112, loc: "deck"}, {id: 78193831, loc: "deck"}, {id: 66889139, loc: "extra"}, {id: 46986414, loc: "deck", n: 2}, {id: 50725996, loc: "deck"}, {id: 6368038, loc: "deck"}, {id: 70781052, loc: "deck"}, {id: 13722870, loc: "extra"}, {id: 38033121, loc: "deck", n: 2}, {id: 45231177, loc: "extra"}, {id: 73752131, loc: "deck", n: 2}, {id: 71413901, loc: "deck"}, {id: 91152256, loc: "deck"}, {id: 78010363, loc: "deck"}, {id: 15025844, loc: "deck"}, {id: 65240384, loc: "deck", n: 2}, {id: 26202165, loc: "deck"}, {id: 40640057, loc: "deck", n: 2}, {id: 31560081, loc: "deck"}],
    lotusInfo: {"6150044": {"id": 6150044, "name": "Arcana Knight Joker", "attr": "LIGHT", "race": "Warrior", "level": 9, "atk": 3800, "def": 2500, "text": "\"Queen's Knight\" + \"Jack's Knight\" + \"King's Knight\"\r A Fusion Summon of this card can only be done with the above materials. Once per turn, when a Spell/Trap Card, or monster effect, is activated that targets this face-up card on the field (Quick Effect): You can discard the same type of card (Monster, Spell, or Trap); negate the effect."}, "88619463": {"id": 88619463, "name": "Sorcerer of Dark Magic", "attr": "DARK", "race": "Spellcaster", "level": 9, "atk": 3200, "def": 2800, "text": "Cannot be Normal Summoned/Set. Must be Special Summoned (from your hand) by Tributing 2 Level 6 or higher Spellcaster-Type monsters, and cannot be Special Summoned by other ways. During either player's turn, when a Trap Card is activated: You can negate the activation, and if you do, destroy it. This card must be face-up on the field to activate and to resolve this effect."}, "72989439": {"id": 72989439, "name": "Black Luster Soldier - Envoy of the Beginning", "attr": "LIGHT", "race": "Warrior", "level": 8, "atk": 3000, "def": 2500, "text": "Cannot be Normal Summoned/Set. Must first be Special Summoned (from your hand) by banishing 1 LIGHT and 1 DARK monster from your GY. Once per turn, you can activate 1 of these effects.\r ● Target 1 monster on the field; banish it. This card cannot attack the turn this effect is activated.\r ● If this attacking card destroys an opponent's monster by battle: It can make a second attack in a row."}, "98502113": {"id": 98502113, "name": "Dark Paladin", "attr": "DARK", "race": "Spellcaster", "level": 8, "atk": 2900, "def": 2400, "text": "\"Dark Magician\" + \"Buster Blader\"\r Must be Fusion Summoned. When a Spell Card is activated (Quick Effect): You can discard 1 card; negate the activation, and if you do, destroy it. This card must be face-up on the field to activate and to resolve this effect. Gains 500 ATK for each Dragon monster on the field and in the GY."}, "40737112": {"id": 40737112, "name": "Dark Magician of Chaos", "attr": "DARK", "race": "Spellcaster", "level": 8, "atk": 2800, "def": 2600, "text": "During the End Phase, if this card was Normal or Special Summoned this turn: You can target 1 Spell in your GY; add it to your hand. You can only use this effect of \"Dark Magician of Chaos\" once per turn. If this card destroys an opponent's monster by battle, after damage calculation: Banish that opponent's monster. If this face-up card would leave the field, banish it instead."}, "78193831": {"id": 78193831, "name": "Buster Blader", "attr": "EARTH", "race": "Warrior", "level": 7, "atk": 2600, "def": 2300, "text": "Gains 500 ATK for each Dragon monster your opponent controls or is in their GY."}, "66889139": {"id": 66889139, "name": "Gaia the Dragon Champion", "attr": "WIND", "race": "Dragon", "level": 7, "atk": 2600, "def": 2100, "text": "\"Gaia The Fierce Knight\" + \"Curse of Dragon\""}, "46986414": {"id": 46986414, "name": "Dark Magician", "attr": "DARK", "race": "Spellcaster", "level": 7, "atk": 2500, "def": 2100, "text": "The ultimate wizard in terms of attack and defense."}, "50725996": {"id": 50725996, "name": "Dark Magician Knight", "attr": "DARK", "race": "Warrior", "level": 7, "atk": 2500, "def": 2100, "text": "Cannot be Normal Summoned/Set. Must be Special Summoned with \"Knight's Title\" and cannot be Special Summoned by other ways. When this card is Special Summoned: Target 1 card on the field; destroy that target."}, "6368038": {"id": 6368038, "name": "Gaia The Fierce Knight", "attr": "EARTH", "race": "Warrior", "level": 7, "atk": 2300, "def": 2100, "text": "A knight whose horse travels faster than the wind. His battle-charge is a force to be reckoned with."}, "70781052": {"id": 70781052, "name": "Summoned Skull", "attr": "DARK", "race": "Fiend", "level": 6, "atk": 2500, "def": 1200, "text": "A fiend with dark powers for confusing the enemy. Among the Fiend-Type monsters, this monster boasts considerable force.  (This card is always treated as an \"Archfiend\" card.)"}, "13722870": {"id": 13722870, "name": "Dark Flare Knight", "attr": "DARK", "race": "Warrior", "level": 6, "atk": 2200, "def": 800, "text": "\"Dark Magician\" + \"Flame Swordsman\" You take no Battle Damage from battles involving this card. When this card is destroyed by battle and sent to the Graveyard: Special Summon 1 \"Mirage Knight\" from your hand or Deck."}, "38033121": {"id": 38033121, "name": "Dark Magician Girl", "attr": "DARK", "race": "Spellcaster", "level": 6, "atk": 2000, "def": 1700, "text": "Gains 300 ATK for every \"Dark Magician\" or \"Magician of Black Chaos\" in the GY."}, "45231177": {"id": 45231177, "name": "Flame Swordsman", "attr": "FIRE", "race": "Warrior", "level": 5, "atk": 1800, "def": 1600, "text": "\"Flame Manipulator\" + \"Masaki the Legendary Swordsman\""}, "73752131": {"id": 73752131, "name": "Skilled Dark Magician", "attr": "DARK", "race": "Spellcaster", "level": 4, "atk": 1900, "def": 1700, "text": "Each time a Spell Card is activated, place 1 Spell Counter on this card when that Spell resolves (max. 3). You can Tribute this card with 3 Spell Counters on it; Special Summon 1 \"Dark Magician\" from your hand, Deck, or GY."}, "71413901": {"id": 71413901, "name": "Breaker the Magical Warrior", "attr": "DARK", "race": "Spellcaster", "level": 4, "atk": 1600, "def": 1000, "text": "If this card is Normal Summoned: Place 1 Spell Counter on it (max. 1). Gains 300 ATK for each Spell Counter on it. You can remove 1 Spell Counter from this card, then target 1 Spell/Trap on the field; destroy that target."}, "91152256": {"id": 91152256, "name": "Celtic Guardian", "attr": "EARTH", "race": "Warrior", "level": 4, "atk": 1400, "def": 1200, "text": "An elf who learned to wield a sword, he baffles enemies with lightning-swift attacks."}, "78010363": {"id": 78010363, "name": "Witch of the Black Forest", "attr": "DARK", "race": "Spellcaster", "level": 4, "atk": 1100, "def": 1200, "text": "If this card is sent from the field to the GY: Add 1 monster with 1500 or less DEF from your Deck to your hand, but you cannot activate cards, or the effects of cards, with that name for the rest of this turn. You can only use this effect of \"Witch of the Black Forest\" once per turn."}, "15025844": {"id": 15025844, "name": "Mystical Elf", "attr": "LIGHT", "race": "Spellcaster", "level": 4, "atk": 800, "def": 2000, "text": "A delicate elf that lacks offense, but has a terrific defense backed by mystical power."}, "65240384": {"id": 65240384, "name": "Big Shield Gardna", "attr": "EARTH", "race": "Warrior", "level": 4, "atk": 100, "def": 2600, "text": "When a Spell Card is activated that targets this face-down card (and no other cards) (Quick Effect): Change this card to face-up Defense Position, and if you do, negate the activation. If this card is attacked, change it to Attack Position at the end of the Damage Step."}, "26202165": {"id": 26202165, "name": "Sangan", "attr": "DARK", "race": "Fiend", "level": 3, "atk": 1000, "def": 600, "text": "If this card is sent from the field to the GY: Add 1 monster with 1500 or less ATK from your Deck to your hand, but you cannot activate cards, or the effects of cards, with that name for the rest of this turn. You can only use this effect of \"Sangan\" once per turn."}, "40640057": {"id": 40640057, "name": "Kuriboh", "attr": "DARK", "race": "Fiend", "level": 1, "atk": 300, "def": 200, "text": "During damage calculation, if your opponent's monster attacks (Quick Effect): You can discard this card; you take no battle damage from that battle."}, "31560081": {"id": 31560081, "name": "Magician of Faith", "attr": "LIGHT", "race": "Spellcaster", "level": 1, "atk": 300, "def": 400, "text": "FLIP: Target 1 Spell in your GY; add that target to your hand."}},
    pickMany: {
      sigil: { icon: 'DarkLotus', name: 'Dark Lotus' },
      title: 'Choose a monster to Special Summon',
      from: 'From your Deck or Extra Deck',
      ribbon: [['a', 'Special Summon'], ['dpad', 'Move'], ['lb', ''], ['rb', 'Place'], ['y', 'Details'], ['b', 'Back']],
    },
    // A sigil with HAND and DECK: Black Chaos Rite ("Special Summon 1 "Dark
    // Magician of Chaos" from your hand or Deck").
    pickHand: {
      sigil: { icon: 'BlackChaosRite', name: 'Black Chaos Rite' },
      title: 'Choose Dark Magician of Chaos to Special Summon',
      from: 'From your hand or Deck', focus: 0,
      cards: [{ id: 40737112, loc: 'hand' }, { id: 40737112, loc: 'deck' }],
      battle: {
        detail: { id: 40737112, name: 'Dark Magician of Chaos', attr: 'DARK', race: 'Spellcaster', level: 8, atk: 2800, def: 2600,
          text: 'During the End Phase, if this card was Normal or Special Summoned this turn: You can target 1 Spell in your GY; add it to your hand. If this card destroys an opponent\'s monster by battle, after damage calculation: Banish that opponent\'s monster. If this face-up card would leave the field, banish it instead.' },
      },
      ribbon: [['a', 'Special Summon'], ['dpad', 'Move'], ['y', 'Details'], ['b', 'Back']],
    },
  },

  // Trello #171: a monster boosted by many sigils. Blue-Eyes (LIGHT Dragon,
  // Normal, Level 8) in a run holding 7 sigils that all apply to it (texts
  // and figures from assets/data/rogue/sigils/*.json). ATK nets up, DEF nets
  // down (Cracked Sword), so both colours show.
  sigilStack: {
    base: { atk: 3000, def: 2500 },
    sigils: [
      { icon: 'dragoncrest', name: 'Dragon Crest', atk: 400, def: 400, text: 'Dragon monsters you control gain 400 ATK/DEF.' },
      { icon: 'lightorb', name: 'Light Orb', atk: 200, def: 200, text: 'LIGHT monsters you control gain 200 ATK/DEF.' },
      { icon: 'normalpower', name: 'Normal Power', atk: 400, def: 0, text: 'Normal Monsters you control gain 400 ATK.' },
      { icon: 'tributepower', name: 'Tribute Power', atk: 400, def: 0, text: 'Level 5 or higher monsters you control gain 400 ATK.' },
      { icon: 'GiantsOath', name: "Giant's Oath", cursed: true, atk: 800, def: 0,
        boon: 'Level 5 or higher monsters you control gain 800 ATK.', curse: 'Level 4 or lower monsters you control lose 300 ATK.' },
      { icon: 'CommonersChain', name: "Commoner's Chain", cursed: true, atk: 300, def: 300,
        boon: 'Normal Monsters you control gain 300 ATK/DEF.', curse: 'Effect Monsters you control lose 200 ATK/DEF.' },
      { icon: 'CrackedSword', name: 'Cracked Sword', cursed: true, atk: 300, def: -1000,
        boon: 'Monsters you control gain 300 ATK.', curse: 'Monsters you control lose 1000 DEF.' },
    ],
  },
  ribbonSigil: {
    // Panel shut: Select opens it (only shown when sigils boost the card); Start is the menu.
    closed: [['a', 'Summon'], ['x', 'Set'], ['b', 'Cancel'], ['y', 'Details'], ['select', 'Sigils'], ['start', 'Menu']],
    // Panel open: it follows the highlighted card; RS scrolls it; Select or B shuts it.
    open: [['dpad', 'Move'], ['rs', 'Scroll sigils'], ['select', ''], ['b', 'Close'], ['start', 'Menu']],
  },

  // The opponent's turn: Yugi just summoned Dark Magician and your set
  // Trap Hole can answer it.
  battlePrompt: {
    // The game's title is one string: "<what happened> Activate the effect of a card?".
    event: 'Yugi Muto summoned <b class="mg">Dark Magician</b>.',
    title: 'Activate the effect of a card?',
    chain: [],
    options: ['Yes', 'No'], focus: 1,
    battle: {
      turn: 4,
      oppMon: [null, [17358176, 'atk'], ['back', 'def'], [46986414, 'atk', 'just-in'], null],
      youST: [['back', 'set', 'can-act'], null, [44209392, 'up'], null, null],
      detail: { id: 46986414, name: 'Dark Magician', attr: 'DARK', race: 'Spellcaster', level: 7, atk: 2500, def: 2100, text: 'The ultimate wizard in terms of attack and defense.' },
      handFocus: -1, actions: [], damage: 0,
      ribbon: [['a', 'Select'], ['dpad', 'Move'], ['y', 'Details']],
    },
  },

  // A won duel's scorecard (core/src/rogue.rs scorecard(): sections, milestone tiers, feats).
  score: {
    opp: 'Yugi Muto', round: 3, turn: 7, total: 250, milestones: 8, notice: 'Boss beaten · deck minimum is now 30',
    sections: [
      ['Victory', [['Victory', '', 0, 0, 30]]],
      ['Pace', [['Pace bonus', 'turn 7', 3, 6, 115]]],
      ['Summoning', [['Different monsters summoned', '4', 3, 4, 6], ['Different Attributes summoned', '3', 2, 4, 7]]],
      ['Battle', [['Attacks declared', '6', 3, 5, 6], ['Damage dealt', '4,500', 3, 6, 9], ['Largest damage hit', '2,500', 2, 7, 4], ['Enemy cards destroyed', '4', 2, 5, 3]]],
      ['Spells & Traps', [['Spells activated', '3', 2, 5, 4], ['Cards set', '5', 3, 5, 6]]],
      ['Feats', [['Exact lethal damage', '', 0, 0, 30], ['Defeat a boss', '', 0, 0, 10]]],
      ['Hidden feats', [['Triple threat', '', 0, 0, 20]]],
    ],
  },
  // Starting character (mockup only: nothing in the game yet). img: the
  // duelist's portrait, for those in the game; the rest show a "coming soon"
  // placeholder and can't start a run. lock: what unlocks one (none: available
  // immediately). relic: their starting relic. Yami Yugi and Seto Kaiba start
  // unlocked; the next 17 unlock in a chain of run wins, the last 17 by feats.
  // Paradox Brothers really need six Level 5+ monsters: "6 or 7" is the joke.
  characters: [
    { name: 'Yami Yugi', img: 'YamiYugi.png', relic: 'Magician Staff' },
    { name: 'Seto Kaiba', img: 'SetoKaiba.png', relic: 'Dragon Crest' },
    { name: 'Joey Wheeler', img: 'JoeyWheeler.png', lock: 'Win a run with Yami Yugi', relic: 'Warrior Blade' },
    { name: 'Mai Valentine', img: 'MaiValentine.png', lock: 'Win a run with Seto Kaiba', relic: 'Wind Plume' },
    { name: 'Bandit Keith', img: 'BanditKeith.png', lock: 'Win a run with Joey Wheeler', relic: 'Ancient Gear' },
    { name: 'Lumis and Umbra', img: 'LumisandUmbra.png', lock: 'Win a run with Mai Valentine', relic: 'Fiend Horn' },
    { name: 'Yami Bakura', img: 'YamiBakura.png', lock: 'Win a run with Bandit Keith', relic: 'Dark Orb' },
    { name: 'Maximillion Pegasus', img: 'MaximillionPegasus.png', lock: 'Win a run with Lumis and Umbra', relic: 'Toon World' },
    { name: 'Rex Raptor', img: 'RexRaptor.png', lock: 'Win a run with Yami Bakura', relic: 'Scales and Claws' },
    { name: 'Bonz', img: 'Bonz.png', lock: 'Win a run with Maximillion Pegasus', relic: 'Zombie Crystal' },
    { name: 'Weevil Underwood', img: 'WeevilUnderwood.png', lock: 'Win a run with Rex Raptor', relic: 'Wildwood Charm' },
    { name: 'Yami Marik', img: 'YamiMarik.png', lock: 'Win a run with Bonz', relic: 'Eternal Flame' },
    { name: 'Tristan Taylor', img: 'TristanTaylor.png', lock: 'Win a run with Weevil Underwood', relic: 'Normal Power' },
    { name: 'Yugi Muto', img: 'YugiMuto.png', lock: 'Win a run with Yami Marik', relic: 'Sun and Moon Dial' },
    { name: 'Ishizu Ishtar', img: 'IshizuIshtar.png', lock: 'Win a run with Tristan Taylor', relic: 'Silver Halo' },
    { name: 'Odion', img: 'Odion.png', lock: 'Win a run with Yugi Muto', relic: 'Life Shield' },
    { name: 'Espa Roba', img: 'EspaRoba.png', lock: 'Win a run with Ishizu Ishtar', relic: 'Mind Reader' },
    { name: 'Arkana', img: 'Arkana.png', lock: 'Win a run with Odion', relic: 'This Life Is Mine' },
    { name: 'Mako Tsunami', img: 'MakoTsunami.png', lock: 'Win a run with Espa Roba', relic: 'Shell Spikes' },
    { name: 'Duke Devlin', img: 'Duke.png', lock: 'Roll 10 dice and toss 10 coins', relic: 'Let\'s Go Gambling' },
    { name: 'Noah Kaiba', img: 'NoahKaiba.png', lock: 'Win a duel with all six monster Attributes represented in your Main Deck', relic: 'Light Orb' },
    { name: 'Paradox Brothers', img: 'ParadoxBrothers.png', lock: 'Win a duel with 6 or 7 Level 5+ monsters in your Main Deck', relic: 'Tribute Free' },
    { name: 'Tea Gardner', img: 'TéaGardner.png', lock: 'Win a duel with 10,000 or more LP', relic: 'Healing Spring' },
    { name: 'Solomon Muto', img: 'SolomonMuto.png', lock: 'Buy 50 single cards across runs', relic: 'Merchant Sigil' },
    { name: 'Mokuba Kaiba', img: 'MokubaKaiba.png', lock: 'Hold 300 coins at once', relic: 'Travel Satchel' },
    { name: 'Rebecca Hawkins', img: 'RebeccaHawkins.png', lock: 'Win a duel with no duplicate cards in your Main Deck', relic: 'Grave Lantern' },
    { name: 'Serenity Wheeler', img: 'SerenityWheeler.png', lock: 'Beat a boss with 500 LP or less remaining before healing', relic: 'Fusion Chamber' },
    { name: 'Marik Ishtar', img: 'MarikIshtar.png', lock: 'Summon 2 or more Ritual Monsters in one duel', relic: 'Ritual Dagger' },
    { name: 'Anubis', img: 'Anubis.png', lock: 'Win a duel with 5 or more banished cards', relic: 'Boss Monster' },
    { name: 'Shadi', img: 'Shadi.png', lock: 'Win a duel after summoning a Fusion Monster', relic: 'Millennium Shield' },
    { name: 'PaniK', img: 'PaniK.png', lock: 'Win a duel with a 60-card Main Deck', relic: 'Field Amplifier' },
    { name: 'Dartz', img: 'Dartz.png', lock: 'Own six different relics at once', relic: 'Eclipse Locket' },
    { name: 'Rafael', img: 'Rafael.png', lock: 'Beat a run without buying any relics', relic: 'Lancer Spear' },
    { name: 'Ryou Bakura', img: 'RyouBakura.png', lock: 'Win a duel with only monsters in your Main Deck (no Spells or Traps)', relic: 'Duelist\'s Catalogue' },
    { name: 'Copycat', img: 'Copycat.png', lock: 'Win a run at Challenge Lv. 5', relic: 'Echo Glass' },
    { name: 'Dueling Engine', img: 'DuelEngine.png', lock: 'Buy a starter or structure deck from the shop', relic: 'Broke Man\'s Rulebook' },
    // GX (mockup only: maybe later). A row of placeholders under a GX label;
    // the grid scrolls to reach it.
    { name: 'Jaden Yuki', era: 'GX' },
    { name: 'Syrus Truesdale', era: 'GX' },
    { name: 'Chazz Princeton', era: 'GX' },
    { name: 'Alexis Rhodes', era: 'GX' },
    { name: 'Zane Truesdale', era: 'GX' },
    { name: 'Bastion Misawa', era: 'GX' },
  ],
  // The highlighted duelist's kit: 2 loadouts (the second unlocks by beating
  // Challenge Lv. 2), each 4 fixed packs, 1-4 staples and a relic (a sigil).
  character: {
    focus: 0,
    loadout: 0,
    loadoutOpen: false,
    loadoutLock: 'Beat Challenge Lv. 2',
    loadouts: [
      { name: "Pharaoh's Magic",
        packs: [{ img: 'LOB-BoosterEN.webp', name: 'Legend of Blue Eyes' }, { img: 'MRD-BoosterEN.png', name: 'Metal Raiders' },
                { img: 'MFC-BoosterNA.png', name: "Magician's Force" }, { img: 'PSV-BoosterNA.png', name: "Pharaoh's Servant" }],
        staples: [46986414, 38033121, 40640057],
        relic: { icon: 'magicianstaff', name: "Magician Staff",
          text: 'Spellcaster and "Dark Magician" monsters you control gain 300 ATK. "Dark Magician" monsters you control gain 300 more ATK.' } },
      { name: 'Silver Guard',
        packs: [{ img: 'MRL-BoosterNA.png', name: 'Spell Ruler' }, { img: 'PGD-BoosterNA.png', name: 'Pharaonic Guardian' },
                { img: 'IOC-BoosterNA.png', name: 'Invasion of Chaos' }, { img: 'DCR-BoosterNA.png', name: 'Dark Crisis' }],
        staples: [44095762, 5318639, 4031928],
        relic: { icon: 'silverhalo', name: 'Silver Halo', text: 'Fairy monsters you control gain 300 ATK.' } },
    ],
    // Challenge levels: each adds its modifier to the ones below it. Lv 2-6
    // are placeholders.
    levels: ['No modifiers', 'All enemies start with 8000 LP', 'Shop prices are 20% higher',
             'Opponents draw 1 extra card at the start of a duel', 'Shadow Duels lay 1 more curse',
             'You start each duel with 1000 less LP', "The final duelist's deck is upgraded"],
    level: 2,
    // The highest level unlocked (beat it to unlock the next).
    unlocked: 2,
  },

  // A new run starts with a choice of 3 sigils (rogue.rs START_SIGIL_CHOICES,
  // drawn from assets/data/rogue/sigils.json; no fusions). text: SigilDef::text's wording,
  // shown in a text box under each sigil.
  startSigils: [
    { icon: 'galeorb', name: 'Gale Orb',
      text: 'WIND monsters you control gain 200 ATK/DEF.' },
    { icon: 'magicianstaff', name: "Magician Staff",
      text: 'Spellcaster and "Dark Magician" monsters you control gain 300 ATK. "Dark Magician" monsters you control gain 300 more ATK.' },
    { icon: 'silverhalo', name: 'Silver Halo',
      text: 'Fairy monsters you control gain 300 ATK.' },
  ],

  // After a Shadow Duel win: pick 1 of 3 cursed sigils (upstream's "shadow"
  // relics, tools/sigils/relics.json kind "shadow"). No skip: one must be
  // taken. Each has a boon (the upside) and a curse (the drawback), shown
  // apart. focus: the highlighted one.
  cursedSigils: {
    focus: 1,
    offers: [
      { icon: 'BloodCrown', name: 'Blood Crown',
        boon: 'Monsters you control gain 500 ATK.',
        curse: 'Once per turn, at the start of your End Phase, take 300 damage.' },
      { icon: 'CrackedSword', name: 'Cracked Sword',
        boon: 'Monsters you control gain 300 ATK.',
        curse: 'Monsters you control lose 1000 DEF.' },
      { icon: 'WoundedMerchant', name: 'Wounded Merchant',
        boon: 'Shop prices are reduced by 50%.',
        curse: 'You start each Duel with 1000 fewer LP (min. 1).' },
    ],
  },

  victory: {
    opp: 'Yugi Muto', round: 3, lpLeft: 2350, turns: 7, coins: 180, bonus: 60,
  },

  trunk: {
    sort: 'Card Type', shown: '42 of 118',
    filters: [
      { name: 'Card Kind', icon: 'st_types/st_field.png', on: true, value: 'Monster' },
      { name: 'Attribute', icon: 'attributes/att_dark.png' },
      { name: 'Monster Type', icon: 'monster_types/type_warrior.png' },
      { name: 'Level', icon: 'stats/stat_level.png' },
      { name: 'Spell/Trap', icon: 'st_types/st_equip.png' },
    ],
    // [id, owned, in deck]
    cards: [
      [89631139, 1, 1], [6368038, 2, 1], [46986414, 1, 1], [74677422, 1, 0], [70781052, 2, 2], [28279543, 1, 1],
      [91152256, 3, 3], [41392891, 2, 2], [15025844, 3, 2], [13039848, 2, 2], [32452818, 3, 2], [40640057, 3, 0],
      [86325596, 1, 1], [16972957, 1, 0], [13945283, 2, 1], [36304921, 2, 2], [45042329, 1, 0], [73051941, 1, 1],
    ],
    focus: 1,
    card: { id: 6368038, name: 'Gaia The Fierce Knight', attr: 'EARTH', race: 'Warrior', level: 7, atk: 2300, def: 2100, text: 'A knight whose horse travels faster than the wind. His battle-charge is a force to be reckoned with.', owned: 2, inDeck: 1 },
    deck: { n: 40, min: 40, max: 60, mon: 22, spl: 12, trp: 6, curve: [3, 9, 6, 2, 1, 1, 0], extra: 0, extraMax: 15 },
    deckList: [[89631139, 1], [6368038, 1], [46986414, 1], [70781052, 2], [28279543, 1], [91152256, 3], [41392891, 2], [53129443, 1], [12580477, 1], [83764718, 1], [44095762, 1]],
  },

  // The trunk's card details (SELECT): the focused card (trunk.card) with
  // the run's sigils on it, where it is in the trunk, and its whole text.
  trunkDetail: {
    at: 2, of: 42, rarity: 'Ultra', set: 'LOB-007 · Legend of Blue Eyes White Dragon', kind: 'Normal',
    atk: 2600, def: 2100,
    sigils: [{ icon: 'warriorblade', name: 'Warrior Blade', bonus: '+300 ATK' }],
    text: 'A knight whose horse travels faster than the wind. His battle-charge is a force to be reckoned with. Few duelists have seen him coming; fewer still have stood their ground when the lance came down.',
  },

  // The same card late in a run: 7 sigils raise it.
  trunkDetailMany: {
    at: 2, of: 42, rarity: 'Ultra', set: 'LOB-007 · Legend of Blue Eyes White Dragon', kind: 'Normal',
    atk: 3900, def: 2500, total: '+1,600 ATK · +400 DEF',
    sigils: [
      { icon: 'normalpower', name: 'Normal Power', bonus: '+400 ATK' },
      { icon: 'tributepower', name: 'Tribute Power', bonus: '+400 ATK' },
      { icon: 'warriorblade', name: 'Warrior Blade', bonus: '+300 ATK' },
      { icon: 'earthorb', name: 'Earth Orb', bonus: '+200 ATK/DEF' },
      { icon: 'veteransmight', name: 'Veteran Might', bonus: '+200 ATK' },
      { icon: 'armorycrest', name: 'Armory Crest', bonus: '+100 ATK/DEF' },
      { icon: 'wildwoodcharm', name: 'Wildwood Charm', bonus: '+100 DEF' },
    ],
    text: 'A knight whose horse travels faster than the wind. His battle-charge is a force to be reckoned with. Few duelists have seen him coming; fewer still have stood their ground when the lance came down.',
  },

  // More of the trunk's 42 monsters (none in the deck), for the trunk's
  // scrolling column. [id, owned, in deck]
  trunkMore: [[39111158, 1, 0], [76184692, 2, 0], [32274490, 1, 0], [36996508, 3, 0], [89091579, 1, 0], [40374923, 2, 0], [90357090, 1, 0], [9159938, 1, 0], [77827521, 2, 0], [90963488, 1, 0], [32864, 3, 0], [34460851, 1, 0], [36121917, 1, 0], [53293545, 2, 0], [53375573, 1, 0], [2863439, 1, 0], [37313348, 2, 0], [75356564, 1, 0], [38142739, 3, 0], [96851799, 1, 0], [85639257, 1, 0], [15401633, 2, 0], [57305373, 1, 0], [40826495, 1, 0]],

  // The trunk's deck: the deck as a grid of every copy, sorted
  // monsters (by level) / spells / traps. [id, copies, kind]
  deckGrid: [
    [89631139, 1, 'm'], [6368038, 1, 'm'], [46986414, 1, 'm'], [70781052, 2, 'm'], [28279543, 1, 'm'],
    [86325596, 1, 'm'], [13039848, 2, 'm'], [15025844, 2, 'm'], [36304921, 2, 'm'], [13945283, 1, 'm'], [91152256, 3, 'm'],
    [41392891, 2, 'm'], [32452818, 2, 'm'], [73051941, 1, 'm'],
    [53129443, 1, 's'], [12580477, 1, 's'], [83764718, 1, 's'], [66788016, 1, 's'], [46130346, 2, 's'], [61854111, 1, 's'],
    [91595718, 1, 's'], [4614116, 1, 's'], [59197169, 1, 's'], [63102017, 1, 's'], [51482758, 1, 's'],
    [44095762, 1, 't'], [4206964, 2, 't'], [50045299, 1, 't'], [77414722, 1, 't'], [83887306, 1, 't'],
  ],

  // Choose your opponent: ordinary rounds only, 5 choices. Each choice brings a shop
  // boost (rogue_view.rs path_screen: 4 × a card type, a pack, a sigil).
  // Duelists can be hidden, with a coin cost to reveal.
  path: {
    round: 4, rounds: 9, shadowRounds: [3, 5, 9], boss: 9, lp: 6000,
    choices: [
      { name: 'Tristan Taylor', portrait: 'TristanTaylor.png', deck: 40, theme: 'Warrior · Dinosaur', danger: 1, focus: true,
        boost: { cards: 'Warrior cards', pack: { img: 'MRD-BoosterEN.png', name: 'Metal Raiders' }, sigil: { icon: 'beastfang', name: 'Beast Fang', text: 'Beast and Beast-Warrior monsters you control gain 300 ATK.' } } },
      { mystery: true, reveal: 40,
        boost: { cards: 'Dragon cards', pack: { img: 'LOB-BoosterEN.webp', name: 'Legend of Blue Eyes White Dragon' }, sigil: { icon: 'tideorb', name: 'Tide Orb' } } },
      { name: 'Yugi Muto', portrait: 'YugiMuto.png', deck: 40, theme: 'Spellcaster · Fairy', danger: 2,
        boost: { cards: 'Spellcaster cards', pack: { img: 'MFC-BoosterNA.png', name: "Magician's Force" }, sigil: { icon: 'magicianstaff', name: "Magician Staff" } } },
      { mystery: true, reveal: 40,
        boost: { cards: 'Machine cards', pack: { img: 'PSV-BoosterNA.png', name: "Pharaoh's Servant" }, sigil: { icon: 'ancientgear', name: 'Ancient Gear' } } },
      { mystery: true, reveal: 40,
        boost: { cards: 'Fiend cards', pack: { img: 'LOD-BoosterNA.png', name: 'Legacy of Darkness' }, sigil: { icon: 'fiendhorn', name: 'Fiend Horn' } } },
    ],
  },

  // A Shadow Duel round: no choice. The duelist is drawn at random from the
  // shadow pool (Yugi as a placeholder) and can be rerolled for coins. It
  // brings curses (debuffs on you for the duel) and a fixed shop boost.
  shadowDuelist: {
    round: 5, rounds: 9, shadowRounds: [3, 5, 9], boss: 9, lp: 6000, coins: 520,
    duelist: { name: 'Yugi Muto', portrait: 'YugiMuto.png', deck: 40, theme: 'Spellcaster · Fairy', danger: 3 },
    reroll: 30,
    curses: [
      { name: 'Shield Breaker', text: 'You cannot Set monsters, except by Special Summon.' },
      { name: 'Spell Seal', text: 'You can only activate 1 Spell Card each turn.' },
      { name: 'Blood Toll', text: 'You must pay 500 LP to Tribute Summon.' },
    ],
    boost: { cards: "Yugi's Cards", pack: { img: 'MRL-BoosterNA.png', name: 'Spell Ruler' }, sigil: { icon: 'magicianstaff', name: "Magician Staff", text: 'Spellcaster and "Dark Magician" monsters you control gain 300 ATK. "Dark Magician" monsters you control gain 300 more ATK.' } },
  },

  runend: {
    won: true, grade: 'S', title: 'Run Complete', sub: 'All 9 duelists beaten',
    stats: [
      { icon: 'flag', label: 'Rounds', value: '9/9' },
      { icon: 'emoji_events', label: 'Record', value: '9–0' },
      { icon: 'monetization_on', label: 'Coins earned', value: '3,480', cls: 'coins' },
      { icon: 'style', label: 'Cards collected', value: '142' },
      { icon: 'bolt', label: 'Damage dealt', value: '52,300' },
      { icon: 'hourglass_top', label: 'Turns', value: '58' },
    ],
    mvp: { id: 89631139, name: 'Blue-Eyes White Dragon', note: '14,500 damage · 11 attacks' },
    sigils: ['warriorblade', 'dragoncrest', 'chaosorb', 'beastfang', 'ancientgear', 'galeorb', 'silverhalo'],
  },

  names: {
    89631139: 'Blue-Eyes White Dragon', 6368038: 'Gaia The Fierce Knight', 46986414: 'Dark Magician', 70781052: 'Summoned Skull',
    28279543: 'Curse of Dragon', 91152256: 'Celtic Guardian', 41392891: 'Feral Imp', 53129443: 'Dark Hole', 12580477: 'Raigeki',
    83764718: 'Monster Reborn', 44095762: 'Mirror Force',
  },

  runendLost: {
    won: false, grade: 'C', title: 'Run Over', sub: 'Fell in round 5 of 9',
    reached: 5, rounds: 9, shadowRounds: [3, 5, 9],
    stats: [
      { icon: 'flag', label: 'Rounds cleared', value: '4/9' },
      { icon: 'emoji_events', label: 'Record', value: '4–1' },
      { icon: 'monetization_on', label: 'Coins earned', value: '1,240', cls: 'coins' },
      { icon: 'style', label: 'Cards collected', value: '86' },
      { icon: 'bolt', label: 'Damage dealt', value: '18,700' },
      { icon: 'hourglass_top', label: 'Turns', value: '41' },
    ],
    fate: { name: 'Yugi Muto', portrait: 'YugiMuto.png', round: 5, shadow: true, blow: 46986414, blowText: 'Dark Magician · 2,500 direct attack', lpLeft: 'Yugi had 1,300 LP left' },
    mvp: { id: 6368038, name: 'Gaia The Fierce Knight', note: '7,100 damage · 6 attacks' },
    sigils: ['warriorblade', 'dragoncrest', 'chaosorb'],
  },
  phases: ['DP', 'SP', 'M1', 'BP', 'M2', 'EP'],
  // The phase overlay (X / right click): the track's phases in a modal, then
  // End Turn, Close under them. In Main Phase 1 you can go on to the Battle
  // Phase or the End Phase; the next one is highlighted.
  phaseModal: {
    names: { DP: 'Draw Phase', SP: 'Standby Phase', M1: 'Main Phase 1', BP: 'Battle Phase', M2: 'Main Phase 2', EP: 'End Phase', END: 'End Turn' },
    can: ['BP', 'EP'],
    focus: 'BP',
  },
  ribbon: {
    phases: [['a', 'Go to phase'], ['dpad', 'Move'], ['b', 'Close']],
    title: [['a', 'Select'], ['b', 'Back']],
    slots: [['a', 'Open'], ['y', 'Delete'], ['b', 'Back']],
    round: [['a', 'Select'], ['y', 'Sigil info'], ['b', 'Back']],
    // Sigil info on (Y): the rows are reachable, the checked one described.
    roundInfo: [['dpad', 'Move'], ['y', 'Done'], ['b', 'Back']],
    shop: [['a', 'Buy'], ['y', 'Reroll'], ['b', 'Back']],
    battle: [['a', 'Summon'], ['x', 'Set'], ['b', 'Cancel'], ['y', 'Details'], ['rb', 'Next phase'], ['start', 'Menu']],
    vs: [['a', 'Skip']],
    trunk: [['a', 'Add to deck'], ['rb', 'To deck'], ['x', 'Filter'], ['y', 'Sort'], ['select', 'Details'], ['b', 'Back']],
    trunkDetail: [['dpad', 'Prev / Next'], ['select', 'Back'], ['b', 'Back']],
    trunkFilter: [['a', 'Pick'], ['dpad', 'Move'], ['b', 'Close']],
    trunkSort: [['a', 'Sort by'], ['dpad', 'Move'], ['b', 'Close']],
    path: [['a', 'Challenge'], ['y', 'Reveal'], ['x', 'Sigil info'], ['b', 'Back']],
    pathSigil: [['b', 'Close']],
    shadowDuelist: [['a', 'Duel'], ['y', 'Reroll'], ['x', 'Sigil info'], ['b', 'Back']],
    runend: [['a', 'Finish run']],
    score: [['a', 'Continue'], ['dpad', 'Scroll']],
    sigil: [['a', 'Take sigil'], ['x', 'Sigil info']],
    // Cursed sigil: no Back, no Skip (one must be taken).
    cursedSigil: [['a', 'Take sigil']],
    character: [['a', 'Start run'], ['x', 'Loadout'], ['lb', ''], ['rb', 'Level'], ['b', 'Back']],
    trunkRelated: [['a', 'Add to deck'], ['x', 'Unowned'], ['dpad', 'Move'], ['b', 'Close']],
    trunkRelatedUnowned: [['x', 'Owned'], ['dpad', 'Move'], ['b', 'Close']],
  },

  // The trunk's Related slideout (LB) for the highlighted card. `links` are
  // the ways a card can relate to it, most specific first; every related
  // card is under the first link it matches, so the list reads in order of
  // relatedness. [[...]] in `text` marks the words that made the match.
  related: {
    card: { id: 46986414, name: 'Dark Magician', attr: 'DARK', race: 'Spellcaster', level: 7, atk: 2500, def: 2100, text: 'The ultimate wizard in terms of attack and defense.', owned: 1, inDeck: 1 },
    trunkFocus: 2,
    links: [
      { label: '"Dark Magician"', sub: 'Named', art: true },
      { label: 'Dark Magician', sub: 'Archetype', glyph: 'layers' },
      { label: 'Spellcaster', sub: 'Type', icon: 'monster_types/type_spellcaster.png' },
      { label: 'DARK', sub: 'Attribute', icon: 'attributes/att_dark.png' },
      { label: 'Level 7', sub: 'Level', icon: 'stats/stat_level.png' },
      { label: 'Normal Monster', sub: 'Any', glyph: 'style' },
      { label: 'Any monster', sub: 'Any', glyph: 'swords' },
    ],
    // owned: copies owned (0: not owned), inDeck: copies in the deck.
    cards: [
      { id: 2314238, name: 'Dark Magic Attack', kind: 'Spell', link: 0, owned: 2, inDeck: 0, text: 'If you control [["Dark Magician"]]: Destroy all Spells and Traps your opponent controls.', set: ['AST-095', 'Ancient Sanctuary', 'AST-BoosterEN.png', 'Ultra'] },
      { id: 69542930, name: 'Dedication through Light and Darkness', kind: 'Quick-Play Spell', st: 'st_quickplay', link: 0, owned: 1, inDeck: 0, text: 'Tribute 1 [["Dark Magician"]]; Special Summon 1 "Dark Magician of Chaos" from your hand, Deck, or Graveyard.', set: ['IOC-095', 'Invasion of Chaos', 'IOC-BoosterNA.png', 'Super'] },
      { id: 68334074, name: 'Miracle Restoring', kind: 'Trap', link: 0, owned: 0, inDeck: 0, text: 'Remove 2 Spell Counters from your side of the field, then target 1 [["Dark Magician"]] or "Buster Blader" in your Graveyard; Special Summon that target.', set: ['MFC-100', "Magician's Force", 'MFC-BoosterNA.png', 'Common'] },
      { id: 73752131, name: 'Skilled Dark Magician', kind: 'Effect', attr: 'DARK', race: 'Spellcaster', level: 4, atk: 1900, def: 1700, link: 0, owned: 1, inDeck: 0, text: 'Each time a Spell Card is activated, place 1 Spell Counter on this card (max. 3). You can Tribute this card with 3 Spell Counters on it; Special Summon 1 [["Dark Magician"]] from your hand, Deck, or GY.', set: ['MFC-065', "Magician's Force", 'MFC-BoosterNA.png', 'Super'] },
      { id: 38033121, name: 'Dark Magician Girl', kind: 'Effect', attr: 'DARK', race: 'Spellcaster', level: 6, atk: 2000, def: 1700, link: 0, owned: 1, inDeck: 0, text: 'Gains 300 ATK for every [["Dark Magician"]] or "Magician of Black Chaos" in the GY.', set: ['MFC-000', "Magician's Force", 'MFC-BoosterNA.png', 'Secret'] },
      { id: 98502113, name: 'Dark Paladin', kind: 'Fusion', attr: 'DARK', race: 'Spellcaster', level: 8, atk: 2900, def: 2400, link: 0, owned: 0, inDeck: 0, text: '[["Dark Magician"]] + "Buster Blader". Must be Fusion Summoned. When a Spell Card is activated: You can discard 1 card; negate the activation, and if you do, destroy it.', set: ['MFC-105', "Magician's Force", 'MFC-BoosterNA.png', 'Ultra'] },
      { id: 13722870, name: 'Dark Flare Knight', kind: 'Fusion', attr: 'DARK', race: 'Warrior', level: 6, atk: 2200, def: 800, link: 0, owned: 0, inDeck: 0, text: '[["Dark Magician"]] + "Flame Swordsman". You take no Battle Damage from battles involving this card.', set: ['DCR-017', 'Dark Crisis', 'DCR-BoosterNA.png', 'Super'] },
      { id: 40737112, name: 'Dark Magician of Chaos', kind: 'Effect', attr: 'DARK', race: 'Spellcaster', level: 8, atk: 2800, def: 2600, link: 1, owned: 0, inDeck: 0, text: 'A [["Dark Magician"]] monster. During the End Phase, if this card was Normal or Special Summoned this turn: You can target 1 Spell in your GY; add it to your hand.', set: ['IOC-065', 'Invasion of Chaos', 'IOC-BoosterNA.png', 'Ultra'] },
      { id: 87880531, name: 'Diffusion Wave-Motion', kind: 'Spell', link: 2, owned: 0, inDeck: 0, text: 'Pay 1000 LP, then target 1 [[Level 7 or higher Spellcaster]] monster you control; this turn, it must attack all monsters your opponent controls once each.', set: ['MFC-107', "Magician's Force", 'MFC-BoosterNA.png', 'Secret'] },
      { id: 91595718, name: 'Book of Secret Arts', kind: 'Equip Spell', st: 'st_equip', link: 2, owned: 2, inDeck: 1, text: 'A [[Spellcaster-Type]] monster equipped with this card increases its ATK and DEF by 300 points.', set: ['LOB-043', 'Legend of Blue Eyes White Dragon', 'LOB-BoosterEN.webp', 'Short Print'] },
      { id: 59197169, name: 'Yami', kind: 'Field Spell', st: 'st_field', link: 2, owned: 1, inDeck: 1, text: 'All Fiend and [[Spellcaster]] monsters on the field gain 200 ATK/DEF, also all Fairy monsters on the field lose 200 ATK/DEF.', set: ['LOB-051', 'Legend of Blue Eyes White Dragon', 'LOB-BoosterEN.webp', 'Common'] },
      { id: 31785398, name: 'Ready for Intercepting', kind: 'Trap', link: 2, owned: 1, inDeck: 0, text: 'Target 1 Warrior or [[Spellcaster]] monster on the field; change that target to face-down Defense Position.', set: ['LOD-031', 'Legacy of Darkness', 'LOD-BoosterNA.png', 'Common'] },
      { id: 403847, name: 'The A. Forces', kind: 'Continuous Spell', st: 'st_continuous', link: 2, owned: 0, inDeck: 0, text: 'All Warrior-Type monsters you control gain 200 ATK for each Warrior or [[Spellcaster-Type]] monster you control.', set: ['LOD-027', 'Legacy of Darkness', 'LOD-BoosterNA.png', 'Rare'] },
      { id: 18161786, name: 'Mystic Plasma Zone', kind: 'Field Spell', st: 'st_field', link: 3, owned: 1, inDeck: 0, text: 'Increase the ATK of all [[DARK]] monsters by 500 points and decreases their DEF by 400 points.', set: ['MRL-101', 'Spell Ruler', 'MRL-BoosterNA.png', 'Common'] },
      { id: 37120512, name: 'Sword of Dark Destruction', kind: 'Equip Spell', st: 'st_equip', link: 3, owned: 2, inDeck: 0, text: 'Equip only to a [[DARK]] monster. It gains 400 ATK and loses 200 DEF.', set: ['SDY-020', 'Starter Deck: Yugi', '', 'Common'] },
      { id: 44436472, name: 'Double Coston', kind: 'Effect', attr: 'DARK', race: 'Zombie', level: 4, atk: 1700, def: 1650, link: 3, owned: 1, inDeck: 0, text: 'This card can be treated as 2 Tributes for the Tribute Summon of a [[DARK]] monster.', set: ['AST-078', 'Ancient Sanctuary', 'AST-BoosterEN.png', 'Rare'] },
      { id: 2903036, name: 'Tribute Doll', kind: 'Spell', link: 4, owned: 1, inDeck: 0, text: 'Tribute 1 monster; Special Summon 1 [[Level 7]] monster from your hand that can be Normal Summoned/Set. It cannot attack this turn.', set: ['MFC-039', "Magician's Force", 'MFC-BoosterNA.png', 'Rare'] },
      { id: 31476755, name: 'Dust Barrier', kind: 'Continuous Spell', st: 'st_continuous', link: 5, owned: 1, inDeck: 0, text: 'Face-up [[Normal Monsters]] on the field are unaffected by your opponent\'s Spell Cards. This card is destroyed during your second Standby Phase after activation.', set: ['AST-087', 'Ancient Sanctuary', 'AST-BoosterEN.png', 'Common'] },
      { id: 35762283, name: 'Heart of the Underdog', kind: 'Continuous Spell', st: 'st_continuous', link: 5, owned: 0, inDeck: 0, text: 'During your Draw Phase, when you draw a [[Normal Monster]](s): You can reveal it; draw 1 more card.', set: ['IOC-032', 'Invasion of Chaos', 'IOC-BoosterNA.png', 'Short Print'] },
      { id: 40619825, name: 'Axe of Despair', kind: 'Equip Spell', st: 'st_equip', link: 6, owned: 1, inDeck: 0, text: 'The [[equipped monster]] gains 1000 ATK. When this card is sent from the field to the Graveyard: You can Tribute 1 monster; place this card on the top of your Deck.', set: ['MRL-002', 'Spell Ruler', 'MRL-BoosterNA.png', 'Ultra'] },
      { id: 22046459, name: 'Megamorph', kind: 'Equip Spell', st: 'st_equip', link: 6, owned: 2, inDeck: 1, text: 'While your LP is lower than your opponent\'s, the [[equipped monster]]\'s ATK becomes double its original ATK. While your LP is higher, it becomes half its original ATK.', set: ['MRL-061', 'Spell Ruler', 'MRL-BoosterNA.png', 'Ultra'] },
      { id: 32022366, name: 'Gravity Axe - Grarl', kind: 'Equip Spell', st: 'st_equip', link: 6, owned: 1, inDeck: 0, text: 'The [[equipped monster]] gains 500 ATK. Monsters your opponent controls cannot change their battle positions.', set: ['DCR-034', 'Dark Crisis', 'DCR-BoosterNA.png', 'Common'] },
      { id: 56747793, name: 'United We Stand', kind: 'Equip Spell', st: 'st_equip', link: 6, owned: 0, inDeck: 0, text: 'The [[equipped monster]] gains 800 ATK/DEF for each face-up monster you control.', set: ['LON-049', 'Labyrinth of Nightmare', 'LON-BoosterNA.png', 'Ultra'] },
      { id: 69035382, name: 'Contract with the Abyss', kind: 'Ritual Spell', st: 'st_ritual', link: 3, owned: 0, inDeck: 0, text: 'This card can be used to Ritual Summon any [[DARK]] Ritual Monster.', set: ['DCR-086', 'Dark Crisis', 'DCR-BoosterNA.png', 'Rare'] },
    ],
  },
};

// Late in a run, with more sigils than the column shows: the list scrolls.
DATA.runMany = Object.assign({}, DATA.runNormal, {
  round: 8, coins: 920, lp: 7400,
  sigils: ['warriorblade', 'dragoncrest', 'chaosorb', 'fiendhorn', 'beastfang', 'ancientgear', 'galeorb', 'graniteheart', 'magicianstaff', 'tinycourage', 'tributepower', 'normalpower'],
  opp: Object.assign({}, DATA.runNormal.opp, { lp: 7500 }),
});
// Sigil info on (Y), the third sigil (Dark Orb) checked.
// Round 4, after winning the round 3 Shadow Duel: Cracked Sword, the
// cursed sigil taken for it, is with the others (runCursedInfo: checked).
DATA.runCursed = Object.assign({}, DATA.runNormal, {
  round: 4, coins: 410, lp: 5200,
  sigils: ['warriorblade', 'dragoncrest', 'darkorb', 'CrackedSword'],
});
DATA.runCursedInfo = Object.assign({}, DATA.runCursed, { checking: 3 });
// The same, with Berserker's Pact (long boon and curse) checked.
DATA.runCursedLong = Object.assign({}, DATA.runCursed, {
  sigils: ['warriorblade', 'dragoncrest', 'darkorb', 'BerserkersPact'], checking: 3,
});
// The cursed pick with Berserker's Pact in place of Wounded Merchant, highlighted.
DATA.cursedSigilsLong = { focus: 2, offers: [DATA.cursedSigils.offers[0], DATA.cursedSigils.offers[1], DATA.ownedSigils.find(s => s.icon === 'BerserkersPact')] };
DATA.runInfo = Object.assign({}, DATA.runNormal, { checking: 2 });
// Sigil info on Ember Orb, a material of three fusions: Four Elements (Gale
// Orb owned: 2/4, never made), Wildfire (made before: in colour, 1/2) and
// Inferno Crown (1/2, never made).
DATA.runFuse = Object.assign({}, DATA.runNormal, {
  sigils: ['warriorblade', 'emberorb', 'galeorb', 'dragoncrest'], checking: 1,
});
// The shop with Ember Orb highlighted. Owning Funeral Pyre, buying it makes
// Inferno Crown (never made: "???"); Tide Orb and Gale Orb make Four Elements 2/4.
DATA.shopFuse = Object.assign({}, DATA.shop, {
  sigils: [DATA.shop.sigils[0], { icon: 'emberorb', name: 'Ember Orb', price: 65 }, DATA.shop.sigils[2]],
  owned: ['warriorblade', 'FuneralPyre', 'tideorb', 'galeorb'],
  sigilFocus: {
    i: 1, icon: 'emberorb', name: 'Ember Orb', price: 65, atk: 200, def: 200,
    who: [['attributes/att_fire.png', 'FIRE']],
    text: 'FIRE monsters you control gain 200 ATK/DEF.',
  },
});
// VS nameplate stress test: the longest names on both sides.
DATA.runLong = Object.assign({}, DATA.runNormal, {
  you: Object.assign({}, DATA.runNormal.you, { duelist: { name: 'Maximillion Pegasus', portrait: 'MaximillionPegasus.png' } }),
  opp: Object.assign({}, DATA.runNormal.opp, { name: 'Paradox Brothers', portrait: 'ParadoxBrothers.png', theme: 'Rock, Thunder' }),
});
// Starting character, Loadout II unlocked (Lv 2 beaten) and picked.
DATA.characterB = Object.assign({}, DATA.character, { loadout: 1, loadoutOpen: true, level: 3, unlocked: 3 });
// Starting character, a locked duelist (Joey) highlighted.
DATA.characterLocked = Object.assign({}, DATA.character, { focus: 2 });
// Starting character, the grid scrolled down to the GX row, Jaden (not in
// the game yet) highlighted.
DATA.characterSoon = Object.assign({}, DATA.character, { focus: 36 });

// Related (LB) for a Field Spell: Umi. Cards that name it, then the monsters
// it powers up, then cards that work with any Field Spell.
DATA.relatedUmi = {
  card: { id: 22702055, name: 'Umi' },
  links: [
    { label: '"Umi"', sub: 'Named', art: true },
    { label: 'Field Spell', sub: 'Card kind', icon: 'st_types/st_field.png' },
    { label: 'Any Spell', sub: 'Any', icon: 'attributes/att_spell.png' },
  ],
  cards: [
    { id: 18605135, name: 'Tornado Wall', kind: 'Continuous Trap', st: 'st_continuous', link: 0, owned: 1, inDeck: 0, text: 'Activate only while [["Umi"]] is on the field. While [["Umi"]] is face-up on the field, you take no Battle Damage from attacking monsters. Destroy this card when [["Umi"]] leaves the field.', set: ['LON-023', 'Labyrinth of Nightmare', 'LON-BoosterNA.png', 'Short Print'] },
    { id: 295517, name: 'A Legendary Ocean', kind: 'Field Spell', st: 'st_field', link: 0, owned: 0, inDeck: 0, text: '(This card\'s name is always treated as [["Umi"]].) All WATER monsters on the field gain 200 ATK/DEF.', set: ['LOD-078', 'Legacy of Darkness', 'LOD-BoosterNA.png', 'Common'] },
    { id: 3643300, name: 'The Legendary Fisherman', kind: 'Effect', attr: 'WATER', race: 'Warrior', level: 5, atk: 1850, def: 1600, link: 0, owned: 1, inDeck: 1, text: 'While [["Umi"]] is on the field, this card is unaffected by Spell effects and cannot be targeted for attacks.', set: ['PSV-076', "Pharaoh's Servant", 'PSV-BoosterNA.png', 'Ultra'] },
    { id: 37721209, name: 'Levia-Dragon - Daedalus', kind: 'Effect', attr: 'WATER', race: 'Sea Serpent', level: 7, atk: 2600, def: 1500, link: 0, owned: 0, inDeck: 0, text: 'You can send 1 face-up [["Umi"]] you control to the GY; destroy all other cards on the field.', set: ['IOC-083', 'Invasion of Chaos', 'IOC-BoosterNA.png', 'Ultra'] },
    { id: 24435369, name: 'Mermaid Knight', kind: 'Effect', attr: 'WATER', race: 'Aqua', level: 4, atk: 1500, def: 700, link: 0, owned: 2, inDeck: 0, text: 'While [["Umi"]] is face-up on the field, this card can attack twice during the same Battle Phase.', set: ['AST-025', 'Ancient Sanctuary', 'AST-BoosterEN.png', 'Common'] },
    { id: 64342551, name: 'Amphibious Bugroth MK-3', kind: 'Effect', attr: 'WATER', race: 'Machine', level: 4, atk: 1500, def: 1300, link: 0, owned: 1, inDeck: 0, text: 'While [["Umi"]] is face-up on the field, this card can attack your opponent\'s Life Points directly.', set: ['IOC-081', 'Invasion of Chaos', 'IOC-BoosterNA.png', 'Common'] },
    { id: 17214465, name: 'Maiden of the Aqua', kind: 'Effect', attr: 'WATER', race: 'Aqua', level: 4, atk: 700, def: 2000, link: 0, owned: 0, inDeck: 0, text: 'As long as this card remains face-up on the field, the field is treated as [["Umi"]].', set: ['PGD-008', 'Pharaonic Guardian', 'PGD-BoosterNA.png', 'Common'] },
    { id: 90337190, name: 'Torpedo Fish', kind: 'Effect', attr: 'WATER', race: 'Fish', level: 3, atk: 1000, def: 1000, link: 0, owned: 2, inDeck: 1, text: 'While [["Umi"]] is face-up on the field, this card is unaffected by any Spell Cards.', set: ['IOC-082', 'Invasion of Chaos', 'IOC-BoosterNA.png', 'Short Print'] },
    { id: 95614612, name: 'Cannonball Spear Shellfish', kind: 'Effect', attr: 'WATER', race: 'Aqua', level: 2, atk: 1000, def: 1000, link: 0, owned: 0, inDeck: 0, text: 'While [["Umi"]] is face-up on the field, this card is unaffected by any Spell Cards.', set: ['IOC-085', 'Invasion of Chaos', 'IOC-BoosterNA.png', 'Common'] },
    { id: 73628505, name: 'Terraforming', kind: 'Spell', link: 1, owned: 1, inDeck: 0, text: 'Add 1 [[Field Spell]] from your Deck to your hand.', set: ['PGD-088', 'Pharaonic Guardian', 'PGD-BoosterNA.png', 'Common'] },
    { id: 4259068, name: 'Spell Economics', kind: 'Continuous Spell', st: 'st_continuous', link: 2, owned: 1, inDeck: 0, text: 'You do not pay Life Points to activate [[Spell Cards]].', set: ['AST-089', 'Ancient Sanctuary', 'AST-BoosterEN.png', 'Rare'] },
    { id: 31560081, name: 'Magician of Faith', kind: 'Effect', attr: 'LIGHT', race: 'Spellcaster', level: 1, atk: 300, def: 400, link: 2, owned: 2, inDeck: 1, text: 'FLIP: Target 1 [[Spell]] in your GY; add that target to your hand.', set: ['MRD-036', 'Metal Raiders', 'MRD-BoosterEN.png', 'Rare'] },
    { id: 21840375, name: 'Hidden Spellbook', kind: 'Trap', link: 2, owned: 0, inDeck: 0, text: 'During your turn: Target 2 [[Spell Cards]] in your Graveyard; shuffle those targets into the Deck.', set: ['MFC-099', "Magician's Force", 'MFC-BoosterNA.png', 'Common'] },
    { id: 24096228, name: 'Double Spell', kind: 'Spell', link: 2, owned: 0, inDeck: 0, text: 'Discard 1 [[Spell Card]], then target 1 [[Spell Card]] in your opponent\'s Graveyard; place it on your side of the field and use it as if it were yours.', set: ['MFC-106', "Magician's Force", 'MFC-BoosterNA.png', 'Ultra'] },
    { id: 23927567, name: 'An Owl of Luck', kind: 'Effect', attr: 'WIND', race: 'Winged Beast', level: 2, atk: 300, def: 500, link: 1, owned: 0, inDeck: 0, text: 'FLIP: Select 1 [[Field Spell Card]] from your Deck and place it on top of your Deck.', set: ['PGD-073', 'Pharaonic Guardian', 'PGD-BoosterNA.png', 'Common'] },
  ],
};

// Related (LB) for a Continuous Trap: Destiny Board. The Spirit Messages it
// needs, then cards that fetch or recycle Traps, then cards that count
// Spells & Traps.
DATA.relatedBoard = {
  card: { id: 94212438, name: 'Destiny Board' },
  links: [
    { label: '"Destiny Board"', sub: 'Named', art: true },
    { label: 'Spell & Trap', sub: 'Card kind', icons: ['attributes/att_spell.png', 'attributes/att_trap.png'] },
    { label: 'Any Trap', sub: 'Any', icon: 'attributes/att_trap.png' },
  ],
  cards: [
    { id: 31893528, name: 'Spirit Message "I"', kind: 'Continuous Spell', st: 'st_continuous', link: 0, owned: 1, inDeck: 1, text: 'This card can only be placed on the field by the effect of [["Destiny Board"]].', set: ['LON-089', 'Labyrinth of Nightmare', 'LON-BoosterNA.png', 'Rare'] },
    { id: 67287533, name: 'Spirit Message "N"', kind: 'Continuous Spell', st: 'st_continuous', link: 0, owned: 1, inDeck: 0, text: 'This card can only be placed on the field by the effect of [["Destiny Board"]].', set: ['LON-090', 'Labyrinth of Nightmare', 'LON-BoosterNA.png', 'Rare'] },
    { id: 94772232, name: 'Spirit Message "A"', kind: 'Continuous Spell', st: 'st_continuous', link: 0, owned: 0, inDeck: 0, text: 'This card can only be placed on the field by the effect of [["Destiny Board"]].', set: ['LON-091', 'Labyrinth of Nightmare', 'LON-BoosterNA.png', 'Rare'] },
    { id: 30170981, name: 'Spirit Message "L"', kind: 'Continuous Spell', st: 'st_continuous', link: 0, owned: 0, inDeck: 0, text: 'This card can only be placed on the field by the effect of [["Destiny Board"]].', set: ['LON-092', 'Labyrinth of Nightmare', 'LON-BoosterNA.png', 'Rare'] },
    { id: 28933734, name: 'Mask of Darkness', kind: 'Effect', attr: 'DARK', race: 'Fiend', level: 2, atk: 900, def: 400, link: 2, owned: 2, inDeck: 1, text: 'FLIP: Target 1 [[Trap]] in your GY; add that target to your hand.', set: ['MRD-014', 'Metal Raiders', 'MRD-BoosterEN.png', 'Rare'] },
    { id: 24140059, name: 'A Cat of Ill Omen', kind: 'Effect', attr: 'DARK', race: 'Beast', level: 2, atk: 500, def: 300, link: 2, owned: 1, inDeck: 0, text: 'FLIP: Choose 1 [[Trap]] from your Deck and place it on top of your Deck.', set: ['PGD-070', 'Pharaonic Guardian', 'PGD-BoosterNA.png', 'Common'] },
    { id: 88236094, name: 'Aswan Apparition', kind: 'Effect', attr: 'DARK', race: 'Fiend', level: 3, atk: 500, def: 500, link: 2, owned: 1, inDeck: 0, text: 'If this card inflicts Battle Damage to your opponent\'s Life Points, you can return 1 [[Trap Card]] from your Graveyard to the top of your Deck.', set: ['AST-064', 'Ancient Sanctuary', 'AST-BoosterEN.png', 'Common'] },
    { id: 473469, name: 'Driving Snow', kind: 'Trap', link: 2, owned: 0, inDeck: 0, text: 'You can only activate this card when 1 or more of your [[Trap Cards]] are destroyed and sent from the field to the Graveyard by a card effect your opponent controls.', set: ['PSV-018', "Pharaoh's Servant", 'PSV-BoosterNA.png', 'Common'] },
    { id: 83746708, name: 'Mage Power', kind: 'Equip Spell', st: 'st_equip', link: 1, owned: 1, inDeck: 1, text: 'The equipped monster gains 500 ATK and DEF for each [[Spell/Trap Card]] you control.', set: ['LON-050', 'Labyrinth of Nightmare', 'LON-BoosterNA.png', 'Ultra'] },
    { id: 40350910, name: 'Timidity', kind: 'Spell', link: 1, owned: 1, inDeck: 0, text: 'Neither player can destroy Set [[Spell and Trap Cards]] on the field until your opponent\'s next End Phase.', set: ['PGD-039', 'Pharaonic Guardian', 'PGD-BoosterNA.png', 'Common'] },
    { id: 53046408, name: 'Emergency Provisions', kind: 'Quick-Play Spell', st: 'st_quickplay', link: 1, owned: 0, inDeck: 0, text: 'Send any number of other [[Spell/Trap Cards]] you control to the Graveyard; gain 1000 LP for each card sent to the Graveyard this way.', set: ['LOD-033', 'Legacy of Darkness', 'LOD-BoosterNA.png', 'Common'] },
  ],
};
