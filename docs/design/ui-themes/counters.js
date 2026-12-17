// Counters, turn timers and Tokens on the duel field and in the card info.
//
// Today the field shows none of them: Swords of Revealing Light and Ekibyo
// Drakmord count their turns in `FieldCard::counter` (End Phases counted,
// effects::Lasts) and Drakmord's monster in `doom_turn`, Spell Counters are
// `FieldCard::spell_counters`, and a Token is drawn as any monster, and
// flies to the GY when it leaves the field.
//
// Upstream (ygo-rogue-duelist, android/web/mobile.js cardCountersMarkup,
// mobile.css .card-counter) puts small chips on the card's top corners:
// "◷ N" turns elapsed, "✦ N" Spell Counters (cyan), "● N" any other counter;
// a chip that grows pops (scale 1.5, brightness 2), and the duel log cue
// says "+N counter(s)" / "−N counter(s)". Tokens are their own card art with
// a `token` frame, nothing more.
//
// Here:
//  - Timer: a plate under the card (where a monster's ATK/DEF plate goes),
//    gold, an hourglass, the turns LEFT (not elapsed) and a pip a turn
//    (up to 3 turns; longer timers show the number alone).
//    The card's victim (Drakmord's monster) gets a skull tag with the same
//    number; at 1 the tag turns red.
//  - Counters: a chip at the card's top left, a gem and the count, "/max"
//    when the card has one (Royal Magical Library's 3); lime at max.
//  - Change: the card pops (scales up, flashes), a chip rises over it
//    ("−1" gold for a timer, "+1" cyan for a counter) and the number rolls.
//  - Card info: a short badge on the picture's top right (timer: hourglass
//    and turns left; counters: gem and count).
//  - Tokens: their own art says it, so no tag or info of their own; when
//    one leaves the field it breaks up where it stood instead of flying to
//    the GY.
(function () {
  const D = window.DATA, S = window.SCREENS;
  const { ico, card, btn } = window.H;
  const IMG = () => window.IMG;
  const yg = rel => `<img class="yg" src="${IMG()}/icons/ygo/${rel}" alt="">`;

  // Printed stats of the monsters these screens put face-up (cards.db).
  Object.assign(D.fieldStats, {
    73915052: ['earth', 'beast', 0, 0], // Sheep Token
    70791313: ['light', 'spellcaster', 0, 2000], // Royal Magical Library
    71413901: ['dark', 'spellcaster', 1900, 1000], // Breaker: 1,600 + 300 for its Spell Counter
  });

  const ID = { swords: 72302403, drakmord: 69954399, library: 70791313, breaker: 71413901, sheep: 73915052, scapegoat: 73915051, bewd: 89631139, fc: 95308449, dm: 46986414 };
  const TEXT = {
    swords: 'After this card\'s activation, it remains on the field, but you must destroy it during the End Phase of your opponent\'s 3rd turn. When this card is activated: If your opponent controls a face-down monster, flip all monsters they control face-up. While this card is face-up on the field, your opponent\'s monsters cannot declare an attack.',
    drakmord: 'The equipped monster cannot attack. Destroy the equipped monster at the end of its controller\'s 2nd turn after this card is activated. At that time, this card is returned to the owner\'s hand.',
    library: 'Each time a Spell Card is activated, place 1 Spell Counter on this card when that Spell resolves (max. 3). You can remove 3 Spell Counters from this card; draw 1 card.',
    breaker: 'If this card is Normal Summoned: Place 1 Spell Counter on it (max. 1). Gains 300 ATK for each Spell Counter on it. You can remove 1 Spell Counter from this card, then target 1 Spell/Trap on the field; destroy that target.',
    sheep: 'Special Summoned with the effect of "Scapegoat". It cannot be Tributed for a Tribute Summon.',
  };

  // ------------------------------------------------------------ badges
  // A number that is changing: the old one rolls out, the new one in.
  const num = (n, was) => (was === undefined ? `<b class="ct-n">${n}</b>` : `<b class="ct-n roll"><i class="was">${was}</i><i class="now">${n}</i></b>`);
  // A pip a turn (or a counter); the one being spent / gained animates.
  // Pips only up to PIP_MAX turns: a longer timer (Final Countdown's 20) is the number alone.
  const PIP_MAX = 3;
  const pips = (lit, max, change) => max > PIP_MAX ? '' : `<span class="ct-pips">${Array.from({ length: max }, (_, k) => {
    const on = k < lit, moving = change === 'drain' ? k === lit : change === 'fill' ? k === lit - 1 : false;
    return `<i class="${on ? 'on' : ''} ${moving ? change : ''}"></i>`;
  }).join('')}</span>`;

  // Timer plate under a card: hourglass, turns left, pips.
  const timer = (left, max, o = {}) => `<div class="ct-b ct-timer ${o.side || ''} ${left <= 1 ? 'last' : ''} ${o.was !== undefined ? 'ticking' : ''}">${ico('hourglass_top')}${num(left, o.was)}${pips(left, max, o.was !== undefined ? 'drain' : '')}</div>`;
  // The victim's tag (Drakmord's monster): skull, the same turns left.
  const doom = (left, o = {}) => `<div class="ct-b ct-doom ${left <= 1 ? 'last' : ''} ${o.was !== undefined ? 'ticking' : ''}">${ico('skull')}${num(left, o.was)}</div>`;
  // Counter chip, top left: gem, count, /max.
  const counter = (n, max, o = {}) => `<div class="ct-b ct-ctr ${o.kind || 'spell'} ${max && n >= max ? 'full' : ''} ${o.was !== undefined ? 'ticking' : ''}"><i class="ct-gem"></i>${num(n, o.was)}${max ? `<s>/${max}</s>` : ''}</div>`;
  // The chip that rises over a card when its number changes.
  const pop = (text, kind, label) => `<div class="ct-pop ${kind}"><b>${text}</b><span>${label}</span></div>`;

  // ------------------------------------------------------------ card info
  // Monster: as tdcInfo (screens.js) with a section before the text.
  const monInfo = (c, badge = '') => `
        <h2>${c.name}</h2>
        <div class="tdc-top">
          <div class="ct-pic">${card(c.id, 'tdc-img')}${badge}</div>
          <div class="tdc-stats">
            <div class="tdc-row"><span class="tdc-lv">${yg('stats/stat_level.png')}<b>${c.level}</b></span><span class="tdc-kind">${yg(`attributes/att_${c.attr}.png`)}${yg(`monster_types/type_${c.race}.png`)}</span></div>
            <div class="tdc-row tdc-fig ${c.atkUp ? 'up' : ''}">${yg('stats/stat_atk.png')}<b>${c.atk.toLocaleString('en-US')}</b></div>
            <div class="tdc-row tdc-fig">${yg('stats/stat_def.png')}<b>${c.def.toLocaleString('en-US')}</b></div>
          </div>
        </div>
        <div class="tdc-text"><p>${c.text}</p><div class="tx-bar"><i></i></div></div>`;
  // Spell: its picture, Spell icon (and Equip), then the section.
  const spellInfo = (c, badge = '') => `
        <h2>${c.name}</h2>
        <div class="tdc-top">
          <div class="ct-pic">${card(c.id, 'tdc-img')}${badge}</div>
          <div class="tdc-stats ct-st">
            <div class="tdc-row ct-kindrow">${yg('attributes/att_spell.png')}${c.st ? yg(`st_types/${c.st}.png`) : ''}<b>${c.kind}</b></div>
            ${c.owner ? `<div class="tdc-row ct-owner ${c.opp ? 'opp' : ''}"><em>Owner</em><span>${c.owner}</span></div>` : ''}
          </div>
        </div>
        <div class="tdc-text"><p>${c.text}</p><div class="tx-bar"><i></i></div></div>`;

  // The card info's badge, on the picture's top right: the number alone (no
  // pips, no /max) to keep it short; colour still says last turn / at max.
  const timerTag = (left, max, side = '') => `<div class="ct-tag ct-timer ${side} ${left <= 1 ? 'last' : ''}">${ico('hourglass_top')}<b>${left}</b></div>`;
  const counterTag = (n, max, kind = 'spell') => `<div class="ct-tag ct-ctr ${kind} ${max && n >= max ? 'full' : ''}"><i class="ct-gem"></i><b>${n}</b></div>`;

  // ------------------------------------------------------------ screens
  const RIB = [['a', 'Select'], ['dpad', 'Move'], ['y', 'Details']];
  const SETO = { name: 'Seto Kaiba', portrait: 'SetoKaiba.png', lp: 5400, max: 8000, hand: 3, deck: 27, gy: 4 };
  const YUGI = { name: 'Yugi Muto', portrait: 'YugiMuto.png', lp: 4600, max: 8000, hand: 4, deck: 28, gy: 5 };

  // Render the ordinary battle with `patch`, `layer` on top, `detail` in the
  // card info panel and `cls` on the screen (as curses.js view does).
  const view = ({ patch = {}, layer = '', detail, cls = '' }) => () => {
    const keepB = D.battle, keepR = D.run;
    D.run = D.runNormal;
    D.battle = { ...keepB, actions: [], damage: 0, handFocus: -1, hand: [ID.dm, 4206964, 17358176], ribbon: RIB, ...patch };
    try {
      let html = S.battle();
      if (detail) html = html.replace(/(<aside class="detail td-card[^>]*>)[\s\S]*?(<\/aside>)/, `$1${detail}$2`).replace('detail td-card panel', 'detail td-card panel ct-panel');
      return html.replace(/<div class="overlay"><\/div><\/div>\s*$/, `${layer}<div class="overlay"></div></div>`).replace('scr-battle', `scr-battle scr-ct ${cls}`);
    } finally { D.battle = keepB; D.run = keepR; }
  };

  // The field: your Swords (2 of 3 left), Breaker with its counter, two of
  // Scapegoat's Sheep Tokens, Blue-Eyes under Yugi's Drakmord (2 left);
  // Yugi's Royal Magical Library (2 / 3).
  const field = (o = {}) => ({
    turn: 7, phase: 'M1', you: SETO, opp: YUGI,
    youMon: [
      [ID.bewd, 'atk', o.bewdHl || '', doom(o.doom ?? 2, { was: o.doomWas })],
      [ID.sheep, 'def', o.sheepHl || ''],
      o.sheepGone ? [ID.sheep, 'def', 'ct-gone', '<div class="ct-shards"></div>'] : [ID.sheep, 'def', ''],
      [ID.breaker, 'atk', o.breakerHl || '', counter(1, 1)],
      null,
    ],
    youST: [[ID.swords, 'up', o.swordsHl || '', timer(o.swords ?? 2, 3, { was: o.swordsWas }) + (o.swordsPop || '')], ['back', 'set'], null, null, null],
    oppMon: [null, [ID.library, 'def', o.libHl || '', counter(o.lib ?? 2, 3, { was: o.libWas }) + (o.libPop || '')], [ID.dm, 'atk'], null, null],
    oppST: [null, [ID.drakmord, 'up', o.drakHl || '', timer(o.drak ?? 2, 2, { side: 'opp', was: o.drakWas }) + (o.drakPop || '')], ['back', 'set'], null, null],
    ...o.patch,
  });

  // Swords came out in your turn 5: it counts Yugi's turns 6, 8 and 10.
  const swordsInfo = left => spellInfo({ id: ID.swords, name: 'Swords of Revealing Light', kind: 'Spell', owner: 'Yours', text: TEXT.swords },
    timerTag(left, 3));
  // Drakmord came out in Yugi's turn 6: it counts your turns 7 and 9.
  const drakInfo = left => spellInfo({ id: ID.drakmord, name: 'Ekibyo Drakmord', kind: 'Equip', st: 'st_equip', owner: 'Yugi Muto', opp: true, text: TEXT.drakmord },
    timerTag(left, 2, 'opp'));
  const libInfo = n => monInfo({ id: ID.library, name: 'Royal Magical Library', level: 4, attr: 'light', race: 'spellcaster', atk: 0, def: 2000, text: TEXT.library },
    counterTag(n, 3));
  const breakerInfo = () => monInfo({ id: ID.breaker, name: 'Breaker the Magical Warrior', level: 4, attr: 'dark', race: 'spellcaster', atk: 1900, def: 1000, atkUp: true, text: TEXT.breaker },
    counterTag(1, 1));
  const sheepInfo = () => monInfo({ id: ID.sheep, name: 'Sheep Token', level: 1, attr: 'earth', race: 'beast', atk: 0, def: 0, text: TEXT.sheep },
    '');

  // 1. Everything at rest: the field with timers, counters, Tokens.
  S['ct-field'] = view({ patch: field({ swordsHl: 'ct-focus' }), detail: swordsInfo(2) });

  // 2. A timer ticks down: the End Phase of Yugi's turn, Swords 2 -> 1.
  S['ct-tick-down'] = view({
    patch: field({ swords: 1, swordsWas: 2, swordsHl: 'ct-popping', swordsPop: pop('−1', 'down', 'Turn'), drak: 1, doom: 1, patch: { turn: 8, phase: 'EP' } }),
    detail: swordsInfo(1),
  });

  // 3. Drakmord ticks at the end of your turn 7: its plate and Blue-Eyes's
  // skull 2 -> 1, the tag turning red (it goes at the end of turn 9).
  S['ct-drakmord'] = view({
    patch: field({ drak: 1, drakWas: 2, drakHl: 'ct-popping', drakPop: pop('−1', 'down opp', 'Turn'), doom: 1, doomWas: 2, bewdHl: 'ct-doomed', patch: { phase: 'EP' } }),
    detail: drakInfo(1),
  });

  // 4. A counter is placed: Yugi's Spell resolves, Library 2 -> 3 (max).
  S['ct-tick-up'] = view({
    patch: field({ lib: 3, libWas: 2, libHl: 'ct-popping', libPop: pop('+1', 'up', 'Spell Counter'), drak: 1, doom: 1, patch: { turn: 8, phase: 'M1' } }),
    detail: libInfo(3),
  });

  // 5. Card info for counters: Library (opponent's, 2 / 3) highlighted.
  S['ct-info-counters'] = view({ patch: field({ libHl: 'ct-focus' }), detail: libInfo(2) });
  S['ct-info-counters-one'] = view({ patch: field({ breakerHl: 'ct-focus' }), detail: breakerInfo() });

  // 6. Card info for a timer on the opponent's card: Drakmord.
  S['ct-info-timer'] = view({ patch: field({ drakHl: 'ct-focus' }), detail: drakInfo(2) });

  // 7. Tokens: a Sheep Token highlighted, its info.
  S['ct-tokens'] = view({ patch: field({ sheepHl: 'ct-focus' }), detail: sheepInfo() });

  // 8. A Token leaves the field: it breaks up where it stood; the GY count
  // doesn't change.
  S['ct-token-gone'] = view({ patch: field({ sheepGone: true }), detail: sheepInfo(), cls: 'ct-gone-shot' });

  // 9. The parts, big, side by side.
  S['ct-sheet'] = () => {
    const zoneDemo = (id, extra, cls = '', pos = 'up') => `<div class="cts-zone ${cls}"><div class="zone z-mon filled">${card(id, `fc pos-${pos}`)}${extra}</div></div>`;
    const cell = (title, sub, inner) => `<div class="cts-cell"><div class="cts-demo">${inner}</div><b>${title}</b><span>${sub}</span></div>`;
    const keep = D.run; D.run = D.runNormal;
    try {
      return `<div class="scr scr-cts"><div class="bgfx"><i class="l1"></i><i class="l2"></i><i class="l3"></i><i class="l4"></i></div>
      <header class="caf-head"><h1>Counters, timers &amp; Tokens</h1><span>What sits on a card on the field (cards flat here; on the mat they tilt with it)</span></header>
      <div class="cts-row">
        ${cell('Timer · 3', 'Gold plate under the card: turns left, a pip a turn', zoneDemo(ID.swords, timer(3, 3)))}
        ${cell('Timer · 2', 'One pip spent', zoneDemo(ID.swords, timer(2, 3)))}
        ${cell('Timer · last', 'Red at 1, hourglass run out', zoneDemo(ID.swords, timer(1, 3)))}
        ${cell('Opponent\'s timer', 'Magenta edge, as their zones', zoneDemo(ID.drakmord, timer(2, 2, { side: 'opp' }), 'opp'))}
        ${cell('Long timer', 'Over 3 turns: the number, no pips (Final Countdown\'s 20)', zoneDemo(ID.fc, timer(20, 20)))}
        ${cell('Doomed monster', 'Skull tag, the same count; red at 1', zoneDemo(ID.bewd, doom(1)))}
      </div>
      <div class="cts-row">
        ${cell('Spell Counter', 'Cyan gem, top left; /max when there is one', zoneDemo(ID.library, counter(2, 3)))}
        ${cell('At max', 'Lime', zoneDemo(ID.library, counter(3, 3)))}
        ${cell('Other counter', 'Any other kind (A-Counter...): lime dot, no max', zoneDemo(ID.breaker, counter(4, 0, { kind: 'other' })))}
        ${cell('Change', '−1 gold for a timer, +1 cyan for a counter', `<div class="cts-pops">${pop('−1', 'down still', 'Turn')}${pop('+1', 'up still', 'Spell Counter')}</div>`)}
      </div>
      <div class="overlay"></div></div>`;
    } finally { D.run = keep; }
  };

  window.COUNTER_SCREENS = ['ct-field', 'ct-tick-down', 'ct-drakmord', 'ct-tick-up', 'ct-info-counters', 'ct-info-counters-one', 'ct-info-timer', 'ct-tokens', 'ct-token-gone', 'ct-sheet'];
  for (const s of window.COUNTER_SCREENS) if (!window.SCREEN_ORDER.includes(s)) window.SCREEN_ORDER.push(s);
})();
