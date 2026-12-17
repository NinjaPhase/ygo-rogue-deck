// Sigils and curses on the duel screen, where today they show as a blank
// card: the activation showcase (hud.rs HudEffect::Showcase draws the
// card's picture, and a sigil or curse id >= SIGIL_ID_BASE has none, so it
// falls back to the grey `unknown` card), the chain list's thumbnail and the
// card info panel. The boss's curses (Rain of Mercy, Time Limit) have no
// badge at all today (app/duel.rs sigil_badges builds the human's only).
//
// Each gets a face of its own, card-shaped so it sits where a card would:
//  - a sigil: its icon in the art window, cyan frame, "Sigil";
//  - a curse: a skull in a blood-red window, dark red frame, "Curse" and
//    whose it is (yours, or the boss's name), its effect in the text box.
(function () {
  const D = window.DATA, S = window.SCREENS;
  const { ico, card, btn } = window.H;
  const IMG = () => window.IMG;
  const TEX = () => window.TEX;

  const CURSES = {
    rain_of_mercy: { name: 'Rain of Mercy', text: 'At the start of your opponent\'s Standby Phase, they gain 400 LP.' },
    time_limit: { name: 'Time Limit', text: 'At the start of your opponent\'s first turn, they apply the effect of "Final Countdown" without paying its cost: after 20 turns have passed (counting that turn as the 1st turn), they win the Duel.' },
    tax: { name: 'Shadow Toll', text: 'Take 200 damage at the end of each of your turns.' },
  };
  const SIG = { icon: 'ImmortalDarkMagic', name: 'Immortal Dark Magic', text: 'When you Normal Summon a Spellcaster monster: You can Special Summon 1 "Dark Magician" monster from your Deck, and add 1 card that mentions "Dark Magician" from your Deck to your hand.' };
  const BOSS = 'Yugi Muto';

  // The face: name bar, art window, type line, effect text.
  // kind 'sigil' | 'curse'; owner: '' (yours) or the boss's name.
  const face = ({ kind, name, text, icon, owner = '', cls = '' }) => {
    const curse = kind === 'curse';
    const artIn = curse ? `<span class="ico cf-skull">skull</span>` : `<img src="${IMG()}/sigils/${icon}.png" alt="">`;
    const type = curse ? `${ico('skull')}<b>Curse</b>${owner ? `<i>${owner}</i>` : '<i>Yours</i>'}` : `${ico('auto_awesome')}<b>Sigil</b>`;
    return `<div class="cf cf-${kind} ${owner ? 'boss' : 'mine'} ${cls}">
      <div class="cf-name">${name}</div>
      <div class="cf-art">${artIn}</div>
      <div class="cf-type">${type}</div>
      <div class="cf-text">${text}</div>
    </div>`;
  };
  const curseFace = (id, owner = '', cls = '') => face({ kind: 'curse', ...CURSES[id], owner, cls });
  const sigilFace = (cls = '') => face({ kind: 'sigil', ...SIG, cls });

  // The art window alone, for a chain row (bp-link-art's place).
  const thumb = (kind, icon) => (kind === 'curse'
    ? `<div class="cf-thumb curse"><span class="ico">skull</span></div>`
    : `<div class="cf-thumb sigil"><img src="${IMG()}/sigils/${icon}.png" alt=""></div>`);

  // The card info panel for a curse: the skull, its name, "Curse · whose",
  // the effect (panels.rs detail_panel, with whose added).
  const curseDetail = (id, owner) => `
    <div class="cd">
      <div class="cd-top">${thumb('curse')}<div class="cd-k">${ico('skull')}<b>Curse</b><i>${owner || 'Yours'}</i></div></div>
      <h2>${CURSES[id].name}</h2>
      <div class="tdc-text"><p>${CURSES[id].text}</p></div>
    </div>`;

  // The showcase: the face at the middle of the field, the activation's
  // white rings stepping out over it (hud.rs BOOM_STEPS, here 3 of 4 in).
  const showcase = f => `
    <div class="ca-show">
      ${f}
      <div class="ca-boom"><i style="--s:.45"></i><i style="--s:.65"></i><i style="--s:.85"></i></div>
    </div>`;

  // Render the battle (shadow or not) with `patch`, `layer` on top; with
  // `detail`, that markup in the card info panel.
  const run = shadow => (shadow ? D.run : D.runNormal);
  const view = ({ shadow = true, patch = {}, layer = '', detail }) => () => {
    const keepB = D.battle, keepR = D.run;
    D.run = run(shadow);
    D.battle = { ...keepB, actions: [], damage: 0, handFocus: -1, ...patch };
    try {
      let html = (shadow ? S['battle-shadow'] : S.battle)();
      if (detail) html = html.replace(/(<aside class="detail td-card[^>]*>)[\s\S]*?(<\/aside>)/, `$1${detail}$2`).replace('detail td-card panel', 'detail td-card panel is-curse');
      return html.replace(/<div class="overlay"><\/div><\/div>\s*$/, `${layer}<div class="overlay"></div></div>`).replace('scr-battle', 'scr-battle scr-ca');
    } finally { D.battle = keepB; D.run = keepR; }
  };

  // The boss's turn, Standby Phase: the field both curses fire on.
  const BOSS_FIELD = {
    turn: 4, phase: 'SP',
    you: { name: 'Seto Kaiba', portrait: 'SetoKaiba.png', lp: 5400, max: 8000, hand: 5, deck: 28, gy: 3 },
    opp: { name: BOSS, portrait: 'YugiMuto.png', lp: 4900, max: 8000, hand: 5, deck: 30, gy: 2 },
    oppMon: [null, [46986414, 'atk'], null, null, null],
    oppST: [null, ['back', 'set'], ['back', 'set'], null, null],
    youMon: [null, [89631139, 'atk'], null, [70781052, 'def'], null],
    youST: [['back', 'set'], null, null, null, null],
    hand: [17358176, 4206964, 46130346, 89631139, 70781052],
    ribbon: [['a', 'Select'], ['dpad', 'Move'], ['y', 'Details']],
  };

  // 1. The boss's curse fires: Rain of Mercy's face, +400 over their half.
  S['ca-show-boss'] = view({
    patch: BOSS_FIELD,
    layer: `${showcase(curseFace('rain_of_mercy', BOSS))}<div class="ca-lp up opp">+400</div>`,
  });

  // 2. Your curse fires: Shadow Toll at the end of your turn, -200 on yours.
  S['ca-show-you'] = view({
    patch: { ...BOSS_FIELD, turn: 5, phase: 'EP', you: { ...BOSS_FIELD.you, lp: 5200 } },
    layer: `${showcase(curseFace('tax'))}<div class="ca-lp down you">-200</div>`,
  });

  // 3. Your sigil fires (an ordinary duel): Immortal Dark Magic's face.
  S['ca-show-sigil'] = view({
    shadow: false,
    patch: { ...D.sigilAct.battle, ribbon: [['a', 'Select'], ['dpad', 'Move'], ['y', 'Details']] },
    layer: showcase(sigilFace()),
  });

  // 4. Both of the boss's curses trigger in their first Standby Phase: two
  // chain links, each with the skull for art and the boss's tag; the card
  // info panel shows the highlighted one.
  S['ca-chain'] = view({
    patch: { ...BOSS_FIELD, turn: 2, ribbon: [['a', 'Select'], ['dpad', 'Move / chain'], ['y', 'Details']] },
    detail: curseDetail('rain_of_mercy', BOSS),
    layer: `
    <div class="bp-top"><div class="bp-window panel enter" style="--i:2">
      <div class="bp-event"><span class="opp-n">${BOSS}</span>'s curses activated: <b class="mg">Time Limit</b> and <b class="mg">Rain of Mercy</b>.</div>
      <div class="bp-chain">
        <div class="bp-chain-h"><span>Chain · 2 links</span><i>resolves top first</i></div>
        <div class="bp-chain-list ca-list">
          ${[['rain_of_mercy', 2, true], ['time_limit', 1, false]].map(([id, n, newest], k) => `
          <div class="bp-link opp ca-curse-link ${newest ? 'newest' : ''} enter" style="--i:${3 + k}">
            <span class="bp-ln">${n}</span>
            ${thumb('curse')}
            <span class="bp-link-name">${CURSES[id].name}</span>
            <span class="ca-kind">${ico('skull')}Curse</span>
            <span class="bp-owner opp">${BOSS}</span>
          </div>`).join('')}
        </div>
      </div>
      <div class="bp-question">Activate the effect of a card?</div>
      <div class="bp-yn">${btn({ label: 'Yes', cls: 'small wp-btn', i: 6 })}${btn({ label: 'No', key: 'a', cls: 'small wp-btn focus primary', i: 7 })}</div>
    </div></div>`,
  });

  // 5. The faces side by side, with what they replace.
  S['ca-faces'] = () => {
    const col = (title, sub, inner) => `<div class="caf-col"><div class="caf-h"><b>${title}</b><span>${sub}</span></div><div class="caf-face">${inner}</div></div>`;
    const keep = D.run; D.run = D.runNormal;
    try {
      return `<div class="scr scr-caf"><div class="bgfx"><i class="l1"></i><i class="l2"></i><i class="l3"></i><i class="l4"></i></div>
      <header class="caf-head"><h1>Sigil &amp; curse faces</h1><span>What the duel shows when one activates, in place of the blank card</span></header>
      <div class="caf-row">
        ${col('Today', 'Every sigil and curse', `<img class="caf-blank" src="${TEX()}/unknown.jpg" alt="">`)}
        <div class="caf-arrow">${ico('arrow_forward')}</div>
        ${col('Your sigil', 'Its icon', sigilFace('big'))}
        ${col('Your curse', 'Skull · Yours', curseFace('tax', '', 'big'))}
        ${col('Boss curse', 'Skull · their name', curseFace('rain_of_mercy', BOSS, 'big'))}
      </div>
      <div class="caf-small">
        <div class="caf-sh">In a chain row</div>
        <div class="caf-links">
          <div class="bp-link you newest"><span class="bp-ln">3</span>${thumb('sigil', SIG.icon)}<span class="bp-link-name">${SIG.name}</span><span class="ca-kind is-sig">${ico('auto_awesome')}Sigil</span><span class="bp-owner you">You</span></div>
          <div class="bp-link you"><span class="bp-ln">2</span>${thumb('curse')}<span class="bp-link-name">${CURSES.tax.name}</span><span class="ca-kind">${ico('skull')}Curse</span><span class="bp-owner you">You</span></div>
          <div class="bp-link opp"><span class="bp-ln">1</span>${thumb('curse')}<span class="bp-link-name">${CURSES.rain_of_mercy.name}</span><span class="ca-kind">${ico('skull')}Curse</span><span class="bp-owner opp">${BOSS}</span></div>
        </div>
      </div>
      <div class="overlay"></div></div>`;
    } finally { D.run = keep; }
  };

  window.CURSE_SCREENS = ['ca-show-boss', 'ca-show-you', 'ca-show-sigil', 'ca-chain', 'ca-faces'];
  for (const s of window.CURSE_SCREENS) if (!window.SCREEN_ORDER.includes(s)) window.SCREEN_ORDER.push(s);
})();
