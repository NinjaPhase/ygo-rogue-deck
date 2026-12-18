// Collection > Achievements: the mockup board.
// Duelists, unlock wording, feats and Challenge levels are the game's own
// (assets/data/rogue/characters/*.json, core/src/rogue/feats.rs,
// core/src/rogue/challenge.rs); sigil counts are assets/data/rogue/sigils.
// Achievement names and the profile's progress are made up, to show every
// state.
(function () {
  const PORT = '../../../../assets/img/duelists/';
  // The game's icons are drawn by codepoint from a subset font
  // (ui/src/widgets/cy.rs): the mockup uses only icons it already has.
  const CP = { add_circle: 0xe147, arrow_back: 0xe5c4, auto_awesome: 0xe65f, casino: 0xeb40, category: 0xe574, check: 0xe5ca, crown: 0xecb3, diamond: 0xead5, trophy: 0xe71a, favorite: 0xe87d, flare: 0xe3e4, group: 0xe7ef, heart_broken: 0xeac2, lock: 0xe897, lock_open: 0xe898, logout: 0xe9ba, menu_book: 0xea19, military_tech: 0xea3f, monetization_on: 0xe263, remove_circle: 0xe15c, science: 0xea4b, sell: 0xf05b, settings: 0xe8b8, shield: 0xe9e0, shopping_bag: 0xf1cc, skull: 0xf89a, stacks: 0xf500, star: 0xe838, swords: 0xf889, sync: 0xe627, trending_up: 0xe8e5, visibility: 0xe8f4, workspace_premium: 0xe7af };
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

  // ------------------------------------------------------------------ pieces
  const bar = (have, need, gold) => `<div class="bar ${gold ? 'gold' : ''}"><i style="width:${Math.round(100 * have / need)}%"></i></div>`;
  const state = a => done(a) ? 'earned' : a.have > 0 ? 'prog' : 'locked';
  const med = (a, extra = '') => {
    const s = state(a);
    const inner = a.lv !== undefined ? `<span class="lv">${a.lv}</span>` : ico(a.icon);
    return `<div class="med ${s === 'locked' && a.need > 1 ? '' : s} ${P.fresh.has(a.id) ? 'new' : ''} ${extra}">${inner}</div>`;
  };
  const rewardMini = a => a.reward ? `<div class="rw ${unlocked(a.reward[0]) ? '' : 'lock'}">${pimg(a.reward[2])}</div>` : '';
  const tile = (a, focus) => {
    const s = state(a), fresh = P.fresh.has(a.id);
    const ft = done(a)
      ? `<span class="ok">${ico('check')}EARNED</span>`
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
  const rail = cur => `<div class="rail">
    <div class="ring plate">${ring(nDone(ACH), ACH.length)}<div class="t"><b>${nDone(ACH)}/${ACH.length}</b><span>Achievements</span></div></div>
    <div class="cats">${CATS.map(([c, n, i]) => {
      const l = inCat(c), d = nDone(l), fresh = l.some(a => P.fresh.has(a.id));
      return `<div class="cat ${c === cur ? 'on' : ''} ${d === l.length ? 'done' : ''}">${fresh ? '<span class="newtag newdot">NEW</span>' : ''}
        <div class="h">${ico(i)}${n}<span class="c"><b>${d}</b>/${l.length}</span></div>${bar(d, l.length, true)}</div>`;
    }).join('')}</div>
    <div class="rule">Profile wide: every save slot and every run counts.</div></div>`;
  const status = a => {
    const s = state(a);
    if (s === 'earned') return `<span class="st earned">${ico('check')}Earned</span>`;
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
      <div class="sect">Progress</div>${progress(a)}${extra}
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

  function screen(cat, focusId) {
    const list = inCat(cat), name = CATS.find(c => c[0] === cat)[1];
    const grid = cat === 'duelists'
      ? `<div class="ports">${DUELISTS.map(d => portraitTile(d, `duel:${d[0]}` === focusId)).join('')}</div>`
      : `<div class="tiles">${list.map(a => tile(a, a.id === focusId)).join('')}</div>`;
    return `<div class="scr">
      <div class="s-head">${ico('workspace_premium', 'big')}<h1>Collection</h1><span class="sub"><b>${nDone(ACH)}</b> of ${ACH.length} achievements</span>
        <div class="back">${ico('arrow_back')}BACK</div></div>
      <div class="tabs">${key('LT')}<div class="tab on">${ico('trophy')}Achievements</div>${key('RT')}<span class="hint">more tabs to come</span></div>
      <div class="body">${rail(cat)}
        <div class="grid"><div class="gh"><span class="label">${name}</span><span class="pg">${nDone(list)} of ${list.length} earned</span></div>${grid}</div>
        ${detail(A[focusId])}</div>
      <div class="ctl"><span class="k">${key('✥')}Move</span><span class="k">${key('LB')}${key('RB')}Category</span><span class="k">${key('B', 'b')}Back</span></div>
    </div>`;
  }

  function title() {
    return `<div class="scr">
      <img class="t-hero" src="../../../../assets/img/ui/hero_0.png" alt="">
      <div class="t-logo"><div class="pre">[ Duel ]</div><div class="big">SIMULATOR</div><div class="tag">CARD BATTLES · ROGUE RUNS</div></div>
      <div class="t-menu">
        <div class="me"><div class="ib">${ico('menu_book')}</div><div><div class="tt">STORY MODE</div><div class="ss">Collect · Duel · Earn coins</div></div></div>
        <div class="me"><div class="ib">${ico('casino')}</div><div><div class="tt">ROGUE MODE</div><div class="ss">Lose once, start over</div></div></div>
        <div class="me on"><div class="ib">${ico('workspace_premium')}</div><div><div class="tt">COLLECTION</div><div class="ss">Achievements</div></div>
          <div class="tagr"><span class="newtag">${P.fresh.size} NEW</span>${nDone(ACH)}/${ACH.length}</div></div>
        <div class="me small"><div class="ib">${ico('settings')}</div><div class="tt">SETTINGS</div></div>
        <div class="me small"><div class="ib">${ico('logout')}</div><div class="tt">QUIT</div></div>
      </div>
      <div class="ctl"><span class="k">${key('A', 'a')}Select</span><span class="k">${key('B', 'b')}Back</span></div></div>`;
  }

  function toast() {
    const a = A['feat:clutch_boss'];
    return `<div class="scr"><div class="ghost"><b>VICTORY</b>the duel's scorecard, as now</div><div class="dimmer" style="background:rgba(2,7,13,.2)"></div>
      <div class="toast plate">${med(a)}<div><div class="k">ACHIEVEMENT EARNED</div><div class="v">${a.name}</div>
        <div class="s">${a.desc}. <b>Unlocks Serenity Wheeler.</b></div></div><span class="more">+1 MORE</span></div></div>`;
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

  // ------------------------------------------------------------------ the board
  const sec = (n, t, where, lede, body) => `<section class="sec" id="s${n}"><h2><span class="n">${String(n).padStart(2, '0')}</span>${t}<span class="where">${where}</span></h2>${lede ? `<p class="lede">${lede}</p>` : ''}${body}</section>`;
  const counts = CATS.map(([c, n]) => `<div class="num"><b>${inCat(c).length}</b><span>${n}: ${{ duelists: 'win a run as each playable duelist', feats: 'the feats that unlock duelists', challenge: 'win a run at each Challenge level', sigils: 'sigils, fusions and curses seen' }[c]}</span></div>`).join('');

  document.getElementById('board').innerHTML = `
    <div class="board-head"><h1>Collection · Achievements</h1><span class="kicker">mockup board · Cyberse Link · 1280×800, no scrolling</span></div>
    ${sec(0, 'The rules', 'docs/design/ui/collection', '', `<div class="rules"><ol>
      <li><b>Collection</b> is a new title-screen entry, under the two modes: achievements belong to the <b>profile</b> (<code>saves/profile.dat</code>), not a save slot.</li>
      <li>It opens on tabs (LT/RT). <b>Achievements</b> is the first; the tab strip is there for what the collection gets next.</li>
      <li>Achievements come in four sets on the left rail (LB/RB): <b>Duelists, Feats, Challenge, Sigils</b>. Each set is one static page: 3×5 tiles, or a 6×6 portrait grid for duelists.</li>
      <li>Every achievement is something the profile <b>already counts</b>: duelist wins and levels, feats, seen sigils. Only "earned, not looked at yet" is new state.</li>
      <li>A tile shows a medallion, its name and progress. The pane on the right shows the condition, progress and the <b>reward</b>, which is the duelist it unlocks, as a silhouette until unlocked.</li>
      <li>Earning one mid-game: a <b>toast</b> over the scorecard or run end. Duelist unlocks still get their own unlock screen after it.</li>
    </ol><div class="nums">${counts}<div class="num" style="grid-column:span 2"><b style="color:var(--gold)">${ACH.length}</b><span>achievements in all (Dueling Engine is "coming soon" and counts once playable)</span></div></div></div>`)}
    ${sec(1, 'Title: the way in', 'ui/src/screens/title.rs', 'Collection sits under the two modes, the same size. Its tag shows the overall count, with a NEW tag while something earned hasn\'t been looked at.', `<div class="cell">${title()}</div>`)}
    ${sec(2, 'Feats', 'new: ui/src/screens/collection.rs', 'The 15 feats that unlock duelists, under achievement names, with the game\'s unlock wording as the condition. Counted feats (singles, coins, relics, dice) show a bar. The small picture top right of a tile is the duelist it unlocks.', `<div class="cell">${screen('feats', 'feat:singles_bought')}<div class="cap">Focus <b>Regular Customer</b>: 31 of 50 singles. The reward, Solomon Muto, is still a silhouette and "???".</div></div>`)}
    ${sec(3, 'Feats: a new one', '', '', `<div class="cell">${screen('feats', 'feat:clutch_boss')}<div class="cap">Focus <b>Last Stand</b>, just earned: gold, NEW until focused once. The pane can say where it was earned, if we record it (see 08).</div></div>`)}
    ${sec(4, 'Duelists', '', 'One per playable duelist: win a run as them. The portrait is in colour once won, dim once unlocked, a silhouette while locked. The seven pips are the Challenge levels won as them (Profile::character_levels).', `<div class="cell">${screen('duelists', 'duel:joey_wheeler')}<div class="cap">Focus <b>Joey Wheeler</b>: won at Lv. 2, so Loadout II is open; Lv. 3 is next. Winning as Joey unlocked Bandit Keith.</div></div>`)}
    ${sec(5, 'Challenge', '', 'Win a run at each Challenge level, as anyone. Lv. 5 is Copycat\'s unlock.', `<div class="cell">${screen('challenge', 'lv:6')}</div>`)}
    ${sec(6, 'Sigils', '', 'Built on the seen set the fusion tiles already use (Profile::seen_sigils): 390 sigils, 85 fusions, 56 cursed. No duelist rewards here.', `<div class="cell">${screen('sigils', 'sig:fusions_all')}<div class="cap">Focus <b>Fusion Theorist</b>: a dot per fusion, lit when seen. No names or pictures, so it gives nothing away.</div></div>`)}
    ${sec(7, 'Tile states', '', '', states())}
    ${sec(8, 'Earned mid-game', 'ui/src/screens/rogue/end.rs, victory scorecard', 'A toast over the scorecard or run end, top right, for about 3 s. Several at once queue up ("+1 MORE"). If it unlocks a duelist, the existing unlock screen follows as now.', `<div class="cell">${toast()}</div>`)}
    ${sec(9, 'Every achievement', '', 'What each one checks. All but "seen" counts are already in the profile; the sigil sets need the seen set split by fusion / cursed, which RogueData already knows.', catalogue())}
    ${sec(10, 'To build', '', '', `<div class="notes"><div><h3>New</h3><ul>
      <li>An achievement list in data (<code>assets/data/collection/achievements.json</code>): id, set, name, icon, condition text, and a rule, the same shapes as <code>unlock_by</code> (<code>won_as</code>, <code>feat</code>, <code>level</code>) plus <code>seen</code>.</li>
      <li><code>Profile::achievements_seen</code>: the ids looked at, for NEW. Earned is worked out from the profile, never stored.</li>
      <li>Optional: <code>Profile::earned_at</code> (id → when, run, opponent) for "earned in…" lines. Without it the pane just says Earned.</li>
      <li>The Collection screen and a title-screen entry; the toast widget.</li></ul></div>
      <div><h3>Open questions</h3><ul>
      <li><b>Story Mode</b>: wins, coins and the trunk are per save slot, so nothing there is profile wide yet. Add Story achievements later with their own counters?</li>
      <li>Should achievements give anything beyond the duelists they already unlock? This board gives no new rewards.</li>
      <li>Names are placeholders. Should Feats keep the game's unlock wording as the condition (as here)?</li>
      <li>Hidden achievements ("???" until earned)? None here: the duelist screen already shows every unlock condition.</li></ul></div></div>`)}
  `;

  const imgs = [...document.images].map(i => i.complete ? Promise.resolve() : new Promise(r => { i.onload = i.onerror = r; }));
  Promise.all([document.fonts.ready, ...imgs]).then(() => { document.documentElement.dataset.ready = '1'; });
})();
