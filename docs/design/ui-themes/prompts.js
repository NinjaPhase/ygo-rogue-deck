// Battle prompts: what the duel asks you while effects resolve
// (ui/src/battle/prompt.rs window_prompt, selection.rs, screens/duel/prompt.rs
// and card_list.rs). Each one is drawn over the battle screen (SCREENS.battle).
//
// Shared parts:
//  - the "source strip": the card asking (its art), its name as a kicker and
//    the question under it. The card's name leaves the sentence ("Last Will:
//    Special Summon ..." becomes LAST WILL over "Special Summon ..."), and a
//    parenthesised aside becomes a hint line with an info icon, so long
//    prompts read as a title, a question and a footnote instead of one
//    wrapped sentence;
//  - a banner at the top for choices made on the field or in the hand (the
//    field stays visible, no dimmer), a modal for choices made from a list;
//  - cards are always shown as cards (never "Name (Deck)" text buttons), the
//    focused one described in the card panel on the left;
//  - the buttons carry their controller key.
(function () {
  const D = window.DATA, S = window.SCREENS, H = window.H;
  const { ico, card, art, btn, keycap, fmt } = H;
  const IMG = () => window.IMG;
  const yg = rel => `<img class="yg" src="${IMG()}/icons/ygo/${rel}" alt="">`;

  // Cards used here: [name, attr, race/kind, level, atk, def, text].
  const C = {
    85602018: ['Last Will', 'SPELL', 'Spell', 0, 0, 0, 'If a monster you control is sent to your GY this turn, you can Special Summon 1 monster with 1500 or less ATK from your Deck, in face-up Attack Position. You can only apply this effect once while this card is face-up on the field.'],
    76075810: ['Throwstone Unit', 'EARTH', 'Warrior', 4, 900, 2000, 'You can Tribute 1 Warrior monster; destroy 1 face-up monster on the field with DEF less than or equal to this card\'s ATK.'],
    83764718: ['Monster Reborn', 'SPELL', 'Spell', 0, 0, 0, 'Target 1 monster in either GY; Special Summon it.'],
    61587183: ['Dark Scorpion - Chick the Yellow', 'DARK', 'Warrior', 3, 1000, 1000, 'When this card inflicts Battle Damage to your opponent: You can activate 1 of these effects. ● Target 1 card on the field; return that target to the hand. ● Look at the top card of your opponent\'s Deck, then place it on the top or bottom of the Deck.'],
    74701381: ['DNA Surgery', 'TRAP', 'Continuous Trap', 0, 0, 0, 'Declare 1 Type. All face-up monsters on the field become that Type.'],
    56769674: ['DNA Transplant', 'TRAP', 'Continuous Trap', 0, 0, 0, 'Declare 1 Attribute. All face-up monsters on the field become that Attribute.'],
    43711255: ['Prohibition', 'SPELL', 'Continuous Spell', 0, 0, 0, 'Declare 1 card name. Cards with that name, and their effects, cannot be used. Cards already on the field are not affected (including face-down cards).'],
    58577036: ['Reasoning', 'SPELL', 'Spell', 0, 0, 0, 'Your opponent declares a Monster Card Level. Excavate cards from the top of your Deck until you excavate a monster that can be Normal Summoned/Set. If that monster\'s Level is the declared Level, send the excavated cards to the GY. Otherwise, Special Summon the excavated monster, also send the remaining cards to the GY.'],
    17078030: ['Wall of Revealing Light', 'TRAP', 'Continuous Trap', 0, 0, 0, 'Activate by paying any multiple of 1000 Life Points. Monsters your opponent controls cannot attack if their ATK is less than or equal to the amount you paid.'],
    71625222: ['Time Wizard', 'LIGHT', 'Spellcaster', 2, 500, 400, 'Once per turn: You can toss a coin and call it. If you call it right, destroy all monsters your opponent controls. If you call it wrong, destroy as many monsters you control as possible, and if you do, take damage equal to half the total ATK those destroyed monsters had while face-up on the field.'],
    80604091: ['Ultimate Offering', 'TRAP', 'Continuous Trap', 0, 0, 0, 'During your Main Phase or your opponent\'s Battle Phase: You can pay 500 LP; immediately after this effect resolves, Normal Summon/Set 1 monster.'],
    12607053: ['Waboku', 'TRAP', 'Normal Trap', 0, 0, 0, 'You take no battle damage this turn. Your monsters cannot be destroyed by battle this turn.'],
    3819470: ['Seven Tools of the Bandit', 'TRAP', 'Counter Trap', 0, 0, 0, 'When a Trap Card is activated: Pay 1000 LP; negate the activation, and if you do, destroy it.'],
    97077563: ['Call of the Haunted', 'TRAP', 'Continuous Trap', 0, 0, 0, 'Activate this card by targeting 1 monster in your GY; Special Summon that target in Attack Position. When this card leaves the field, destroy that monster. When that monster is destroyed, destroy this card.'],
    53129443: ['Dark Hole', 'SPELL', 'Spell', 0, 0, 0, 'Destroy all monsters on the field.'],
    77414722: ['Magic Jammer', 'TRAP', 'Counter Trap', 0, 0, 0, 'When a Spell Card is activated: Discard 1 card; negate the activation, and if you do, destroy it.'],
    // Monsters
    89631139: ['Blue-Eyes White Dragon', 'LIGHT', 'Dragon', 8, 3000, 2500, 'This legendary dragon is a powerful engine of destruction. Virtually invincible, very few have faced this awesome creature and lived to tell the tale.'],
    70781052: ['Summoned Skull', 'DARK', 'Fiend', 6, 2500, 1200, 'A fiend with dark powers for confusing the enemy. Among the Fiend-Type monsters, this monster boasts considerable force.'],
    36996508: ['Dark Magician', 'DARK', 'Spellcaster', 7, 2500, 2100, 'The ultimate wizard in terms of attack and defense.'],
    26202165: ['Sangan', 'DARK', 'Fiend', 3, 1000, 600, 'If this card is sent from the field to the GY: Add 1 monster with 1500 or less ATK from your Deck to your hand.'],
    78010363: ['Witch of the Black Forest', 'DARK', 'Spellcaster', 4, 1100, 1200, 'If this card is sent from the field to the GY: Add 1 monster with 1500 or less DEF from your Deck to your hand.'],
    91152256: ['Celtic Guardian', 'EARTH', 'Warrior', 4, 1400, 1200, 'An elf who learned to wield a sword, he baffles enemies with lightning-swift attacks.'],
    15025844: ['Mystical Elf', 'LIGHT', 'Spellcaster', 4, 800, 2000, 'A delicate elf that lacks offense, but has a terrific defense backed by mystical power.'],
    40640057: ['Kuriboh', 'DARK', 'Fiend', 1, 300, 200, 'During damage calculation, if your opponent\'s monster attacks (Quick Effect): You can discard this card; you take no battle damage from that battle.'],
    54652250: ['Man-Eater Bug', 'EARTH', 'Insect', 2, 450, 600, 'FLIP: Target 1 monster on the field; destroy that target.'],
    41392891: ['Feral Imp', 'DARK', 'Fiend', 4, 1300, 1400, 'A playful little fiend that lurks in the dark, waiting to attack an unwary enemy.'],
    90357090: ['Silver Fang', 'EARTH', 'Beast', 3, 1200, 800, 'A snow wolf that\'s beautiful to the eye, but absolutely deadly in battle.'],
    83011277: ['Mystic Tomato', 'DARK', 'Plant', 4, 1400, 1100, 'When this card is destroyed by battle and sent to the GY: You can Special Summon 1 DARK monster with 1500 or less ATK from your Deck, in Attack Position.'],
    95956346: ['Shining Angel', 'LIGHT', 'Fairy', 4, 1400, 800, 'When this card is destroyed by battle and sent to the GY: You can Special Summon 1 LIGHT monster with 1500 or less ATK from your Deck, in Attack Position.'],
    88819587: ['Baby Dragon', 'WIND', 'Dragon', 3, 1200, 700, 'Much more than just a child, this dragon is gifted with untapped power.'],
    17985575: ['Lord of D.', 'DARK', 'Spellcaster', 4, 1200, 1100, 'Neither player can target Dragon monsters on the field with card effects.'],
    11091375: ['Luster Dragon', 'WIND', 'Dragon', 4, 1900, 1600, 'This dragon feeds on emerald. Its beauty and power has drawn many to their doom.'],
    67724379: ['Koumori Dragon', 'DARK', 'Dragon', 4, 1500, 1200, 'A vicious, fire-breathing dragon whose wicked flame corrupts the souls of its victims.'],
    75356564: ['Petit Dragon', 'WIND', 'Dragon', 2, 600, 700, 'A very small dragon known for its vicious attacks.'],
    41462083: ['Thousand Dragon', 'WIND', 'Dragon', 7, 2400, 2000, 'A time-twisted dragon, aged a thousand years.'],
    38033121: ['Dark Magician Girl', 'DARK', 'Spellcaster', 6, 2000, 1700, 'Gains 300 ATK for every "Dark Magician" or "Magician of Black Chaos" in either player\'s GY.'],
    31560081: ['Magician of Faith', 'LIGHT', 'Spellcaster', 1, 300, 400, 'FLIP: Target 1 Spell in your GY; add that target to your hand.'],
    21417692: ['Dark Elf', 'DARK', 'Spellcaster', 4, 2000, 800, 'This card requires a cost of 1000 of your own Life Points to attack.'],
    69140098: ['Gemini Elf', 'EARTH', 'Spellcaster', 4, 1900, 900, 'Elf twins that alternate their attacks.'],
    48305365: ['Axe Raider', 'EARTH', 'Warrior', 4, 1700, 1150, 'An axe-wielding monster of tremendous strength and agility.'],
    11321183: ['Dark Blade', 'DARK', 'Warrior', 4, 1800, 1500, 'They say he is a dragon-manipulating warrior from the dark world.'],
    93221206: ['Ancient Elf', 'LIGHT', 'Spellcaster', 4, 1450, 1200, 'This elf is rumored to have lived for thousands of years.'],
    13039848: ['Giant Soldier of Stone', 'EARTH', 'Rock', 3, 1300, 2000, 'A giant warrior made of stone. A punch from this creature has earth-shaking results.'],
  };
  // The field plates' figures for the monsters placed here.
  Object.assign(D.fieldStats, Object.fromEntries(Object.entries(C).filter(([, c]) => c[3] > 0)
    .map(([id, c]) => [id, [c[1].toLowerCase(), c[2].toLowerCase(), c[4], c[5]]]).filter(([id]) => !D.fieldStats[id])));
  const info = id => {
    const c = C[id];
    if (!c) return D.battle.detail;
    const [name, attr, race, level, atk, def, text] = c;
    if (level === 0) return { id, name, attr: attr === 'TRAP' ? 'TRAP' : 'SPELL', race, level: 0, atk: 0, def: 0, text, st: true };
    return { id, name, attr, race, level, atk, def, text };
  };
  const nm = id => (C[id] ? C[id][0] : '');

  // Render the battle with `patch` applied to D.battle, then put `layer` over it.
  const withBattle = (patch, layer, post = h => h) => {
    const keep = D.battle;
    D.battle = { ...keep, actions: [], damage: 0, handFocus: -1, ...patch };
    try {
      let html = S.battle();
      html = post(html);
      // The Spell/Trap detail panel: no Level / ATK / DEF row.
      if (D.battle.detail?.st) html = html.replace('<div class="tdc-stats">', '<div class="tdc-stats st-only">').replace(/<img class="yg" src="[^"]*monster_types\/type_[a-z_]*(spell|trap)\.png" alt="">/, '');
      return html.replace(/<div class="overlay"><\/div><\/div>\s*$/, `${layer}<div class="overlay"></div></div>`);
    } finally { D.battle = keep; }
  };

  // The card asking: its art, its name, the question, an optional hint.
  const source = ({ id, what = 'Effect', q, hint, count }) => `
    <div class="bp-src">
      ${card(id, 'bp-src-card')}
      <div class="bp-src-txt">
        <span class="bp-kicker"><b>${nm(id)}</b><i>${what}</i></span>
        <div class="bp-q">${q}</div>
        ${hint ? `<div class="bp-hint"><i class="bp-i">i</i><span>${hint}</span></div>` : ''}
      </div>
      ${count ? `<div class="bp-count"><b>${count[0]}</b><span>/ ${count[1]}</span></div>` : ''}
    </div>`;
  const kbtn = (label, key, cls = '', i = 0, icon) => btn({ label, key, cls: `small ${cls}`, i, icon });
  const foot = (...btns) => `<div class="bp-foot">${btns.join('')}</div>`;
  const modal = (inner, cls = '') => `<div class="bp-dim"><div class="bp-modal panel ${cls} enter" style="--i:2">${inner}</div></div>`;
  const banner = (inner, cls = '') => `<div class="bp-top"><div class="bp-banner panel ${cls} enter" style="--i:2">${inner}</div></div>`;
  // A card tile in a pick list: [id, state] ('' | 'focus' | 'picked' | 'off').
  const tile = (id, state = '', extra = '', k = 0) => `
    <div class="bp-tile ${state} enter" style="--i:${3 + Math.min(k, 10)}">
      ${card(id)}
      ${state.includes('picked') ? `<span class="bp-check">${ico('check')}</span>` : ''}
      ${extra}
    </div>`;
  const atkTag = id => (C[id] && C[id][3] ? `<span class="bp-stat">${yg('stats/stat_atk.png')}${C[id][4]}</span>` : '');
  const ribbon = keys => keys; // passed straight to D.battle.ribbon

  // The opponent's turn field the prompts share (your Main Phase ones patch it).
  const FIELD = {
    turn: 6, phase: 'BP',
    oppMon: [null, [38033121, 'atk'], null, [36996508, 'atk'], null],
    oppST: [null, ['back', 'set'], [53129443, 'up'], null, null],
    youMon: [null, [76075810, 'atk'], [70781052, 'atk'], [15025844, 'def'], null],
    youST: [[97077563, 'up'], ['back', 'set'], null, [85602018, 'up'], null],
    hand: [89631139, 11091375, 26202165, 75356564, 4206964],
  };

  // ------------------------------------------------------------ 1. chain
  // A response window with a chain building: the links as rows, newest on
  // top (it resolves first), each with its card and who played it. The
  // question is the same Yes / No as the single prompt.
  S['bp-chain'] = () => {
    // Newest first; a long chain scrolls (here 5 links, 3 rows shown).
    const links = [[12607053, 'opp'], [97077563, 'you'], [3819470, 'opp'], [77414722, 'you'], [53129443, 'opp']];
    const who = s => (s === 'you' ? 'You' : 'Yugi Muto');
    return withBattle({ ...FIELD, phase: 'M1', detail: info(12607053), ribbon: [['a', 'Select'], ['dpad', 'Move / scroll chain'], ['y', 'Details']] }, `
    <div class="bp-top"><div class="bp-window panel enter" style="--i:2">
      <div class="bp-event"><span class="opp-n">Yugi Muto</span> chained <b class="mg">Waboku</b> to your <b>Call of the Haunted</b>.</div>
      <div class="bp-chain">
        <div class="bp-chain-h"><span>Chain · ${links.length} links</span><i>resolves top first</i></div>
        <div class="bp-chain-list">
        ${links.map(([id, s], k) => `
        <div class="bp-link ${s} ${k === 0 ? 'newest' : ''} enter" style="--i:${3 + k}">
          <span class="bp-ln">${links.length - k}</span>
          ${art(id, 'bp-link-art')}
          <span class="bp-link-name">${nm(id)}</span>
          <span class="bp-owner ${s}">${who(s)}</span>
        </div>`).join('')}
        <div class="bp-scroll"><i></i></div></div>
      </div>
      <div class="bp-question">Activate the effect of a card?</div>
      <div class="bp-yn">${kbtn('Yes', '', 'wp-btn', 6)}${kbtn('No', 'a', 'wp-btn focus primary', 7)}</div>
    </div></div>`);
  };

  // ------------------------------------------------------------ 2. field target
  // Choosing on the field (Throwstone Unit): a banner over the top of the
  // field, the long prompt as the card's name and the question; the cards
  // you can choose outlined with a reticle, the others dimmed.
  S['bp-target'] = () => withBattle({
    ...FIELD, phase: 'M1',
    oppMon: [[31560081, 'def', 'bp-can'], [38033121, 'atk', 'bp-no'], null, [69140098, 'atk', 'bp-can bp-aim'], null],
    youMon: [null, [76075810, 'atk', 'bp-src-z'], [70781052, 'atk', 'bp-no'], [15025844, 'def', 'bp-no'], null],
    detail: info(69140098),
    ribbon: [['a', 'Choose'], ['dpad', 'Move'], ['y', 'Details'], ['b', 'Cancel']],
  }, banner(`
    ${source({ id: 76075810, q: 'Choose a face-up monster with DEF less than or equal to 1,200 ATK', count: [0, 1] })}
    <div class="bp-banner-btns">${kbtn('Cancel', 'b', 'bp-cancel', 4)}</div>`, 'wide'));

  // ------------------------------------------------------------ 3. deck pick
  // Last Will: a card from the Deck. The question is the title, its
  // parenthesis ("Done: wait ...") the hint and the second button.
  S['bp-deck'] = () => {
    const ids = [26202165, 78010363, 83011277, 95956346, 41392891, 91152256, 90357090, 54652250, 40640057, 88819587];
    return withBattle({ ...FIELD, detail: info(83011277), ribbon: [['a', 'Special Summon'], ['y', 'Wait instead'], ['dpad', 'Move'], ['select', 'Details']] }, modal(`
      ${source({ id: 85602018, what: 'From your Deck', q: 'Special Summon a monster with 1500 or less ATK from your Deck?', hint: 'Or wait: Last Will stays ready until one of your monsters goes to the GY this turn' })}
      <div class="bp-where">${ico('style')}<b>Your Deck</b><i>${ids.length} of 29 cards can be chosen</i></div>
      <div class="bp-grid">${ids.map((id, k) => tile(id, k === 2 ? 'focus' : '', atkTag(id), k)).join('')}</div>
      ${foot(kbtn('Wait instead', 'y', '', 8), kbtn('Special Summon', 'a', 'primary', 9))}`, 'deck'));
  };

  // ------------------------------------------------------------ 4. graveyard viewer
  // A Graveyard (or banished cards, the Extra Deck): tabs for each pile, the
  // count in each, newest first; LB / RB change pile. Nothing to choose, so
  // no dimmed cards and only Close.
  const GY = [70781052, 53129443, 26202165, 40640057, 4206964, 91152256, 55144522, 41392891, 12580477, 90357090, 72302403, 54652250, 83011277, 88819587];
  S['bp-gy'] = () => withBattle({ ...FIELD, phase: 'M1', detail: info(26202165), ribbon: [['lb', ''], ['rb', 'Change pile'], ['dpad', 'Move'], ['select', 'Details'], ['b', 'Close']] }, modal(`
    <div class="bp-tabs">
      ${keycap('lb')}
      <button class="bp-tab on">${ico('delete')}Your GY<span class="n">${GY.length}</span></button>
      <button class="bp-tab">${ico('delete')}Yugi's GY<span class="n">6</span></button>
      <button class="bp-tab">${ico('close')}Banished<span class="n">2</span></button>
      <button class="bp-tab">${ico('layers')}Extra<span class="n">3</span></button>
      ${keycap('rb')}
    </div>
    <div class="bp-grid scroll">${GY.map((id, k) => tile(id, k === 2 ? 'focus' : '', k === 0 ? '<span class="bp-newest">Newest</span>' : '', k)).join('')}
      <div class="bp-scroll"><i></i></div></div>
    ${foot(kbtn('Close', 'b', '', 9))}`, 'gy'));

  // ------------------------------------------------------------ 5. graveyard pick
  // Monster Reborn: either Graveyard, a section each. Cards that can't be
  // chosen (Spells, Traps) are dimmed, not hidden, so the pile still reads
  // as the pile; the one chosen has a check and is the focus.
  S['bp-gy-pick'] = () => {
    const yours = [70781052, 53129443, 26202165, 40640057, 4206964, 91152256, 55144522];
    const theirs = [38033121, 31560081, 5318639, 21417692, 77414722, 69140098];
    const monster = id => C[id] && C[id][3] > 0;
    const sec = (title, ids, at) => `
      <div class="bp-sec"><div class="bp-sec-h">${title}<span class="n">${ids.filter(monster).length} can be chosen</span></div>
      <div class="bp-grid">${ids.map((id, k) => tile(id, !monster(id) ? 'off' : id === at ? 'picked focus' : '', '', k)).join('')}</div></div>`;
    return withBattle({ ...FIELD, phase: 'M1', detail: info(38033121), ribbon: [['a', 'Choose'], ['dpad', 'Move'], ['select', 'Details'], ['b', 'Cancel']] }, modal(`
      ${source({ id: 83764718, what: 'Either Graveyard', q: 'Choose a monster in either GY to Special Summon', count: [1, 1] })}
      ${sec('Your Graveyard', yours)}
      ${sec('Yugi\'s Graveyard', theirs, 38033121)}
      ${foot(kbtn('Cancel', 'b', '', 8), kbtn('Special Summon', 'a', 'primary focus', 9))}`, 'gy-pick'));
  };

  // ------------------------------------------------------------ 6. hand pick
  // Choosing in the hand (a discard): the banner counts the picks; picked
  // cards rise with a check, the others you can pick are lit, the rest dim.
  const handCls = (html, classes) => {
    let k = 0;
    return html.replace(/class="card h /g, () => `class="card h ${classes[k++] || ''} `);
  };
  S['bp-hand'] = () => withBattle({ ...FIELD, phase: 'M1', handFocus: 3, hand: [89631139, 11091375, 26202165, 75356564, 4206964, 41462083], detail: info(75356564),
    ribbon: [['a', 'Pick'], ['dpad', 'Move'], ['y', 'Details'], ['b', 'Undo pick']] },
  banner(`
    ${source({ id: 77414722, what: 'Cost', q: 'Choose 2 Dragon monsters to discard', count: [1, 2] })}
    <div class="bp-banner-btns">${kbtn('Discard', 'x', 'disabled', 4)}</div>`, 'wide'),
  h => handCls(h, ['bp-h-picked', 'bp-h-can', 'bp-h-no', 'bp-h-can', 'bp-h-no', 'bp-h-can']));

  // ...and once enough are picked: the question with the cards picked.
  S['bp-hand-confirm'] = () => withBattle({ ...FIELD, phase: 'M1', handFocus: -1, hand: [89631139, 11091375, 26202165, 75356564, 4206964, 41462083], detail: info(75356564),
    ribbon: [['a', 'Select'], ['dpad', 'Move'], ['b', 'Back to picking']] },
  modal(`
    ${source({ id: 77414722, what: 'Cost', q: 'Discard these 2 cards?' })}
    <div class="bp-preview">${[89631139, 75356564].map((id, k) => `<div class="bp-pv enter" style="--i:${3 + k}">${card(id)}<span>${nm(id)}</span></div>`).join('')}</div>
    ${foot(kbtn('No', 'b', '', 6), kbtn('Discard', 'a', 'primary focus', 7))}`, 'confirm'),
  h => handCls(h, ['bp-h-picked', '', '', 'bp-h-picked', '', '']));

  // ------------------------------------------------------------ 6b. hand size limit
  // End Turn with more cards than the limit: the same hand pick, asked by
  // the rule instead of a card. Its face is an icon in the card's frame (no
  // card is invented for it); no Cancel, the discard is mandatory.
  const rule = ({ icon, name, what, q, hint, count }) => `
    <div class="bp-src">
      <div class="bp-src-rule">${ico(icon)}</div>
      <div class="bp-src-txt">
        <span class="bp-kicker"><b>${name}</b><i>${what}</i></span>
        <div class="bp-q">${q}</div>
        ${hint ? `<div class="bp-hint"><i class="bp-i">i</i><span>${hint}</span></div>` : ''}
      </div>
      ${count ? `<div class="bp-count"><b>${count[0]}</b><span>/ ${count[1]}</span></div>` : ''}
    </div>`;
  const LIMIT_HAND = [89631139, 11091375, 26202165, 75356564, 4206964, 41462083, 40640057, 88819587];
  const LIMIT = { icon: 'back_hand', name: 'Hand size limit', what: 'End Phase' };
  S['bp-hand-limit'] = () => withBattle({ ...FIELD, phase: 'EP', handFocus: 6, hand: LIMIT_HAND, detail: info(40640057),
    ribbon: [['a', 'Pick'], ['dpad', 'Move'], ['y', 'Details'], ['b', 'Undo pick']] },
  banner(`
    ${rule({ ...LIMIT, q: 'Discard 2 cards to end your turn', hint: 'Your hand size limit is 6 · you hold 8', count: [1, 2] })}
    <div class="bp-banner-btns">${kbtn('Discard', 'x', 'disabled', 4)}</div>`, 'wide'),
  h => handCls(h, ['bp-h-can', 'bp-h-can', 'bp-h-can', 'bp-h-picked', 'bp-h-can', 'bp-h-can', 'bp-h-can', 'bp-h-can']));

  S['bp-hand-limit-confirm'] = () => withBattle({ ...FIELD, phase: 'EP', handFocus: -1, hand: LIMIT_HAND, detail: info(75356564),
    ribbon: [['a', 'Select'], ['dpad', 'Move'], ['b', 'Back to picking']] },
  modal(`
    ${rule({ ...LIMIT, q: 'Discard these 2 cards?' })}
    <div class="bp-preview">${[75356564, 40640057].map((id, k) => `<div class="bp-pv enter" style="--i:${3 + k}">${card(id)}<span>${nm(id)}</span></div>`).join('')}</div>
    ${foot(kbtn('No', 'b', '', 6), kbtn('Discard', 'a', 'primary focus', 7))}`, 'confirm'),
  h => handCls(h, ['', '', '', 'bp-h-picked', '', '', 'bp-h-picked', '']));

  // ------------------------------------------------------------ 7. extra summon
  // Ultimate Offering's extra summon: today a row of text buttons ("Summon
  // Luster Dragon", "Set Luster Dragon", ... "Don't summon"). Instead: a
  // banner, the monsters you can summon lit in the hand, Summon / Set over
  // the focused one as in your Main Phase.
  S['bp-summon'] = () => withBattle({ ...FIELD, phase: 'M1', handFocus: 1, hand: [89631139, 11091375, 26202165, 75356564, 4206964], detail: info(11091375),
    actions: [{ label: 'Summon', icon: 'north_east', key: 'a' }, { label: 'Set', icon: 'layers', key: 'x' }],
    ribbon: [['a', 'Summon'], ['x', 'Set'], ['dpad', 'Move'], ['y', 'Details'], ['b', 'Don\'t summon']] },
  banner(`
    ${source({ id: 80604091, what: 'Extra summon', q: 'Normal Summon or Set 1 monster' })}
    <div class="bp-banner-btns">${kbtn('Don\'t summon', 'b', '', 4)}</div>`, 'wide'),
  h => handCls(h, ['bp-h-no', 'bp-h-can', 'bp-h-can', 'bp-h-can', 'bp-h-no']));

  // ------------------------------------------------------------ 8. option
  // "Activate 1 of these effects" with long options: full-width rows, the
  // text left-aligned and wrapping, a number for each. Not Yes/No-sized
  // buttons with sentences squeezed into them.
  S['bp-option'] = () => {
    const opts = [
      ['arrow_back', 'Target 1 card on the field; return it to the hand'],
      ['visibility', 'Look at the top card of your opponent\'s Deck and leave it on top'],
      ['swap_vert', 'Look at the top card of your opponent\'s Deck and put it on the bottom'],
    ];
    return withBattle({ ...FIELD, detail: info(61587183), youMon: [null, [61587183, 'atk', 'just-in'], [70781052, 'atk'], [15025844, 'def'], null],
      ribbon: [['a', 'Choose'], ['dpad', 'Move'], ['y', 'Details']] }, modal(`
      ${source({ id: 61587183, what: 'Battle damage', q: 'Activate 1 of these effects' })}
      <div class="bp-opts">${opts.map(([icon, t], k) => `
        <button class="bp-opt ${k === 1 ? 'focus' : ''} enter" style="--i:${3 + k}"><span class="bp-on">${k + 1}</span>${ico(icon)}<span class="bp-ot">${t}</span>${k === 1 ? keycap('a') : ''}</button>`).join('')}
      </div>`, 'option'));
  };

  // ------------------------------------------------------------ 9. declare: Type
  const TYPES = ['Aqua', 'Beast', 'Beast-Warrior', 'Dinosaur', 'Dragon', 'Fairy', 'Fiend', 'Fish', 'Insect', 'Machine', 'Plant', 'Psychic', 'Pyro', 'Reptile', 'Rock', 'Sea Serpent', 'Spellcaster', 'Thunder', 'Warrior', 'Winged Beast', 'Wyrm', 'Zombie'];
  const typeIcon = t => `monster_types/type_${t.toLowerCase().replace(/[- ]/g, '_')}.png`;
  // On the field now: the Types worth declaring are marked.
  const onField = { Spellcaster: 3, Warrior: 1, Fiend: 1 };
  S['bp-type'] = () => withBattle({ ...FIELD, phase: 'M1', detail: info(74701381), ribbon: [['a', 'Declare'], ['dpad', 'Move'], ['b', 'Back']] }, modal(`
    ${source({ id: 74701381, what: 'Declare', q: 'Declare a Type' })}
    <div class="bp-icons types">${TYPES.map((t, k) => `
      <button class="bp-ic ${t === 'Dragon' ? 'focus' : ''} enter" style="--i:${3 + Math.min(k, 12)}">${yg(typeIcon(t))}<span>${t}</span>${onField[t] ? `<i class="bp-onf">${onField[t]}</i>` : ''}</button>`).join('')}</div>
    <div class="bp-legend"><i class="bp-onf">3</i>on the field now</div>`, 'declare'));

  // ------------------------------------------------------------ 10. declare: Attribute
  const ATTRS = ['DARK', 'EARTH', 'FIRE', 'LIGHT', 'WATER', 'WIND'];
  S['bp-attr'] = () => withBattle({ ...FIELD, phase: 'M1', detail: info(56769674), ribbon: [['a', 'Declare'], ['dpad', 'Move'], ['b', 'Back']] }, modal(`
    ${source({ id: 56769674, what: 'Declare', q: 'Declare an Attribute' })}
    <div class="bp-icons attrs">${ATTRS.map((a, k) => `
      <button class="bp-ic big a-${a.toLowerCase()} ${a === 'LIGHT' ? 'focus' : ''} enter" style="--i:${3 + k}">${yg(`attributes/att_${a.toLowerCase()}.png`)}<span>${a}</span>${a === 'DARK' ? '<i class="bp-onf">3</i>' : a === 'EARTH' ? '<i class="bp-onf">1</i>' : a === 'LIGHT' ? '<i class="bp-onf">1</i>' : ''}</button>`).join('')}</div>`, 'declare attr'));

  // ------------------------------------------------------------ 11. declare: card name
  // Prohibition: hundreds of names. A search box (X opens the keyboard;
  // typing on a keyboard just filters), the cards seen in this duel first,
  // each row with its art and kind, the list scrolling.
  S['bp-name'] = () => {
    const seen = [[36996508, 'Monster'], [38033121, 'Monster'], [53129443, 'Spell'], [3819470, 'Counter Trap']];
    const rest = [[2314238, 'Dark Magic Attack', 'Spell'], [11321183, 'Dark Blade', 'Monster'], [21417692, 'Dark Elf', 'Monster'], [61587183, 'Dark Scorpion - Chick the Yellow', 'Monster']];
    const row = (id, name, kind, k, cls = '') => `<div class="bp-row ${cls} enter" style="--i:${4 + k}">${art(id, 'bp-row-art')}<span class="bp-row-n">${name}</span><span class="bp-row-k">${kind}</span></div>`;
    return withBattle({ ...FIELD, phase: 'M1', detail: info(36996508), ribbon: [['a', 'Declare'], ['x', 'Search'], ['dpad', 'Move'], ['select', 'Details'], ['b', 'Back']] }, modal(`
      ${source({ id: 43711255, what: 'Declare', q: 'Declare a card name' })}
      <div class="bp-search"><span class="bp-find">Find</span><span class="bp-typed">dark<i class="bp-caret"></i></span><span class="bp-matches">23 cards</span>${keycap('x')}</div>
      <div class="bp-list">
        <div class="bp-list-h">${ico('visibility')}Seen this duel</div>
        ${seen.map(([id, kind], k) => row(id, nm(id), kind, k, k === 0 ? 'focus' : '')).join('')}
        <div class="bp-list-h">${ico('menu_book')}All cards</div>
        ${rest.map(([id, n, kind], k) => row(id, n, kind, k + 4)).join('')}
        <div class="bp-scroll"><i></i></div>
      </div>`, 'name'));
  };

  // ------------------------------------------------------------ 12. declare: Level / number
  S['bp-number'] = () => withBattle({ ...FIELD, phase: 'M1', detail: info(58577036),
    oppST: [null, ['back', 'set'], [58577036, 'up', 'just-in'], null, null], ribbon: [['a', 'Declare'], ['dpad', 'Move'], ['select', 'Details']] }, modal(`
    ${source({ id: 58577036, what: 'Yugi\'s Spell · you declare', q: 'Declare a monster Level', hint: 'If the excavated monster has this Level, it goes to the GY instead of being summoned' })}
    <div class="bp-nums">${Array.from({ length: 12 }, (_, k) => `
      <button class="bp-num ${k === 3 ? 'focus' : ''} enter" style="--i:${3 + k}">${k < 3 ? '' : ''}<b>${k + 1}</b><span class="bp-stars">${yg('stats/stat_level.png')}</span></button>`).join('')}</div>`, 'number'));

  // ------------------------------------------------------------ 13. declare: LP
  // Wall of Revealing Light: any multiple of 1000 up to your LP. A stepper
  // (d-pad left / right a step, LB / RB to the ends), what you keep shown.
  S['bp-lp'] = () => withBattle({ ...FIELD, phase: 'M1', detail: info(17078030), ribbon: [['a', 'Pay'], ['dpad', '−/+ 1,000'], ['lb', ''], ['rb', 'Min / max'], ['b', 'Back']] }, modal(`
    ${source({ id: 17078030, what: 'Cost', q: 'Pay any multiple of 1,000 LP', hint: 'Yugi\'s monsters with this much ATK or less can\'t attack' })}
    <div class="bp-step">
      <button class="bp-arrow">${ico('arrow_back')}</button>
      <div class="bp-amount"><b>3,000</b><span>LP</span></div>
      <button class="bp-arrow">${ico('arrow_forward')}</button>
    </div>
    <div class="bp-ticks">${[1, 2, 3, 4, 5, 6].map(n => `<i class="${n <= 3 ? 'on' : ''} ${n === 3 ? 'at' : ''}"><span>${n},000</span></i>`).join('')}</div>
    <div class="bp-after"><span>You keep</span><b>3,150 LP</b><span class="bp-sep">·</span><span>stops</span><b class="mg">Dark Magician Girl</b><span>(2,000 ATK)</span></div>
    ${foot(kbtn('Back', 'b', '', 6), kbtn('Pay 3,000 LP', 'a', 'primary focus', 7))}`, 'lp'));

  // ------------------------------------------------------------ 14. coin call
  S['bp-coin'] = () => withBattle({ ...FIELD, phase: 'M1', detail: info(71625222), youMon: [null, [71625222, 'atk', 'just-in'], [70781052, 'atk'], [15025844, 'def'], null], ribbon: [['a', 'Call'], ['dpad', 'Move']] }, modal(`
    ${source({ id: 71625222, what: 'Coin toss', q: 'Call the coin toss', hint: 'Right: destroy all of Yugi\'s monsters. Wrong: destroy yours, and take half their ATK as damage' })}
    <div class="bp-coins">
      <button class="bp-coin focus enter" style="--i:3"><span class="bp-disc">${ico('crown')}</span><b>Heads</b></button>
      <button class="bp-coin enter" style="--i:4"><span class="bp-disc">${ico('star')}</span><b>Tails</b></button>
    </div>`, 'coin'));

  window.PROMPT_SCREENS = ['bp-chain', 'bp-target', 'bp-deck', 'bp-gy', 'bp-gy-pick', 'bp-hand', 'bp-hand-confirm', 'bp-hand-limit', 'bp-hand-limit-confirm', 'bp-summon', 'bp-option', 'bp-type', 'bp-attr', 'bp-name', 'bp-number', 'bp-lp', 'bp-coin'];
  for (const s of window.PROMPT_SCREENS) {
    if (!window.SCREEN_ORDER.includes(s)) window.SCREEN_ORDER.push(s);
    const f = S[s];
    S[s] = () => { const keep = D.run; D.run = D.runNormal; try { return f(); } finally { D.run = keep; } };
  }
  // The duel's sigil panel (screens.js, Trello #171), numbered after these.
  for (const s of ['sigil-overflow', 'sigil-closed', 'sigil-a-drawer', 'sigil-a-scrolled', 'sigil-b-ledger', 'sigil-c-flip']) {
    if (!window.SCREEN_ORDER.includes(s)) window.SCREEN_ORDER.push(s);
  }
})();
