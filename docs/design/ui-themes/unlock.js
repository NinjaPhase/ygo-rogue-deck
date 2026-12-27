// Duelist unlocked: a screen of its own, after the run-end scorecard (an
// unlock by run win, the chain in assets/data/rogue/characters/*.json
// `unlock_by.won_as`) or after a duel's Victory scorecard (an unlock by a
// feat, `unlock_by.feat`). One screen per duelist; two unlocked at once play
// one after the other (1 / 2, 2 / 2), Continue going to the next.
//
// The reveal (about 2 s, A skips to the end):
//   1. The frame glitches in holding the duelist's silhouette and a lock.
//   2. The lock shakes, then bursts: shackle up, body down, a white flash,
//      shockwave rings, sparks.
//   3. A scan line sweeps down the portrait, leaving it in colour.
//   4. The name stamps in; the right column (how, kit, roster) types in.
// Idle: rays turn behind the portrait, sparks rise, the frame breathes.
//
// Right column: the title with the roster count beside it, what unlocked
// them (ticked), and their Loadout I kit: packs and staple cards, then the
// starting relic in the relic box the Choose a duelist screen uses.
(function () {
  const D = window.DATA, S = window.SCREENS;
  const { ico, card, sigil, portrait, btn, ribbon } = window.H;
  const IMG = () => window.IMG;

  // Sparks: a fixed scatter (no Math.random, so stills are stable).
  const sparks = n => Array.from({ length: n }, (_, k) => {
    const x = (k * 37 + 11) % 100, d = 2.6 + ((k * 7) % 10) / 4, s = 2 + (k % 3), delay = ((k * 13) % 30) / 10;
    return `<i style="--x:${x}%;--d:${d}s;--s:${s}px;--w:${delay}s"></i>`;
  }).join('');
  // Burst shards around the lock: 12 lines flying out.
  const shards = () => Array.from({ length: 12 }, (_, k) => `<i style="--a:${k * 30 + 8}deg"></i>`).join('');

  const unlockScreen = u => () => {
    const who = u.duelist, lo = who.loadout;
    const queue = u.queue ? `<div class="ul-queue enter" style="--i:0">${Array.from({ length: u.queue[1] }, (_, k) => `<i class="${k < u.queue[0] ? 'on' : ''}"></i>`).join('')}<span>Unlock ${u.queue[0]} / ${u.queue[1]}</span></div>` : '';
    const fan = lo.packs.map((p, k) => `<img class="ul-pack" style="--k:${k}" src="${IMG()}/packs/${p.img}" alt="">`).join('');
    return `<div class="scr scr-unlock">
    <div class="bgfx"><i class="l1"></i><i class="l2"></i><i class="l3"></i><i class="l4"></i></div>
    <div class="ul-rays"></div>
    <div class="ul-sparks">${sparks(34)}</div>
    <div class="ul-flash"></div>

    <div class="ul-stage">
      <div class="ul-rings"><i></i><i></i><i></i></div>
      <div class="ul-frame">
        <div class="ul-pic">
          ${portrait(who.img, 'ul-dark')}
          <div class="ul-reveal">${portrait(who.img, 'ul-lit')}</div>
          <i class="ul-scan"></i>
        </div>
        <div class="ul-lock"><span class="ul-shackle"></span><span class="ul-body">${ico('lock')}</span><div class="ul-shards">${shards()}</div></div>
        <span class="ul-no">No. ${String(who.n).padStart(2, '0')}</span>
      </div>
      <div class="ul-plate">
        <b>${who.name}</b>
        <span>${ico('check')}Now playable</span>
      </div>
    </div>

    <div class="ul-right">
      ${queue}
      <div class="ul-top">
        <header class="ul-head enter" style="--i:1">
          <span class="kicker">${u.kicker}</span>
          <h1>New duelist<br>unlocked</h1>
        </header>
        <div class="ul-roster enter" style="--i:2">
          <div class="ul-roster-top"><span>${ico('swords')}Duelists</span><b>${u.roster[0]}<em> / ${u.roster[1]}</em></b></div>
          <div class="ul-bar" style="--was:${((u.roster[0] - 1) / u.roster[1]) * 100}%;--now:${(u.roster[0] / u.roster[1]) * 100}%"><i class="was"></i><i class="gain"></i></div>
        </div>
      </div>

      <div class="ul-how panel enter" style="--i:3">
        <div class="ul-tick">${ico('check')}</div>
        <div class="ul-how-txt"><span class="ul-l">${u.how.label}</span><b>${u.how.text}</b></div>
      </div>

      <section class="ul-kit panel enter" style="--i:4">
        <h3>${ico('layers')}Starting kit<span class="ul-lo">Loadout I · ${lo.name}</span></h3>
        <div class="ul-kit-body">
          <div class="ul-packs"><div class="ul-fan">${fan}</div><span class="ul-sub">${lo.packs.length} starting packs</span></div>
          <div class="ul-staples enter" style="--i:5"><span class="ul-sub">Staple cards</span><div class="st-row">${lo.staples.map(id => card(id)).join('')}</div></div>
        </div>
        <div class="ck-sec ck-relic ul-relic enter" style="--i:6">
          <h3>${ico('auto_awesome')}Starting relic</h3>
          <div class="rl-row"><div class="sig-wrap">${sigil(lo.relic.icon)}</div><div class="rl-txt"><b>${lo.relic.name}</b><div class="tdi-text"><p>${lo.relic.text}</p><div class="tx-bar"><i></i></div></div></div></div>
        </div>
      </section>
    </div>

    <div class="ul-actions enter" style="--i:10">
      ${btn({ label: 'Continue', icon: 'arrow_forward', sub: u.queue && u.queue[0] < u.queue[1] ? 'Next unlock' : u.after, cls: 'primary focus', key: 'a' })}
    </div>
    ${ribbon([['a', 'Continue']])}
    <div class="overlay"></div></div>`;
  };

  // Joey's kit is his real Loadout I (02_joey_wheeler.json); Tea's hers
  // (22_tea_gardner.json).
  const joey = {
    n: 3, name: 'Joey Wheeler', img: 'JoeyWheeler.png',
    loadout: {
      name: 'Brooklyn Bladers',
      packs: [{ img: 'JOEY-WHEELER.jpg' }, { img: 'JOEY-WHEELER.jpg' }, { img: 'MRD-BoosterEN.png' }, { img: 'LOD-BoosterNA.png' }],
      relic: { icon: 'warriorblade', name: 'Warrior Blade', text: 'Warrior and Beast-Warrior monsters you control gain 300 ATK.' },
      staples: [74677422, 99597615, 71625222], // Red-Eyes Black Dragon, Malevolent Nuzzler, Time Wizard
    },
  };
  const tea = {
    n: 23, name: 'Tea Gardner', img: 'TéaGardner.png',
    loadout: {
      name: 'Healing Flames',
      packs: [{ img: 'TEA-GARDNER.jpg' }, { img: 'TEA-GARDNER.jpg' }, { img: '308.jpg' }, { img: 'MRL-BoosterNA.png' }],
      relic: { icon: 'HealingSpring', name: 'Healing Spring', text: 'Once per turn, during your Standby Phase: Gain 200 LP.' },
      staples: [35346968, 12607053, 64752646], // Solemn Wishes, Waboku, Fire Princess
    },
  };
  D.unlock = {
    duelist: joey, kicker: 'Run complete · access granted', after: 'Back to the title',
    how: { label: 'Unlocked by', text: 'Win a run with Yami Yugi' },
    roster: [3, 36],
  };
  D.unlockFeat = {
    duelist: tea, kicker: 'Feat complete · access granted', after: 'Next round',
    how: { label: 'Feat', text: 'Win a duel with 10,000 or more LP' },
    roster: [4, 36],
  };
  D.unlockTwo = Object.assign({}, D.unlock, { queue: [1, 2] });

  S.unlock = unlockScreen(D.unlock);
  S['unlock-feat'] = unlockScreen(D.unlockFeat);
  S['unlock-two'] = unlockScreen(D.unlockTwo);

  // ---- A Duel Spirit unlocked (Spirit Mode): the same timeline and right
  // column, but the Spirit isn't a portrait in a frame. Its cutout stands on
  // a summoning gate, blacked out with a thin line of light as Choose a
  // Spirit shows a locked one. The lock bursts, a pillar of light rises from
  // the gate and the Spirit is filled in from the feet up; then it floats.
  // The kit has its focus and passive where a duelist has a relic.
  const tick = (r, n, len, cls) => Array.from({ length: n }, (_, k) => {
    const a = (k / n) * Math.PI * 2, c = Math.cos(a), s = Math.sin(a);
    return `<line class="${cls}" x1="${(c * r).toFixed(1)}" y1="${(s * r).toFixed(1)}" x2="${(c * (r + len)).toFixed(1)}" y2="${(s * (r + len)).toFixed(1)}"/>`;
  }).join('');
  const poly = (r, n, turn) => Array.from({ length: n }, (_, k) => {
    const a = (k / n) * Math.PI * 2 + turn;
    return `${(Math.cos(a) * r).toFixed(1)},${(Math.sin(a) * r).toFixed(1)}`;
  }).join(' ');
  const up = -Math.PI / 2;
  const nodes = r => Array.from({ length: 6 }, (_, k) => {
    const a = up + (k / 6) * Math.PI * 2;
    return `<polygon class="node" points="${poly(13, 6, up)}" transform="translate(${(Math.cos(a) * r).toFixed(1)} ${(Math.sin(a) * r).toFixed(1)})"/>`;
  }).join('');
  const gate = () => `<svg class="su-gate" viewBox="-230 -230 460 460" aria-hidden="true">
      <g class="g-out"><circle r="214"/><circle r="200" class="thin"/>${tick(202, 72, 10, 'thin')}</g>
      <g class="g-hex"><polygon points="${poly(182, 6, up)}"/>${nodes(182)}</g>
      <g class="g-star"><polygon points="${poly(158, 3, up)}"/><polygon points="${poly(158, 3, -up)}"/><circle r="79" class="thin"/></g>
    </svg>`;

  const spiritUnlock = u => () => {
    const who = u.spirit, pic = cls => `<img class="${cls}" src="${IMG()}/spirits/${who.img}" alt="">`;
    const fan = who.packs.map((p, k) => `<img class="ul-pack" style="--k:${k}" src="${IMG()}/packs/${p}" alt="">`).join('');
    return `<div class="scr scr-unlock scr-spirit-unlock">
    <div class="bgfx"><i class="l1"></i><i class="l2"></i><i class="l3"></i><i class="l4"></i></div>
    <div class="ul-rays"></div>
    <div class="ul-sparks">${sparks(34)}</div>
    <div class="ul-flash"></div>

    <div class="su-stage">
      ${gate()}
      <div class="su-pillar"></div>
      <div class="ul-rings"><i></i><i></i><i></i></div>
      <div class="su-fig">
        ${pic('su-dark')}
        <div class="su-reveal">${pic('su-lit')}</div>
        <i class="su-scan"></i>
      </div>
      <div class="ul-lock"><span class="ul-shackle"></span><span class="ul-body">${ico('lock')}</span><div class="ul-shards">${shards()}</div></div>
      <div class="ul-plate"><b>${who.name}</b><span>${ico('check')}Now playable</span></div>
    </div>

    <div class="ul-right">
      <div class="ul-top">
        <header class="ul-head enter" style="--i:1"><span class="kicker">${u.kicker}</span><h1>New Spirit<br>unlocked</h1></header>
        <div class="ul-roster enter" style="--i:2">
          <div class="ul-roster-top"><span>${ico('auto_awesome')}Duel Spirits</span><b>${u.roster[0]}<em> / ${u.roster[1]}</em></b></div>
          <div class="su-pips">${Array.from({ length: u.roster[1] }, (_, k) => `<i class="${k < u.roster[0] - 1 ? 'was' : k < u.roster[0] ? 'gain' : ''}"></i>`).join('')}</div>
        </div>
      </div>

      <div class="ul-how panel enter" style="--i:3">
        <div class="ul-tick">${ico('check')}</div>
        <div class="ul-how-txt"><span class="ul-l">Unlocked by</span><b>${u.how}</b></div>
      </div>

      <section class="ul-kit panel enter" style="--i:4">
        <h3>${ico('target')}Focus<span class="ul-lo su-focus">${who.focus}</span></h3>
        <div class="su-passive"><h3>${ico('auto_awesome')}Passive</h3><p>${who.passive}</p></div>
        <div class="ul-kit-body su-kit">
          <div class="ul-packs"><div class="ul-fan">${fan}</div><span class="ul-sub">${who.packs.length} starting packs</span></div>
          <div class="ul-staples enter" style="--i:5"><span class="ul-sub">Staple cards</span><div class="st-row">${who.staples.map(id => card(id)).join('')}</div></div>
        </div>
      </section>
    </div>

    <div class="ul-actions enter" style="--i:10">${btn({ label: 'Continue', icon: 'arrow_forward', sub: u.after, cls: 'primary focus', key: 'a' })}</div>
    ${ribbon([['a', 'Continue']])}
    <div class="overlay"></div></div>`;
  };

  // assets/data/spirit/spirits/02_dark_magician.json, passives.json. The
  // count is of the Spirits in the game: those to come aren't shown.
  D.unlockSpirit = {
    spirit: {
      name: 'Dark Magician', img: 'dark_magician.png', focus: 'Spellcaster monsters',
      passive: 'Your first Spell Card activated per turn places 1 Spell Counter on your Duel Spirit. Once per turn, you can remove 3 Spell Counters from your Duel Spirit; add 1 Spell Card from your GY to your hand.',
      packs: ['ARKANA.jpg', 'ARKANA.jpg', 'MFC-BoosterNA.png', 'MFC-BoosterNA.png'],
      staples: [46986414, 73752131, 2314238], // Dark Magician, Skilled Dark Magician, Dark Magic Attack
    },
    kicker: 'Run complete · access granted', after: 'Back to the title',
    how: 'Win a run with Command Knight', roster: [3, 3],
  };
  S['unlock-spirit'] = spiritUnlock(D.unlockSpirit);

  window.UNLOCK_SCREENS = ['unlock', 'unlock-feat', 'unlock-two', 'unlock-spirit'];
  for (const s of window.UNLOCK_SCREENS) if (!window.SCREEN_ORDER.includes(s)) window.SCREEN_ORDER.push(s);
})();
