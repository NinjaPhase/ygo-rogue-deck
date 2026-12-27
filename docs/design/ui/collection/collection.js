// Collection: the mockup board, and Rogue Mode's achievements (Spirit Mode's
// tabs and achievements are in spirit.js).
// Duelists, unlock wording, feats and Challenge levels are the game's own
// (assets/data/rogue/characters/*.json, core/src/rogue/feats.rs,
// core/src/rogue/challenge.rs); sigil counts are assets/data/rogue/sigils.
// Achievement names and the profile's progress are made up, to show every
// state.
(function () {
  const PORT = '../../../../assets/img/duelists/';
  // The game's icons are drawn by codepoint from a subset font
  // (ui/src/widgets/cy.rs): the mockup uses only icons it already has.
  const CP = { add_circle: 0xe147, back_hand: 0xe764, bolt: 0xea0b, emoji_events: 0xe71a, flag: 0xe153, help: 0xe887, inventory_2: 0xe1a1, keyboard_double_arrow_right: 0xeac9, layers: 0xe53b, local_fire_department: 0xef55, north_east: 0xf1e1, person: 0xe7fd, replay: 0xe042, style: 0xe41d, target: 0xe719, whatshot: 0xe80e, arrow_back: 0xe5c4, auto_awesome: 0xe65f, casino: 0xeb40, category: 0xe574, check: 0xe5ca, crown: 0xecb3, diamond: 0xead5, trophy: 0xe71a, favorite: 0xe87d, flare: 0xe3e4, group: 0xe7ef, heart_broken: 0xeac2, lock: 0xe897, lock_open: 0xe898, logout: 0xe9ba, menu_book: 0xea19, military_tech: 0xea3f, monetization_on: 0xe263, remove_circle: 0xe15c, science: 0xea4b, sell: 0xf05b, settings: 0xe8b8, shield: 0xe9e0, shopping_bag: 0xf1cc, skull: 0xf89a, stacks: 0xf500, star: 0xe838, swords: 0xf889, sync: 0xe627, trending_up: 0xe8e5, visibility: 0xe8f4, workspace_premium: 0xe7af };
  const ico = (n, cls = '') => {
    if (!CP[n]) throw new Error(`icon ${n} is not in the game's font`);
    return `<span class="ico ${cls}">${String.fromCodePoint(CP[n])}</span>`;
  };
  const key = (k, c = '') => `<span class="key ${c}">${k}</span>`;
  const pimg = file => `<img src="${PORT}${encodeURIComponent(file)}" alt="">`;

  // ------------------------------------------------------------------ data
  // [id, name, portrait, how they unlock (the game's `unlock` text), status]
  const DUELISTS = [
    ['yami_yugi', 'Yami Yugi', 'YamiYugi.png', null],
    ['seto_kaiba', 'Seto Kaiba', 'SetoKaiba.png', null],
    ['joey_wheeler', 'Joey Wheeler', 'JoeyWheeler.png', { won_as: 'yami_yugi' }],
    ['mai_valentine', 'Mai Valentine', 'MaiValentine.png', { won_as: 'seto_kaiba' }],
    ['bandit_keith', 'Bandit Keith', 'BanditKeith.png', { won_as: 'joey_wheeler' }],
    ['lumis_and_umbra', 'Lumis and Umbra', 'LumisandUmbra.png', { won_as: 'mai_valentine' }],
    ['yami_bakura', 'Yami Bakura', 'YamiBakura.png', { won_as: 'bandit_keith' }],
    ['maximillion_pegasus', 'Maximillion Pegasus', 'MaximillionPegasus.png', { won_as: 'lumis_and_umbra' }],
    ['rex_raptor', 'Rex Raptor', 'RexRaptor.png', { won_as: 'yami_bakura' }],
    ['bonz', 'Bonz', 'Bonz.png', { won_as: 'maximillion_pegasus' }],
    ['weevil_underwood', 'Weevil Underwood', 'WeevilUnderwood.png', { won_as: 'rex_raptor' }],
    ['yami_marik', 'Yami Marik', 'YamiMarik.png', { won_as: 'bonz' }],
    ['tristan_taylor', 'Tristan Taylor', 'TristanTaylor.png', { won_as: 'weevil_underwood' }],
    ['yugi_muto', 'Yugi Muto', 'YugiMuto.png', { won_as: 'yami_marik' }],
    ['ishizu_ishtar', 'Ishizu Ishtar', 'IshizuIshtar.png', { won_as: 'tristan_taylor' }],
    ['odion', 'Odion', 'Odion.png', { won_as: 'yugi_muto' }],
    ['espa_roba', 'Espa Roba', 'EspaRoba.png', { won_as: 'ishizu_ishtar' }],
    ['arkana', 'Arkana', 'Arkana.png', { won_as: 'odion' }],
    ['mako_tsunami', 'Mako Tsunami', 'MakoTsunami.png', { won_as: 'espa_roba' }],
    ['duke_devlin', 'Duke Devlin', 'Duke.png', { feat: 'dice_and_coins' }],
    ['noah_kaiba', 'Noah Kaiba', 'NoahKaiba.png', { feat: 'six_attributes' }],
    ['paradox_brothers', 'Paradox Brothers', 'ParadoxBrothers.png', { feat: 'tribute_roster' }],
    ['tea_gardner', 'Téa Gardner', 'TéaGardner.png', { feat: 'ten_thousand_lp' }],
    ['solomon_muto', 'Solomon Muto', 'SolomonMuto.png', { feat: 'singles_bought' }],
    ['mokuba_kaiba', 'Mokuba Kaiba', 'MokubaKaiba.png', { feat: 'max_gold' }],
    ['rebecca_hawkins', 'Rebecca Hawkins', 'RebeccaHawkins.png', { feat: 'singleton_win' }],
    ['serenity_wheeler', 'Serenity Wheeler', 'SerenityWheeler.png', { feat: 'clutch_boss' }],
    ['marik_ishtar', 'Marik Ishtar', 'MarikIshtar.png', { feat: 'two_rituals' }],
    ['anubis', 'Anubis', 'Anubis.png', { feat: 'five_banished' }],
    ['shadi', 'Shadi', 'Shadi.png', { feat: 'fusion_win' }],
    ['panik', 'PaniK', 'PaniK.png', { feat: 'sixty_win' }],
    ['dartz', 'Dartz', 'Dartz.png', { feat: 'relic_variety' }],
    ['rafael', 'Rafael', 'Rafael.png', { feat: 'relicless_shop' }],
    ['ryou_bakura', 'Ryou Bakura', 'RyouBakura.png', { feat: 'normal_win' }],
    ['copycat', 'Copycat', 'Copycat.png', { level: 5 }],
    ['dueling_engine', 'Dueling Engine', 'DuelEngine.png', 'soon'],
  ];
  const DU = Object.fromEntries(DUELISTS.map(d => [d[0], d]));

  // [metric, achievement name, icon, target, the game's unlock wording]
  const FEATS = [
    ['dice_and_coins', 'Games of Chance', 'casino', 10, 'Roll 10 dice and toss 10 coins'],
    ['six_attributes', 'Full Spectrum', 'category', 1, 'Win a duel with all six monster Attributes represented in your Main Deck'],
    ['tribute_roster', 'Heavy Hitters', 'crown', 1, 'Win a duel with 6 or 7 Level 5+ monsters in your Main Deck'],
    ['ten_thousand_lp', 'Overflowing', 'favorite', 1, 'Win a duel with 10,000 or more LP'],
    ['singles_bought', 'Regular Customer', 'shopping_bag', 50, 'Buy 50 single cards across runs'],
    ['max_gold', 'Deep Pockets', 'monetization_on', 300, 'Hold 300 coins at once'],
    ['singleton_win', 'One of Each', 'star', 1, 'Win a duel with no duplicate cards in your Main Deck'],
    ['clutch_boss', 'Last Stand', 'heart_broken', 1, 'Beat a boss with 500 LP or less remaining before healing'],
    ['two_rituals', 'Double Rite', 'auto_awesome', 1, 'Summon 2 or more Ritual Monsters in one duel'],
    ['five_banished', 'Into the Void', 'remove_circle', 1, 'Win a duel with 5 or more banished cards'],
    ['fusion_win', 'Fused Victory', 'sync', 1, 'Win a duel after summoning a Fusion Monster'],
    ['sixty_win', 'Sixty-Card Wall', 'stacks', 1, 'Win a duel with a 60-card Main Deck'],
    ['relic_variety', 'Hoarder', 'diamond', 6, 'Own six different relics at once'],
    ['relicless_shop', 'Window Shopper', 'sell', 1, 'Beat a run without buying any relics'],
    ['normal_win', 'Pure Beatdown', 'swords', 1, 'Win a duel with only monsters in your Main Deck (no Spells or Traps)'],
  ];
  // core/src/rogue/challenge.rs CHALLENGE_LEVELS
  const LEVELS = [
    'No modifiers',
    'All enemies start with 8000 LP',
    'Amplified Boss Curses',
    'Duel coin rewards reduced by 25%',
    'Start with 4000 LP; between-duel healing capped at 4000 LP',
    'Opponents receive a thematic combat relic',
    'Start with a chosen curse. Curses persist through every duel; each boss adds one.',
  ];
  // 390 sigils, 85 of them fusions, 56 cursed (assets/data/rogue/sigils)
  const SIGILS = [
    ['seen_50', 'Sigil Spotter', 'visibility', 'seen', 50, 'See 50 different sigils'],
    ['seen_150', 'Sigil Scholar', 'visibility', 'seen', 150, 'See 150 different sigils'],
    ['seen_300', 'Sigil Archivist', 'menu_book', 'seen', 300, 'See 300 different sigils'],
    ['seen_all', 'The Whole Archive', 'workspace_premium', 'seen', 390, 'See every sigil'],
    ['fusions_all', 'Fusion Theorist', 'science', 'fusions', 85, 'See every fusion sigil'],
    ['cursed_all', 'Cursed Knowledge', 'skull', 'cursed', 56, 'See every cursed sigil'],
  ];

  // ------------------------------------------------------------------ the made-up profile
  const P = {
    // Profile::character_levels: the highest Challenge level won as each
    levels: { yami_yugi: 3, seto_kaiba: 5, joey_wheeler: 2, mai_valentine: 1, bandit_keith: 0, lumis_and_umbra: 0, yami_bakura: 0, maximillion_pegasus: 0 },
    // Profile::feats
    feats: { dice_and_coins: 10, dice_rolled: 14, coins_tossed: 10, tribute_roster: 1, clutch_boss: 1, fusion_win: 1, singles_bought: 31, max_gold: 214, relic_variety: 4 },
    seen: 147, fusions: 12, cursed: 21,
    // earned and not looked at yet
    fresh: new Set(['feat:clutch_boss']),
  };
  const won = id => P.levels[id] !== undefined;
  const top = Math.max(...Object.values(P.levels));
  const unlocked = id => {
    const r = DU[id][3];
    if (r === 'soon') return false;
    if (!r) return true;
    if (r.won_as) return won(r.won_as);
    if (r.feat) return (P.feats[r.feat] || 0) >= FEATS.find(f => f[0] === r.feat)[3];
    if (r.level !== undefined) return top >= r.level;
  };
  const opensBy = rule => DUELISTS.find(d => d[3] && d[3] !== 'soon' && Object.entries(rule).every(([k, v]) => d[3][k] === v));

  // ------------------------------------------------------------------ every achievement
  // {id, cat, name, icon|lv, desc, have, need, reward: duelist row}
  const ACH = [];
  for (const d of DUELISTS) {
    if (d[3] === 'soon') continue;
    ACH.push({ id: `duel:${d[0]}`, cat: 'duelists', name: d[1], desc: `Win a run as ${d[1]}`, have: won(d[0]) ? 1 : 0, need: 1, duelist: d, reward: opensBy({ won_as: d[0] }), open: unlocked(d[0]) });
  }
  for (const f of FEATS) {
    ACH.push({ id: `feat:${f[0]}`, cat: 'feats', name: f[1], icon: f[2], desc: f[4], have: Math.min(P.feats[f[0]] || 0, f[3]), need: f[3], reward: opensBy({ feat: f[0] }), metric: f[0] });
  }
  LEVELS.forEach((m, lv) => {
    ACH.push({ id: `lv:${lv}`, cat: 'challenge', name: `Challenge Lv. ${lv}`, lv, desc: lv ? m : 'Win a run', have: top >= lv ? 1 : 0, need: 1, reward: opensBy({ level: lv }), mod: m });
  });
  for (const s of SIGILS) {
    ACH.push({ id: `sig:${s[0]}`, cat: 'sigils', name: s[1], icon: s[2], desc: s[5], have: Math.min(P[s[3]], s[4]), need: s[4], pool: s[3] });
  }
  const A = Object.fromEntries(ACH.map(a => [a.id, a]));
  const done = a => a.have >= a.need;
  const CATS = [
    ['duelists', 'Duelists', 'group'],
    ['feats', 'Feats', 'military_tech'],
    ['challenge', 'Challenge', 'shield'],
    ['sigils', 'Sigils', 'flare'],
  ];
  const inCat = c => ACH.filter(a => a.cat === c);
  const nDone = list => list.filter(done).length;

  // The frame every tab shares.
  const TABS = [['spirits', 'Spirits', 'auto_awesome'], ['sigils', 'Sigils', 'flare'], ['ach', 'Achievements', 'trophy']];
  const keyOf = k => key(k, { A: 'a', B: 'b', X: 'x', Y: 'y' }[k] || '');
  const frame = ({ tab, sub, body, ctl }) => `<div class="scr">
      <div class="s-head">${ico('workspace_premium', 'big')}<h1>Collection</h1><span class="sub">${sub}</span>
        <div class="back">${ico('arrow_back')}BACK</div></div>
      <div class="tabs">${key('LT')}${TABS.map(([id, n, i]) => `<div class="tab ${id === tab ? 'on' : ''}">${ico(i)}${n}</div>`).join('')}${key('RT')}</div>
      <div class="body">${body}</div>
      <div class="ctl">${[...ctl, ['B', 'Back']].map(([k, n]) => `<span class="k">${keyOf(k)}${n}</span>`).join('')}</div>
    </div>`;

  // ------------------------------------------------------------------ pieces
  const bar = (have, need, gold) => `<div class="bar ${gold ? 'gold' : ''}"><i style="width:${Math.round(100 * have / need)}%"></i></div>`;
  const SP = window.SPIRIT({ ico, key, bar, frame });
  const isNew = a => P.fresh.has(a.id) || SP.P.fresh.has(a.id);
  const state = a => done(a) ? 'earned' : a.have > 0 ? 'prog' : 'locked';
  const med = (a, extra = '') => {
    const s = state(a);
    const inner = a.lv !== undefined ? `<span class="lv">${a.lv}</span>` : ico(a.icon);
    return `<div class="med ${s === 'locked' && a.need > 1 ? '' : s} ${isNew(a) ? 'new' : ''} ${extra}">${inner}</div>`;
  };
  const rewardMini = a => a.reward ? `<div class="rw ${unlocked(a.reward[0]) ? '' : 'lock'}">${pimg(a.reward[2])}</div>` : '';
  // A hidden achievement not earned yet gives nothing away.
  const veil = a => a.hidden && !done(a) ? { ...a, name: '???', icon: 'help', desc: 'A hidden achievement. It is shown once you earn it', veiled: true } : a;
  const tile = (a, focus) => {
    const s = state(a), fresh = isNew(a);
    const ft = done(a)
      ? `<span class="ok">${ico('check')}EARNED</span>`
      : a.veiled ? '<span class="hid">HIDDEN</span>'
      : a.need > 1 ? `${bar(a.have, a.need)}<span class="v">${a.have}/${a.need}</span>` : `${bar(0, 1)}<span class="v">0/1</span>`;
    return `<div class="ach ${s} ${fresh ? 'new' : ''} ${focus ? 'focus' : ''}">
      ${fresh ? '<span class="newtag">NEW</span>' : ''}${med(a)}
      <div class="nm">${a.name}</div><div class="ft">${ft}</div>${rewardMini(a)}</div>`;
  };
  const ring = (have, need) => {
    const r = 26, c = 2 * Math.PI * r, f = have / need;
    return `<svg width="64" height="64" viewBox="0 0 64 64"><circle cx="32" cy="32" r="${r}" fill="none" stroke="rgba(25,240,255,.15)" stroke-width="6"/>
      <circle cx="32" cy="32" r="${r}" fill="none" stroke="#ffd34d" stroke-width="6" stroke-dasharray="${c * f} ${c}" transform="rotate(-90 32 32)" style="filter:drop-shadow(0 0 4px rgba(255,211,77,.7))"/>
      <text x="32" y="37" text-anchor="middle" fill="#e6fbff" font-family="Orbitron" font-weight="800" font-size="14">${Math.round(100 * f)}%</text></svg>`;
  };
  const MODES = { spirit: [SP.CATS, SP.ACH], rogue: [CATS, ACH] };
  const modeOf = c => c.startsWith('sp_') ? 'spirit' : 'rogue';
  const rail = cur => {
    const m = modeOf(cur), [cats, all] = MODES[m];
    return `<div class="rail">
    <div class="switch"><div class="${m === 'spirit' ? 'on' : ''}">Spirit</div>${key('X', 'x')}<div class="${m === 'rogue' ? 'on' : ''}">Rogue</div></div>
    <div class="ring plate">${ring(nDone(all), all.length)}<div class="t"><b>${nDone(all)}/${all.length}</b><span>${m} Mode</span></div></div>
    <div class="cats">${cats.map(([c, n, i]) => {
      const l = all.filter(a => a.cat === c), d = nDone(l), fresh = l.some(isNew);
      return `<div class="cat ${c === cur ? 'on' : ''} ${d === l.length ? 'done' : ''}">${fresh ? '<span class="newtag newdot">NEW</span>' : ''}
        <div class="h">${ico(i)}${n}<span class="c"><b>${d}</b>/${l.length}</span></div>${bar(d, l.length, true)}</div>`;
    }).join('')}</div>
    <div class="rule">Every save slot and every run counts.</div></div>`;
  };
  const status = a => {
    const s = state(a);
    if (s === 'earned') return `<span class="st earned">${ico('check')}Earned</span>`;
    if (a.veiled) return `<span class="st locked">${ico('lock')}Hidden</span>`;
    if (s === 'prog') return `<span class="st prog">${ico('trending_up')}In progress</span>`;
    return `<span class="st locked">${ico('lock')}Not yet</span>`;
  };
  const rewardBox = d => {
    if (!d) return '';
    const open = unlocked(d[0]);
    return `<div class="sect">Reward</div><div class="reward ${open ? '' : 'lock'}"><div class="pic">${pimg(d[2])}</div>
      <div><div class="k">${open ? 'Unlocked duelist' : 'Unlocks duelist'}</div><div class="v ${open ? 'gold' : ''}">${open ? d[1] : '???'}</div></div>${ico(open ? 'check' : 'lock', 'r')}</div>`;
  };
  const progress = a => done(a)
    ? `<div class="big gold"><b>${a.need > 1 ? `${a.need}/${a.need}` : 'DONE'}</b></div>`
    : `<div class="big"><b>${a.have}</b><span>/ ${a.need}</span></div>${bar(a.have, a.need)}`;

  function detail(a) {
    if (a.spirit) {
      const n = a.spiritReward, ok = SP.open(a.spirit);
      return `<div class="det plate"><div class="sgbig">${SP.cut(a.spirit).replace('<img', '<img style="height:134px"')}</div>
        <div><div class="nm">${a.name}</div>${status(a)}</div><div class="tbox">${a.desc}.</div>
        ${n ? `<div class="sect">Reward</div><div class="reward ${SP.open(n) ? '' : 'lock'}"><div class="pic sp">${SP.cut(n)}</div><div><div class="k">${SP.open(n) ? 'Unlocked Spirit' : 'Unlocks Spirit'}</div><div class="v ${SP.open(n) ? 'gold' : ''}">${SP.open(n) ? n.name : '???'}</div></div>${ico(SP.open(n) ? 'check' : 'lock', 'r')}</div>` : ''}</div>`;
    }
    if (a.cat === 'duelists') {
      const d = a.duelist, lv = P.levels[d[0]];
      const next = lv === undefined ? 0 : Math.min(lv + 1, 6);
      return `<div class="det plate">
        <div class="portbig">${pimg(d[2])}<div class="lbl"><div class="nm">${d[1]}</div>${status(a)}</div></div>
        <div class="tbox">${a.desc.replace(/\.$/, '')}.</div>
        <div class="sect">Challenge levels won</div>
        <div class="lvrow">${LEVELS.map((_, i) => `<div class="${lv !== undefined && i <= lv ? 'on' : i === next ? 'next' : ''}">${i}<small>LV</small></div>`).join('')}</div>
        <div class="fine">Best: <b>Lv. ${lv}</b>. Loadout II ${lv >= 2 ? '<b>open</b>' : 'opens at Lv. 2'}. Next: <b>Lv. ${next}</b>, ${LEVELS[next].toLowerCase()}.</div>
        ${rewardBox(a.reward)}</div>`;
    }
    let extra = '';
    if (a.rank) extra = `<div class="fine">Best Rank reached in a Duel, in any run.</div>`;
    if (a.metric === 'dice_and_coins') extra = `<div class="fine">Dice rolled <b>${P.feats.dice_rolled}</b> · coins tossed <b>${P.feats.coins_tossed}</b> (the smaller counts).</div>`;
    if (a.metric === 'singles_bought') extra = `<div class="fine">Singles bought in the Rogue shop, added up across runs. <b>19 to go.</b></div>`;
    if (a.metric === 'clutch_boss') extra = `<div class="fine">Earned in a Shadow Duel against <b>Pegasus</b>, Round 4 (Seto Kaiba run).</div>`;
    if (a.cat === 'challenge') extra = `<div class="fine">${a.lv ? `Modifier: <b>${a.mod.replace(/\.$/, '')}</b>. Each level keeps the ones below it.` : 'Any duelist, any level.'}<br>Best so far: <b>Lv. ${top}</b> with Seto Kaiba. Won at Lv. ${a.lv}+ by <b>${Object.values(P.levels).filter(l => l >= a.lv).length}</b> of 35 duelists.</div>`;
    if (a.pool) {
      const n = { seen: 390, fusions: 85, cursed: 56 }[a.pool];
      const cells = Array.from({ length: n }, (_, i) => `<i class="${i < a.have ? 'on' : ''}"></i>`).join('');
      extra = `<div class="fine">A sigil is seen once its picture has been shown: owned, in a shop, offered, or an opponent's.</div><div class="mosaic">${cells}</div>`;
    }
    return `<div class="det plate">
      <div class="top">${med(a)}<div><div class="nm">${a.name}</div>${status(a)}</div></div>
      <div class="tbox">${a.desc.replace(/\.$/, '')}.</div>
      ${a.veiled ? '' : `<div class="sect">Progress</div>${progress(a)}`}${extra}
      ${rewardBox(a.reward)}</div>`;
  }

  function portraitTile(d, focus) {
    if (d[3] === 'soon') return `<div class="pt soon">${pimg(d[2])}<div class="sn">COMING<br>SOON</div></div>`;
    const a = A[`duel:${d[0]}`], lv = P.levels[d[0]];
    const cls = won(d[0]) ? 'earned' : unlocked(d[0]) ? 'open' : 'locked';
    const pips = LEVELS.map((_, i) => `<i class="${lv !== undefined && i <= lv ? 'on' : ''}"></i>`).join('');
    return `<div class="pt ${cls} ${focus ? 'focus' : ''}">${pimg(d[2])}${cls === 'locked' ? ico('lock', 'lk') : ''}
      ${P.fresh.has(a.id) ? '<span class="newtag">NEW</span>' : ''}<div class="pips">${pips}</div></div>`;
  }

  const spiritTile = (a, focus) => `<div class="spa ${state(a)} ${focus ? 'focus' : ''}">${SP.cut(a.spirit)}<div class="n">${a.name}${ico(done(a) ? 'trophy' : SP.open(a.spirit) ? 'lock_open' : 'lock')}</div></div>`;
  function screen(cat, focusId) {
    const [cats, all] = MODES[modeOf(cat)], list = all.filter(a => a.cat === cat).map(veil), name = cats.find(c => c[0] === cat)[1];
    const on = a => a.id === focusId;
    const grid = cat === 'duelists'
      ? `<div class="ports">${DUELISTS.map(d => portraitTile(d, `duel:${d[0]}` === focusId)).join('')}</div>`
      : cat === 'sp_spirits' ? `<div class="tiles tall">${list.map(a => spiritTile(a, on(a))).join('')}</div>`
      : `<div class="tiles ${list.length > 15 ? 'four' : ''}">${list.map(a => tile(a, on(a))).join('')}</div>`;
    return frame({
      tab: 'ach', sub: `<b>${nDone(ACH) + nDone(SP.ACH)}</b> of ${ACH.length + SP.ACH.length} achievements`,
      body: `${rail(cat)}<div class="grid"><div class="gh"><span class="label">${name}</span><span class="pg">${nDone(list)} of ${list.length} earned</span></div>${grid}</div>${detail(list.find(on))}`,
      ctl: [['✥', 'Move'], ['LB', ''], ['RB', 'Set'], ['X', 'Spirit / Rogue']],
    });
  }

  function title() {
    return `<div class="scr">
      <img class="t-hero" src="../../../../assets/img/ui/hero_0.png" alt="">
      <div class="t-logo"><div class="pre">[ Duel ]</div><div class="big">SIMULATOR</div><div class="tag">CARD BATTLES · ROGUE RUNS</div></div>
      <div class="t-menu">
        <div class="me"><div class="ib">${ico('casino')}</div><div><div class="tt">ROGUE MODE</div><div class="ss">Lose once, start over</div></div></div>
        <div class="me"><div class="ib">${ico('auto_awesome')}</div><div><div class="tt">SPIRIT MODE</div><div class="ss">Play as a Duel Spirit</div></div></div>
        <div class="me on"><div class="ib">${ico('workspace_premium')}</div><div><div class="tt">COLLECTION</div><div class="ss">Spirits · Sigils · Feats</div></div>
          <div class="tagr"><span class="newtag">${P.fresh.size + SP.P.fresh.size} NEW</span></div></div>
        <div class="me small"><div class="ib">${ico('settings')}</div><div class="tt">SETTINGS</div></div>
        <div class="me small"><div class="ib">${ico('logout')}</div><div class="tt">QUIT</div></div>
      </div>
      <div class="ctl"><span class="k">${key('A', 'a')}Select</span><span class="k">${key('B', 'b')}Back</span></div></div>`;
  }

  function toast() {
    const a = SP.ACH.find(x => x.id === 'rank:round_table');
    return `<div class="scr"><div class="ghost"><b>VICTORY</b>the duel's scorecard, as now</div><div class="dimmer" style="background:rgba(2,7,13,.2)"></div>
      <div class="toast plate">${med(a)}<div><div class="k">ACHIEVEMENT EARNED</div><div class="v">${a.name}</div>
        <div class="s">${a.desc}.</div></div><span class="more">+1 MORE</span></div></div>`;
  }

  function states() {
    const mk = (over) => Object.assign({}, A['feat:singles_bought'], over);
    const cells = [
      [mk({ have: 0, name: 'Regular Customer' }), 'Locked, a count: grey medallion, empty bar, 0/50.'],
      [mk({}), 'Under way: cyan medallion, the bar and the count.'],
      [A['feat:fusion_win'], 'Earned: gold medallion and plate, EARNED. The reward picture is in colour.'],
      [A['feat:clutch_boss'], 'Earned, not looked at yet: NEW tag and a magenta glow until focused once.'],
      [A['feat:six_attributes'], 'Locked, one-off (a duel feat): no count, the reward a silhouette.'],
    ];
    return `<div class="row">${cells.map(([a, c]) => `<div class="cell" style="width:228px"><div class="tiles" style="grid-template-columns:1fr">${tile(a, false)}</div><div class="cap">${c}</div></div>`).join('')}</div>`;
  }

  function catalogue() {
    const src = a => ({
      duelists: `<code>character_levels</code> has <code>${a.duelist && a.duelist[0]}</code>`,
      feats: `<code>feats["${a.metric}"]</code> ≥ ${a.need}`,
      challenge: `max of <code>character_levels</code> ≥ ${a.lv}`,
      sigils: `<code>seen_sigils</code>${a.pool === 'seen' ? '' : a.pool === 'fusions' ? ' ∩ fusions' : ' ∩ cursed'} ≥ ${a.need}`,
    })[a.cat];
    const rows = ACH.filter(a => a.cat !== 'duelists' || ['yami_yugi', 'joey_wheeler', 'mako_tsunami', 'copycat'].includes(a.duelist[0]));
    return `<table class="data"><tr><th>Set</th><th>Achievement</th><th>Condition (as shown)</th><th>Checked against the profile</th><th>Reward</th></tr>
      ${rows.map(a => `<tr class="${a.cat === 'sigils' ? 'new' : ''}"><td class="dim">${CATS.find(c => c[0] === a.cat)[1]}</td><td>${a.name}</td><td class="dim">${a.desc}</td><td>${src(a)}</td><td class="dim">${a.reward ? a.reward[1] : '—'}</td></tr>`).join('')}
      <tr><td class="dim" colspan="5">… and the other 31 duelists: "Win a run as &lt;name&gt;", each unlocking the next duelist in the chain, if one follows.</td></tr></table>`;
  }

  // Dark Magician as he is before a run is won as Command Knight.
  function lockedDm() {
    SP.P.won.delete('command_knight');
    const html = SP.spirits('dark_magician');
    SP.P.won.add('command_knight');
    return html;
  }

  // ------------------------------------------------------------------ the board
  const sec = (n, t, where, lede, body) => `<section class="sec" id="s${n}"><h2><span class="n">${String(n).padStart(2, '0')}</span>${t}<span class="where">${where}</span></h2>${lede ? `<p class="lede">${lede}</p>` : ''}${body}</section>`;
  const cell = (html, cap) => `<div class="cell">${html}${cap ? `<div class="cap">${cap}</div>` : ''}</div>`;
  const spRows = SP.ACH.filter(a => ['sp_feats', 'sp_finds', 'sp_hidden'].includes(a.cat)).map(a => `<tr class="new"><td class="dim">${SP.CATS.find(c => c[0] === a.cat)[1]}</td><td>${a.name}</td><td class="dim">${a.desc}</td></tr>`).join('');
  document.getElementById('board').innerHTML = `
    <div class="board-head"><h1>Collection</h1><span class="kicker">mockup board · with Spirit Mode · 1280×800, no scrolling</span></div>
    ${sec(0, 'The rules', 'docs/design/ui/collection', '', `<div class="rules"><ol>
      <li><b>Three tabs</b> (LT/RT): <b>Spirits</b>, which it opens on, <b>Sigils</b> and <b>Achievements</b>.</li>
      <li>It belongs to the <b>profile</b>, not a save slot: every run counts.</li>
      <li><b>What you haven't seen stays hidden</b>: a black shape and "???". Nothing says which sigils go well together.</li>
      <li>Duel Spirits that aren't in the game yet don't appear at all.</li>
      <li>Rogue Mode's 390 sigils aren't browsable here. They only count for its achievements.</li>
      <li>No rewards but the unlocks the game already has.</li>
    </ol><div class="nums"><div class="num"><b>${SP.ACH.length}</b><span>Spirit Mode achievements</span></div><div class="num"><b>${ACH.length}</b><span>Rogue Mode achievements</span></div>
      <div class="num" style="grid-column:span 2"><b>${SP.D.sigils.length} / ${SP.D.groups.length}</b><span>sigils and groups drawn here, from the spirit-sigils worktree. Main has 50 and 13 today; 31 groups are planned.</span></div></div></div>`)}
    ${sec(1, 'Title: the way in', 'ui/src/screens/title.rs', 'Collection sits under the modes. The NEW tag counts achievements earned and not looked at.', cell(title()))}
    ${sec(2, 'Spirits', 'new: ui/src/screens/collection/', 'The Spirits on the left, the chosen one in the middle, what it does on the right. A cup marks one you have won a run with.', cell(SP.spirits('command_knight'), 'On the Spirit itself, the box shows its <b>passive</b>. The tiles fit 21 Spirits; past that they shrink to 4 a row.'))}
    ${sec(3, 'Spirits: its buffs', '', 'Y moves to the buffs. The one in focus fills the same box, so nothing moves.', cell(SP.spirits('command_knight', 'reserves'), 'A tick: taken in a run before. "???": never offered.'))}
    ${sec(4, 'Spirits: locked', '', '', cell(lockedDm(), 'Before a run is won as Command Knight: only how to unlock it.'))}
    ${sec(5, 'Sigils', '', 'Groups on the left, 16 to a page (LB/RB). The chosen group\'s sigils, up to 12, over its Ranks. The three bars are the best Rank ever reached.', cell(SP.sigils('round_table', SP.D.sigils.find(s => s.groups?.includes('round_table') && SP.P.seen.has(s.id)).id), 'Ranks reached are bright; the others can be read, as in a run.'))}
    ${sec(6, 'Sigils: one not seen yet', '', '', cell(SP.sigils('treasury', SP.D.sigils.find(s => s.groups?.includes('treasury') && !SP.P.seen.has(s.id)).id)))}
    ${sec(7, 'Sigils: a group not seen yet', '', '', cell(SP.sigils('backdraft', SP.D.sigils.find(s => s.groups?.includes('backdraft')).id), 'The second page of groups. A group is named once one of its sigils has been seen.'))}
    ${sec(8, 'Sigils: the longest Ranks', '', '', cell(SP.sigils('spelleater', SP.D.sigils.find(s => s.groups?.includes('spelleater') && SP.P.seen.has(s.id)).id), 'Spelleater, the most text of any group today.'))}
    ${sec(9, 'Achievements: Spirit Mode, Groups', '', 'X switches between Spirit and Rogue Mode; LB/RB goes through the sets.', cell(screen('sp_groups', 'rank:dojo'), 'Reach Rank III in each group. 24 fit on the page.'))}
    ${sec(10, 'Achievements: Spirit Mode, Feats', '', 'All nine are proposals.', cell(screen('sp_feats', 'sf:coins')))}
    ${sec(11, 'Achievements: Spirit Mode, Spirits', '', '', cell(screen('sp_spirits', 'spirit:command_knight'), '12 Spirits fit on the page.'))}
    ${sec(12, 'Achievements: Spirit Mode, Discoveries', '', '', cell(screen('sp_finds', 'f:all')))}
    ${sec(13, 'Achievements: Spirit Mode, Hidden', '', 'Most are done as one Duel Spirit; The Proper Champion, as any. How many there are is shown, and nothing else.', cell(screen('sp_hidden', 'h:champion'), 'Not earned: "???", with no hint of the Spirit or the cards.'))}
    ${sec(14, 'Achievements: Spirit Mode, Hidden, one earned', '', '', cell(screen('sp_hidden', 'h:thousand'), 'Earned: its name and what you did.'))}
    ${sec(15, 'Achievements: Rogue Mode, Feats', '', 'As before, under the switch.', cell(screen('feats', 'feat:singles_bought')))}
    ${sec(16, 'Achievements: Rogue Mode, Duelists', '', '', cell(screen('duelists', 'duel:joey_wheeler')))}
    ${sec(17, 'Achievements: Rogue Mode, Challenge', '', '', cell(screen('challenge', 'lv:6')))}
    ${sec(18, 'Achievements: Rogue Mode, Sigils', '', 'Counts Rogue Mode\'s sigils only.', cell(screen('sigils', 'sig:fusions_all')))}
    ${sec(19, 'Tile states', '', '', states())}
    ${sec(20, 'Earned mid-game', 'victory scorecard, run end', 'A toast for about 3 s. Unlock screens follow as now.', cell(toast()))}
    ${sec(21, 'Spirit Mode\'s feats, discoveries and hidden achievements', '', 'Besides one for each Spirit and one for each group.', `<table class="data"><tr><th>Set</th><th>Achievement</th><th>Condition</th></tr>${spRows}</table>`)}
    ${sec(22, 'Rogue Mode\'s achievements', '', '', catalogue())}
  `;

  const imgs = [...document.images].map(i => i.complete ? Promise.resolve() : new Promise(r => { i.onload = i.onerror = r; }));
  Promise.all([document.fonts.ready, ...imgs]).then(() => { document.documentElement.dataset.ready = '1'; });
})();
