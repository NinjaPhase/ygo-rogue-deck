// Sigil fusions on the sigil info panes: the mockup board.
// Data is real (assets/data/rogue/sigils/*.json, and upstream's
// tools/sigils/relics.json for fusions not ported yet). The profile's seen
// set and the run's sigils are made up, to show every state.
(function () {
  const IMG = '../../../../assets/img/sigils/';
  const ico = (n, cls = '') => `<span class="ico ${cls}">${n}</span>`;
  const key = k => `<span class="key">${k}</span>`;

  // ------------------------------------------------------------------ data
  // id: [name, icon, text]  (cursed: text = [boon, curse])
  const SIG = {
    ember_orb: ['Ember Orb', 'emberorb.png', 'FIRE monsters you control gain 200 ATK/DEF.'],
    tide_orb: ['Tide Orb', 'tideorb.png', 'WATER monsters you control gain 200 ATK/DEF.'],
    gale_orb: ['Gale Orb', 'galeorb.png', 'WIND monsters you control gain 200 ATK/DEF.'],
    earth_orb: ['Earth Orb', 'earthorb.png', 'EARTH monsters you control gain 200 ATK/DEF.'],
    light_orb: ['Light Orb', 'lightorb.png', 'LIGHT monsters you control gain 200 ATK/DEF.'],
    dark_orb: ['Dark Orb', 'darkorb.png', 'DARK monsters you control gain 200 ATK/DEF.'],
    lightning_fire: ['Lightning Fire', 'LightningFire.png', 'Pyro and Thunder monsters you control gain 300 ATK.'],
    funeral_pyre: ['Funeral Pyre', 'FuneralPyre.png', 'Each time a FIRE monster you control is destroyed and sent to your GY: Inflict 600 damage to your opponent.'],
    riptide: ['Riptide', 'Riptide.png', ''],
    tailwind: ['Tailwind', 'Tailwind.png', ''],
    bedrock: ['Bedrock', 'Bedrock.png', ''],
    warrior_blade: ['Warrior Blade', 'warriorblade.png', 'Warrior monsters you control gain 300 ATK.'],
    demonic_sword: ['Demonic Sword', 'demonicsword.png', 'Monsters you control gain 200 ATK.'],
    vanguard_call: ['Vanguard Call', 'VanguardCall.png', ''],
    dragon_crest: ['Dragon Crest', 'dragoncrest.png', 'Dragon monsters you control gain 400 ATK/DEF.'],
    blue_eyes_radiance: ['Blue-Eyes Radiance', 'BlueEyesRadiance.png', ''],
    twin_eyes: ['Twin Eyes', 'TwinEyes.png', ''],
    dragons_claws: ["Dragon's Claws", 'DragonsClaws.png', ''],
    magician_staff: ['Magician Staff', 'magicianstaff.png', 'Spellcaster and "Dark Magician" monsters you control gain 300 ATK. "Dark Magician" monsters you control gain 300 more ATK.'],
    magicians_bond: ["Magician's Bond", 'MagiciansBond.png', ''],
    master_and_apprentice: ['Master and Apprentice', 'MasterAndApprentice.png', ''],
    black_chaos_rite: ['Black Chaos Rite', 'BlackChaosRite.png', ''],
    merchant_urn: ['Merchant Urn', 'MerchantUrn.png', 'Earn 20 additional coins after each victory.'],
    champion_trophy: ['Champion Trophy', 'ChampionTrophy.png', ''],
    beast_fang: ['Beast Fang', 'beastfang.png', 'Beast and Beast-Warrior monsters you control gain 300 ATK.'],
    light_transplant: ['Light Transplant', 'LightTransplant.png', ''],
    dark_transplant: ['Dark Transplant', 'DarkTransplant.png', ''],
    fire_transplant: ['Fire Transplant', 'FireTransplant.png', ''],
    water_transplant: ['Water Transplant', 'WaterTransplant.png', ''],
    wind_transplant: ['Wind Transplant', 'WindTransplant.png', ''],
    earth_transplant: ['Earth Transplant', 'EarthTransplant.png', ''],
    dna_rewrite: ['DNA Rewrite', 'DNARewrite.png', ''],
    kindred_bond: ['Kindred Bond', 'KindredBond.png', ''],
    // cursed
    cracked_sword: ['Cracked Sword', 'CrackedSword.png', ['Monsters you control gain 300 ATK.', 'Monsters you control lose 1000 DEF.']],
    loaded_purse: ['Loaded Purse', 'LoadedPurse.png', ['Earn 60 additional coins after each victory.', 'Your opponent starts each Duel with 4000 additional LP.']],
    blood_crown: ['Blood Crown', 'BloodCrown.png', ['Monsters you control gain 500 ATK.', 'Once per turn, at the start of your End Phase, take 300 damage.']],
    barbarians_rage: ["Barbarian's Rage", 'BarbariansRage.png', ['', '']],
    // fusions
    four_elements: ['Four Elements', 'FourElements.png', 'Monsters you control gain 300 ATK/DEF for each different Attribute among monsters you control.'],
    wildfire: ['Wildfire', 'Wildfire.png', "Each time a Pyro monster you control destroys an opponent's monster by battle: Inflict 1000 damage to your opponent."],
    inferno_crown: ['Inferno Crown', 'InfernoCrown.png', 'Each time a FIRE monster you control is destroyed and sent to your GY: Inflict 1000 damage to your opponent.'],
    chaos_orb: ['Chaos Orb', 'chaosorb.png', 'LIGHT and DARK monsters you control gain 400 ATK.'],
    maelstrom: ['Maelstrom', 'Maelstrom.png', ''],
    cyclone_crown: ['Cyclone Crown', 'CycloneCrown.png', ''],
    gaias_bulwark: ["Gaia's Bulwark", 'GaiasBulwark.png', ''],
    masterwork_blade: ['Masterwork Blade', 'MasterworkBlade.png', ''],
    banner_of_the_vanguard: ['Banner of the Vanguard', 'BannerOfTheVanguard.png', ''],
    my_pride_and_soul: ['My Pride and Soul', 'MyPrideAndSoul.png', 'Your opponent cannot activate Trap Cards during your Battle Phase. At the start of the Duel: Special Summon 1 "Blue-Eyes" monster from your Deck...'],
    immortal_dark_magic: ['Immortal Dark Magic', 'ImmortalDarkMagic.png', ''],
    bottomless_purse: ['Bottomless Purse', 'BottomlessPurse.png', 'Earn coins after each victory equal to...'],
    attribute_mutation: ['Attribute Mutation', 'AttributeMutation.png', 'All your monsters are treated as having every Attribute.'],
    unstable_dna: ['Unstable DNA', 'UnstableDNA.png', ''],
    genetic_override: ['Genetic Override', 'GeneticOverride.png', ''],
  };
  // Fusion icons with no transparency (square art): 22 of upstream's 85.
  const OPAQUE = new Set(['inferno_crown', 'immortal_dark_magic', 'my_pride_and_soul', 'gaias_bulwark']);
  const CURSED = new Set(['cracked_sword', 'loaded_purse', 'blood_crown', 'barbarians_rage']);
  const T = ['light', 'dark', 'fire', 'water', 'wind', 'earth'].map(a => `${a}_transplant`);
  // fusion id -> its materials (the "fusion" field)
  const FUS = {
    four_elements: ['ember_orb', 'tide_orb', 'gale_orb', 'earth_orb'],
    wildfire: ['lightning_fire', 'ember_orb'],
    inferno_crown: ['ember_orb', 'funeral_pyre'],
    chaos_orb: ['light_orb', 'dark_orb'],
    maelstrom: ['tide_orb', 'riptide'],
    cyclone_crown: ['gale_orb', 'tailwind'],
    gaias_bulwark: ['earth_orb', 'bedrock', 'barbarians_rage'],
    masterwork_blade: ['cracked_sword', 'warrior_blade', 'demonic_sword'],
    banner_of_the_vanguard: ['warrior_blade', 'vanguard_call'],
    my_pride_and_soul: ['dragon_crest', 'blue_eyes_radiance', 'twin_eyes', 'dragons_claws'],
    immortal_dark_magic: ['magician_staff', 'magicians_bond', 'master_and_apprentice', 'black_chaos_rite'],
    bottomless_purse: ['loaded_purse', 'champion_trophy', 'merchant_urn'],
    attribute_mutation: T,
    unstable_dna: ['dna_rewrite', 'kindred_bond', ...T],
    genetic_override: ['attribute_mutation', 'unstable_dna'],
  };
  // Ember Orb's order: as the data lists them (Four Elements, Wildfire, Inferno Crown).
  const fusionsOf = id => Object.keys(FUS).filter(f => FUS[f].includes(id));

  // The profile's seen set (rogue/profile.json: every run, every save slot).
  const SEEN = new Set([
    'ember_orb', 'tide_orb', 'earth_orb', 'light_orb', 'dark_orb', 'lightning_fire', 'funeral_pyre', 'warrior_blade', 'demonic_sword',
    'dragon_crest', 'twin_eyes', 'magician_staff', 'merchant_urn', 'champion_trophy', 'beast_fang', 'cracked_sword', 'loaded_purse', 'blood_crown',
    'light_transplant', 'dark_transplant', 'fire_transplant', 'water_transplant', 'wind_transplant', 'earth_transplant', 'dna_rewrite',
    'wildfire', 'chaos_orb', 'my_pride_and_soul', 'bottomless_purse', 'attribute_mutation', 'riptide',
  ]);
  const seen = id => SEEN.has(id);
  const name = id => SIG[id][0];
  const src = id => IMG + SIG[id][1];
  const img = (id, cls = '') => `<img class="${cls}" src="${src(id)}" alt="">`;

  // ------------------------------------------------------------ components
  // held: materials of `f` among `owned` (the run's sigils).
  const held = (f, owned) => FUS[f].filter(m => owned.includes(m)).length;
  // `adding`: the sigil on offer (shop, a pick): lime when taking it finishes a fusion.
  const ready = (f, owned, adding) => !!adding && !owned.includes(adding) && FUS[f].includes(adding) && held(f, owned) === FUS[f].length - 1;

  // THE FUSION TILE: the fusion's icon (a silhouette until seen), its badge
  // (held / needed) over the top-left corner.
  function tile(f, { owned = [], adding, size = 'm', focus = false, have, need } = {}) {
    const h = have ?? held(f, owned), n = need ?? FUS[f].length;
    const cls = [size, seen(f) ? 'seen' : 'unseen', OPAQUE.has(f) ? 'opaque' : '', h > 0 ? 'some' : '', ready(f, owned, adding) ? 'ready' : '', focus ? 'focus' : ''].join(' ');
    return `<div class="fz ${cls}" title="${seen(f) ? name(f) : '???'}"><span class="bd"><span><b>${h}</b>/${n}</span></span>${img(f)}${!seen(f) && OPAQUE.has(f) ? `<span class="q">${ico('help')}</span>` : ''}</div>`;
  }
  // A material in a recipe: silhouette until seen, a tick if held this run.
  function mat(m, { owned = [], self, size = 's' } = {}) {
    const has = owned.includes(m) || m === self;
    const cls = [size, 'mat', seen(m) ? 'seen' : 'unseen', has ? 'held' : '', m === self ? 'self' : '', CURSED.has(m) ? 'cursedpiece' : ''].join(' ');
    return `<div class="fz ${cls}" title="${seen(m) ? name(m) : '???'}">${img(m)}${has ? `<span class="tick">${ico('check')}</span>` : ''}</div>`;
  }
  // Every fusion `id` is a material of. MAX tiles, then "+N" (none today:
  // the most is 3, Ember Orb).
  const MAX = 3;
  function strip(id, o = {}, cls = '') {
    const l = o.list || fusionsOf(id);
    if (!l.length) return '';
    const shown = l.slice(0, MAX).map(f => tile(f, o)).join('');
    const more = l.length > MAX ? `<div class="fz ${o.size || 'm'} more">+${l.length - MAX}</div>` : '';
    return `<div class="fz-row ${cls}">${shown}${more}</div>`;
  }
  // A named tile, for panes with room.
  function named(f, o = {}) {
    const h = held(f, o.owned || []), n = FUS[f].length, r = ready(f, o.owned || [], o.adding);
    const left = n - h - (o.adding && FUS[f].includes(o.adding) && !(o.owned || []).includes(o.adding) ? 1 : 0);
    const sub = r ? `${ico('bolt')} Taking it fuses them` : o.adding ? `${left} more after this one` : h === 0 ? `Needs all ${n}` : `${left} more to fuse`;
    return `<div class="fz-named ${seen(f) ? 'seen' : 'unseen'} ${r ? 'ready' : ''}">${tile(f, { ...o, size: o.size || 'l' })}
      <div class="nm"><b>${seen(f) ? name(f) : '???'}</b><span>${sub}</span></div></div>`;
  }
  // Two or three fusions in a narrow pane (the shop's 340): side by side,
  // the name and what's left under each tile.
  function grid(l, o) {
    return `<div class="fz-grid" style="grid-template-columns:repeat(${l.length},1fr)">${l.map(f => {
      const h = held(f, o.owned), n = FUS[f].length, r = ready(f, o.owned, o.adding);
      const left = n - h - (FUS[f].includes(o.adding) ? 1 : 0);
      return `<div class="g ${r ? 'ready' : ''}">${tile(f, o)}<b class="${seen(f) ? '' : 'q'}">${seen(f) ? name(f) : '???'}</b><span>${r ? `${ico('bolt')}fuses` : `${left} more`}</span></div>`;
    }).join('')}</div>`;
  }
  // A focused tile's recipe, in the pane's text box.
  function recipe(f, { owned = [], self } = {}) {
    const h = FUS[f].filter(m => owned.includes(m) || m === self).length, n = FUS[f].length;
    return `<div class="recipe">
      <div class="rh">${seen(f) ? `<b>${name(f)}</b>` : '<b class="q">???</b>'}<span><em>${h}</em>/${n} · ${n - h} more</span></div>
      <div class="mats">${FUS[f].map(m => mat(m, { owned, self })).join(FUS[f].length > 4 ? '' : '<span class="plus">+</span>')}</div>
      ${seen(f) ? `<div class="eff">${SIG[f][2]}</div>` : '<div class="eff hid">Never seen: its name and effect show once you meet it.</div>'}
    </div>`;
  }

  // ----------------------------------------------------------- the panes
  // RUN HUB: the sigil column and SIGIL INFO (sigils.rs).
  const RUN = ['warrior_blade', 'ember_orb', 'tide_orb', 'dragon_crest'];
  function column(checked, { focusFusion, owned = RUN, rows = RUN, info } = {}) {
    const r = rows.map(id => `<div class="srow ${id === checked ? 'on' : ''}">${img(id)}<span class="bold">${name(id)}</span></div>`).join('');
    return `<div class="plate col">
      <div class="head">${ico('auto_awesome')}<span class="label">Sigils</span><span class="count">${rows.length}</span></div>
      ${r}
      <div style="height:18px"></div>
      ${info || runInfo(checked, { focusFusion, owned })}
    </div>`;
  }
  function runInfo(id, { focusFusion, owned = RUN, made } = {}) {
    const list = fusionsOf(id);
    const tiles = list.length ? `<div class="fz-row tight">${list.slice(0, MAX).map(f => tile(f, { owned, focus: f === focusFusion })).join('')}</div>` : '';
    const body = focusFusion ? recipe(focusFusion, { owned, self: id })
      : made ? `${SIG[id][2]}<div class="fz-kick" style="margin-top:8px">${ico('science')}Made from</div><div class="fz-row xs" style="flex-wrap:wrap">${FUS[id].map(m => mat(m, { owned: FUS[id], size: 'xs' })).join('')}</div>`
      : SIG[id][2];
    return `<div class="plate info">
      <div class="ihead">${ico('info', '')}<span class="label">Sigil info</span>${list.length ? `<span class="hint">${key('RS')} fusions</span>` : ''}${tiles}</div>
      <div class="ibody">
        <div class="sq">${img(id)}</div>
        <div class="txt"><span class="bold">${name(id)}</span><div class="tbox ${focusFusion ? 'muted' : ''}">${body}</div></div>
      </div>
    </div>`;
  }

  // SHOP: the inspect panel for a sigil (shop.rs).
  // A: the fusion tiles stacked in the panel's top-right corner, beside
  // the hero: tiles and badges only. The text keeps the panel's full width.
  function shopA(id, owned, focus) {
    const l = fusionsOf(id), o = { owned, adding: id };
    return `<div class="plate inspect a">
      ${l.length ? `<div class="corner">${l.map(f => tile(f, { ...o, focus: focus === f })).join('')}</div>` : ''}
      <div class="hero">${img(id)}</div>
      <span class="rar">Sigil</span>
      <h3>${name(id)}</h3>
      <div class="tbox grow ${focus ? 'muted' : ''}">${focus ? recipe(focus, { owned, self: id }) : SIG[id][2]}</div>
      <div class="buy">${ico('shopping_bag')}BUY<span class="price">${ico('monetization_on')} 220</span></div>
    </div>`;
  }
  // CHARACTER SELECT: the loadout's starting relic (character.rs). No run
  // yet: the relic counts as held (it will be).
  function relic(id) {
    return `<div class="relic">
      <div class="rhead"><span class="label">${ico('auto_awesome')}Starting relic</span>${strip(id, { owned: [id] }, 'tight')}</div>
      <div class="rb"><div class="sq">${img(id)}</div><div class="txt"><span class="bold">${name(id)}</span><div class="tbox">${SIG[id][2]}</div></div></div>
    </div>`;
  }

  // PATH: an opponent's sigil (shop boost / Shadow Duelist), SIGIL INFO modal (path.rs).
  function pathModal(id, owned, foot) {
    const l = fusionsOf(id);
    return `<div class="plate modal">
      <div class="rhead" style="display:flex;align-items:center"><span class="label">${ico('auto_awesome')}Sigil info</span><span style="margin-left:auto">${key('B')}</span></div>
      <div class="mb"><div class="sq">${img(id)}</div><div class="txt"><span class="bold" style="font-size:18px">${name(id)}</span><div class="tbox">${SIG[id][2]}</div></div></div>
      ${l.length ? `<div class="fz-kick">${ico('science')}Fuses into · your run</div><div class="fzsec">${l.map(f => named(f, { owned, size: 'm' })).join('')}</div>` : ''}
      <div class="foot">${foot}</div>
    </div>`;
  }

  // CURSED PICK: after a Shadow Duel (choose.rs).
  function cursedPick(on, owned) {
    const ids = ['blood_crown', 'cracked_sword', 'loaded_purse'];
    const card = id => {
      const l = fusionsOf(id);
      return `<div class="plate cursed offer ${id === on ? 'on' : ''}">
        ${l.length ? `<div class="fzc">${tile(l[0], { owned, adding: id, size: 's' })}</div>` : ''}
        <div class="skull">${ico('skull')}</div>
        ${img(id, 'big')}<div class="nm">${name(id)}</div><div class="sub">CURSED</div></div>`;
    };
    const [boon, curse] = SIG[on][2];
    const l = fusionsOf(on);
    return `<div class="cursedscr">
      <h4>CHOOSE A CURSED SIGIL</h4>
      <div class="offers">${ids.map(card).join('')}</div>
      <div class="cbox">
        <div class="ct"><h5>${name(on).toUpperCase()}</h5>
          <div class="boon-h">${ico('auto_awesome')}BOON</div><div class="boon-t">${boon}</div>
          <div class="curse-h">${ico('skull')}CURSE</div><div class="curse-t">${curse}</div></div>
        ${l.length ? `<div class="cf"><div class="fz-kick">${ico('science')}Fuses into</div>${l.map(f => named(f, { owned, adding: on, size: 'm' })).join('')}</div>` : ''}
      </div>
    </div>`;
  }

  // SIGIL OFFER: Relic Picker etc. (choice.rs).
  function offer3(ids, on, owned) {
    return `<div class="offer3">${ids.map(id => `<div class="plate soffer ${id === on ? 'on' : ''}">
      <div class="sq">${img(id)}</div><div class="nm">${name(id).toUpperCase()}</div><div class="tx">${SIG[id][2]}</div>
      ${strip(id, { owned, adding: id, size: 's' })}</div>`).join('')}</div>`;
  }

  // DUEL: the sigil drawer (panels.rs).
  function drawer(owned) {
    return `<div class="plate drawer">
      <div class="dh">${ico('auto_awesome')}SIGILS ON THIS CARD<span class="c">${owned.length}</span></div>
      ${owned.map(id => `<div class="drow">${img(id)}<div class="dt"><b>${name(id)}</b><span>${SIG[id][2]}</span>${strip(id, { owned, size: 'xs' }, 'xs')}</div></div>`).join('')}
    </div>`;
  }

  // ---------------------------------------------------------------- states
  function states() {
    const st = (html, cap) => `<div class="state">${html}<div class="cap">${cap}</div></div>`;
    return `<div class="states">
      ${st(tile('four_elements', { have: 0, need: 4 }), 'Never seen, none held: <b>silhouette</b>, grey badge.')}
      ${st(tile('four_elements', { have: 2, need: 4 }), 'Never seen, 2 of 4 held: cyan badge.')}
      ${st(tile('inferno_crown', { have: 0, need: 2 }), 'Never seen, square art (no transparency, 22 of 85): darkened, with a "?".')}
      ${st(tile('wildfire', { have: 0, need: 2 }), 'Seen (any run, any save): <b>in colour</b>.')}
      ${st(tile('wildfire', { have: 1, need: 2 }), 'Seen, 1 of 2 held.')}
      ${st(tile('chaos_orb', { owned: ['light_orb'], adding: 'dark_orb' }), 'Taking the sigil on offer finishes it: <b>lime, pulsing</b>.')}
      ${st(tile('wildfire', { have: 1, need: 2, focus: true }), 'Focused (RS / hover): the text box shows its recipe.')}
      ${st(`<div class="fz-row" style="padding-top:0">${tile('four_elements', { have: 1, need: 4 })}${tile('wildfire', { have: 1, need: 2 })}${tile('inferno_crown', { have: 1, need: 2 })}<div class="fz m more">+1</div></div>`, 'Over 3 (none today): "+N" opens the list.')}
    </div>
    <div class="row" style="margin-top:26px">
      <div class="cell"><div class="row" style="gap:18px;align-items:flex-end">${['l', 'm', 's', 'xs'].map(s => `<div class="cell" style="align-items:flex-start;padding-left:9px">${tile('wildfire', { have: 1, need: 2, size: s })}<div class="cap" style="max-width:90px">${{ l: 'L 56 · spare', m: 'M 40 · panes', s: 'S 28 · offer cards', xs: 'XS 22 · spare' }[s]}</div></div>`).join('')}</div></div>
      <div class="cell"><div class="row" style="gap:12px;padding-left:4px">${mat('ember_orb', { self: 'ember_orb' })}${mat('tide_orb', { owned: ['tide_orb'] })}${mat('gale_orb')}${mat('earth_orb')}${mat('cracked_sword')}</div>
        <div class="cap" style="max-width:420px">Materials in a recipe: the sigil being read (cyan ring), held this run (<b>tick</b>), seen but not held, never seen (silhouette), a cursed piece (red edge).</div></div>
    </div>`;
  }

  // ----------------------------------------------------------------- page
  const sec = (n, title, where, lede, body) => `<section class="sec" id="s${n}"><h2><span class="n">${String(n).padStart(2, '0')}</span>${title}<span class="where">${where}</span></h2>${lede ? `<p class="lede">${lede}</p>` : ''}${body}</section>`;
  const cell = (html, cap, screen) => `<div class="cell">${screen ? `<div class="frame"><span class="tag-screen">${screen}</span>${html}</div>` : html}${cap ? `<div class="cap">${cap}</div>` : ''}</div>`;

  const html = `
  <div class="board-head"><h1>Sigil fusions</h1><span class="kicker">on every sigil info pane · mockups</span></div>

  ${sec(0, 'The rules and the numbers', 'data: assets/data/rogue/sigils/*.json · upstream: tools/sigils/relics.json', '', `
    <div class="rules">
      <ol>
        <li>Every sigil info pane shows a <b>fusion tile</b> for each fusion the sigil is a material of.</li>
        <li>The tile is the fusion's icon: <b>blacked out</b> until the player has seen that fusion, <b>in colour</b> once they have.</li>
        <li>Its badge, <b>top left</b>, is <b>X/Y</b>: materials held this run / materials the fusion needs. Grey at 0, cyan when some are held, lime when the sigil on offer would finish it.</li>
        <li><b>Seen is profile wide</b>: kept in <b>rogue/profile.json</b> beside Challenge levels, so it carries over every run and every save slot.</li>
        <li>A sigil counts as seen when its face is shown: owned, made, in the shop, in an offer or pick, a duelist's starting relic, an opponent's sigil. A silhouette never makes it seen.</li>
        <li>Focusing a tile (RS on a pad, hover with a mouse) shows its <b>recipe</b> in the pane's text box: every material, each blacked out until seen, ticked if held. An unseen fusion keeps its name and effect hidden ("???").</li>
        <li>A fused sigil's own pane adds <b>Made from</b>; Attribute Mutation and Unstable DNA also get a tile, as materials of Genetic Override.</li>
      </ol>
      <div class="nums">
        <div class="num hot"><b>3</b><span>most fusions one sigil feeds (Ember Orb: Four Elements, Wildfire, Inferno Crown). The tile row is sized for 3; a 4th would show "+1".</span></div>
        <div class="num hot"><b>8</b><span>most materials in a fusion (Unstable DNA). A recipe lays out 8 S tiles on one row in the narrowest pane (the run's text box).</span></div>
        <div class="num"><b>85</b><span>fusions in upstream; 40 ported so far. 216 sigils are materials: 197 of one fusion, 18 of two, 1 of three.</span></div>
        <div class="num"><b>2–8</b><span>materials a fusion takes: 35 take 2, 40 take 3, 8 take 4, Attribute Mutation 6, Unstable DNA 8.</span></div>
        <div class="num"><b>1</b><span>fusion made of fusions: Genetic Override (Attribute Mutation + Unstable DNA).</span></div>
        <div class="num"><b>26</b><span>fusions take a cursed piece, so cursed sigils show tiles too (red-edged material).</span></div>
        <div class="num"><b>22</b><span>of the 85 fusion icons are square art with no transparency: blacked out, they'd be plain squares, so they get a "?" over a darkened image.</span></div>
      </div>
    </div>`)}

  ${sec(1, 'The fusion tile', 'one component, four sizes', 'Badge in the top-left corner, a skewed plate like the shop\'s price tags. A tile never names an unseen fusion: hovering one says "???".', states())}

  ${sec(2, 'Run screen · SIGIL INFO', 'ui/src/screens/rogue/sigils.rs · sigil_info()', 'Tiles sit in SIGIL INFO\'s header, right of the label, so the box keeps its height (INFO_H 130) and the rows above don\'t jump. RS (or hover) moves onto the tiles; the text box shows the focused one\'s recipe instead of the sigil\'s text. The run holds Warrior Blade, Ember Orb, Tide Orb and Dragon Crest.', `
    <div class="row">
      ${cell(column('ember_orb'), 'Ember Orb: 3 fusions, the most any sigil has. Four Elements never seen (silhouette, 2/4: Ember + Tide held); Wildfire seen (colour, 1/2); Inferno Crown never seen (1/2).', 'Run hub')}
      ${cell(column('ember_orb', { focusFusion: 'four_elements' }), 'RS onto Four Elements: its recipe. Never seen, so "???" and no effect; Gale Orb never seen either, so it is blacked out too.', 'Run hub · tile focused')}
    </div>
    <div class="row" style="margin-top:28px">
      ${cell(runInfo('ember_orb', { focusFusion: 'wildfire' }), 'Wildfire focused: seen before, so its name and effect show. Lightning Fire is seen, not held.')}
      ${cell(runInfo('attribute_mutation', { made: true, owned: ['attribute_mutation'] }), 'A fused sigil: its effect, then Made from (6 here; up to 8). Its own tile: Genetic Override, a fusion of fusions (1/2, never seen).')}
    </div>
    <div class="row" style="margin-top:28px">
      ${cell(runInfo('beast_fang'), 'A sigil in no fusion: no tiles, no RS hint. The pane is as today.')}
    </div>`)}

  ${sec(3, 'Shop · sigil inspect', 'ui/src/screens/rogue/shop.rs · sigil panel', 'The fusion tiles sit beside the hero (stacked in the top-right corner), so the description keeps its size. Counts include this sigil once bought (what is left after buying it); lime when buying it fuses them. RS focuses a tile and the text box shows its recipe, as on the run screen.', `
        <div class="row">
      ${cell(shopA('ember_orb', ['warrior_blade', 'lightning_fire']), 'Ember Orb, 3 fusions (the most): stacked in the top-right corner, about the hero\'s height. Wildfire fuses on buying (lime); Four Elements and Inferno Crown never seen.', 'Shop')}
      ${cell(shopA('ember_orb', ['warrior_blade', 'lightning_fire'], 'four_elements'), 'RS onto Four Elements: its recipe takes the text box (Ember Orb ringed as the one being bought).', 'Shop · focused')}
      ${cell(shopA('dark_orb', ['warrior_blade', 'light_orb', 'dragon_crest']), 'Dark Orb, 1 fusion: Chaos Orb, seen, fuses on buying.', 'Shop')}
      ${cell(shopA('beast_fang', ['dragon_crest']), 'No fusions: the corner is empty; the panel as today.', 'Shop')}
    </div>
`)}

  ${sec(4, 'Choose a duelist · starting relic', 'ui/src/screens/rogue/character.rs', 'No run yet: the badge counts the relic itself as held (1/Y). Tiles sit on the STARTING RELIC header, as on SIGIL INFO.', `
    <div class="row">
      ${cell(relic('magician_staff'), 'Yami Yugi: Magician Staff → Immortal Dark Magic, never seen (1/4).', 'Character select')}
      ${cell(relic('dragon_crest'), 'Seto Kaiba: Dragon Crest → My Pride and Soul, seen in an earlier run (1/4, colour).', 'Character select')}
    </div>`)}

  ${sec(5, 'Choose your opponent · their sigil', 'ui/src/screens/rogue/path.rs · SIGIL INFO modal', 'An opponent\'s shop boost or a Shadow Duelist\'s sigil. Counts are your run\'s, so you can see a shop boost that would finish a fusion before you pick the duel.', `
    <div class="row">
      ${cell(pathModal('ember_orb', RUN, `${ico('bolt')}Shop boost · in the shop after you beat <b>Tristan Taylor</b>`), 'Ember Orb as a shop boost: all three fusions, named.', 'Path')}
      ${cell(pathModal('earth_orb', RUN, `${ico('skull', '')}Shadow Duelist's sigil · <b>Bandit Keith</b>`), 'Earth Orb: Four Elements (2/4) and Gaia\'s Bulwark, which takes a cursed piece (Barbarian\'s Rage); neither seen yet.', 'Path')}
    </div>`)}

  ${sec(6, 'Choose a cursed sigil', 'ui/src/screens/rogue/choose.rs', 'Cursed pieces are materials of 26 fusions. Each offer card shows its first fusion tile top left (opposite the skull); the info box lists them all. You hold Warrior Blade, Demonic Sword and Merchant Urn.', `
    <div class="row">
      ${cell(cursedPick('cracked_sword', ['warrior_blade', 'demonic_sword', 'merchant_urn']), 'Cracked Sword finishes Masterwork Blade (3/3 once taken): lime. Loaded Purse: Bottomless Purse 1/3. Blood Crown is in no fusion: no tile.', 'Cursed pick')}
    </div>`)}

  ${sec(7, 'Sigil offers · Relic Picker and the like', 'ui/src/screens/rogue/choice.rs · sigil_offer()', 'S tiles along the bottom of each 300×300 offer card.', `
    <div class="row">
      ${cell(offer3(['light_orb', 'tide_orb', 'beast_fang'], 'light_orb', ['dark_orb', 'ember_orb']), 'Light Orb finishes Chaos Orb (lime). Tide Orb feeds Four Elements (1/4, unseen) and Maelstrom (0/2, unseen). Beast Fang is in no fusion.', 'Choice')}
    </div>`)}

  ${sec(8, 'Max cases', 'Unstable DNA · Genetic Override', 'The biggest recipe (8) in the run\'s text box at S size, one row; and the fusion made of fusions.', `
    <div class="row">
      ${cell(`<div class="plate info" style="width:556px">
        <div class="ihead">${ico('info')}<span class="label">Sigil info</span><span class="hint">${key('RS')} fusions</span><div class="fz-row tight">${tile('attribute_mutation', { owned: ['dna_rewrite', 'fire_transplant', 'water_transplant'] })}${tile('unstable_dna', { owned: ['dna_rewrite', 'fire_transplant', 'water_transplant'], focus: true })}</div></div>
        <div class="ibody"><div class="sq">${img('fire_transplant')}</div><div class="txt"><span class="bold">Fire Transplant</span><div class="tbox muted">${recipe('unstable_dna', { owned: ['dna_rewrite', 'fire_transplant', 'water_transplant'], self: 'fire_transplant' })}</div></div></div></div>`,
        'Fire Transplant feeds Attribute Mutation (2/6, seen) and Unstable DNA (3/8, focused). 8 materials fit one row (no "+" past 4). Kindred Bond never seen.')}
      ${cell(runInfo('attribute_mutation', { focusFusion: 'genetic_override', owned: ['attribute_mutation'] }), 'Genetic Override from Attribute Mutation: its materials are fusions, shown the same way.')}
    </div>`)}

  ${sec(9, 'Everywhere a sigil is described', 'what gets tiles', '', `
    <table class="where">
      <tr><th>Screen</th><th>File</th><th>Shows</th><th>Counts</th></tr>
      <tr><td>Run hub · SIGIL INFO</td><td>rogue/sigils.rs</td><td class="y">M tiles in header · recipe on RS · Made from</td><td>run</td></tr>
      <tr><td>Shop · sigil inspect</td><td>rogue/shop.rs</td><td class="y">tiles stacked in the top-right corner, lime if buying fuses · recipe on RS</td><td>run + this one</td></tr>
      <tr><td>Shop · sigil tiles (stock row)</td><td>rogue/shop.rs</td><td class="y">lime corner pip when buying it fuses (optional)</td><td>run + this one</td></tr>
      <tr><td>Choose a duelist · starting relic</td><td>rogue/character.rs</td><td class="y">M tiles on the header</td><td>the relic (1/Y)</td></tr>
      <tr><td>Path · SIGIL INFO modal (shop boost, Shadow Duelist)</td><td>rogue/path.rs</td><td class="y">Fuses into: M named rows</td><td>run</td></tr>
      <tr><td>Choose a cursed sigil</td><td>rogue/choose.rs</td><td class="y">S tile on each card · named rows in the info box</td><td>run + this one</td></tr>
      <tr><td>Sigil offers (Relic Picker …)</td><td>rogue/choice.rs</td><td class="y">S tiles on each card</td><td>run + this one</td></tr>
      <tr><td>Duel · sigil drawer</td><td>duel/panels.rs</td><td>none: a duel is no time to plan fusions</td><td>—</td></tr>
      <tr><td>Trunk · card detail (boosting sigils)</td><td>trunk/mod.rs</td><td>none: 20px rows about the card, not the sigil</td><td>—</td></tr>
      <tr><td>Run end · sigils owned</td><td>rogue/end.rs</td><td>none: icons only, no info pane</td><td>—</td></tr>
      <tr><td>Fusion moment</td><td>sigil_fusion.rs</td><td>marks the fusion seen; a NEW tag the first time</td><td>—</td></tr>
    </table>`)}

  ${sec(10, 'Storing seen', 'core/src/rogue/challenge.rs · Profile', 'One set on the profile, written with the Challenge levels. Run code adds to it; panes only read it.', `
    <div class="row">
      <pre class="code"><span class="c">// rogue/profile.json, beside the save slots: outlives runs and slots.</span>
<span class="k">pub struct</span> <span class="t">Profile</span> {
    <span class="c">// ... each duelist's Challenge levels beaten ...</span>
    <span class="c">/// Sigils whose face has been shown (any run, any slot).</span>
    <span class="c">/// A fusion tile is in colour only for these.</span>
    #[serde(default)]
    <span class="k">pub</span> seen_sigils: <span class="t">BTreeSet</span>&lt;<span class="t">String</span>&gt;,
}

<span class="c">// Marked seen when shown: owned/made, shop stock rolled, an offer or</span>
<span class="c">// cursed pick rolled, a starting relic on character select, an</span>
<span class="c">// opponent's sigil revealed. Old profiles: seed from every slot's</span>
<span class="c">// owned sigils on first load.</span></pre>
      <div class="cell" style="max-width:520px">
        <div class="cap">Seen is not "made": a fusion offered by Relic Picker, or an opponent's starting relic, is seen without being made. That keeps the chase (silhouettes) but lets players learn a fusion's look without owning it.</div>
        <div class="cap">Held (X) is per run; seen is per profile. A new save slot starts with 0/Y badges but keeps every colour.</div>
        <div class="cap">The first time a fusion is made, the fusion moment can flash <span class="newseen">${ico('visibility')}NEW</span> on it.</div>
      </div>
    </div>`)}
  `;
  document.getElementById('board').innerHTML = html;

  const imgs = [...document.images].map(i => i.complete ? null : new Promise(r => { i.onload = i.onerror = r; }));
  Promise.all([document.fonts.ready, ...imgs]).then(() => { document.documentElement.dataset.ready = '1'; });
})();
