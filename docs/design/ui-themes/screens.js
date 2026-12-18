// Markup for every mocked screen. Themes restyle (and may re-lay-out) it with
// CSS; a theme's optional themes/<t>.js can add decoration via
// THEME_HOOKS.decorate(screen, root) or replace a screen in THEME_HOOKS.screens.
(function () {
  const D = window.DATA;
  const IMG = () => window.IMG;
  const fmt = n => n.toLocaleString('en-US');

  const ico = (n, cls = '') => `<span class="ico ${cls}">${n}</span>`;
  const cardSrc = id => (id === 'back' ? `${window.TEX}/cover.png` : `${window.CARDS}/${id}.png`);
  const card = (id, cls = '', style = '') => `<div class="card ${cls}" style="${style}"><img src="${cardSrc(id)}" alt=""></div>`;
  // The card's artwork window, cropped from the full card scan (square box).
  const art = (id, cls = '') => `<div class="art ${cls}" style="background-image:url(${cardSrc(id)})"></div>`;
  const sigil = (icon, cls = '') => `<img class="sig ${cls}" src="${IMG()}/sigils/${icon}.png" alt="">`;
  const portrait = (file, cls = '') => `<img class="portrait ${cls}" src="${IMG()}/duelists/${file}" alt="">`;

  const btn = ({ label, icon, sub, cls = '', i = 0, badge, price, key }) => `
    <button class="btn ${cls} enter" style="--i:${i}">
      <span class="bg"></span><span class="shine"></span>
      ${icon ? ico(icon, 'bi') : ''}
      <span class="txt"><span class="lbl">${label}</span>${sub ? `<span class="sub">${sub}</span>` : ''}</span>
      ${price !== undefined ? `<span class="price">${ico('monetization_on')}${fmt(price)}</span>` : ''}
      ${badge ? `<span class="badge">${badge}</span>` : ''}
      ${key ? keycap(key, 'bk') : ''}
    </button>`;

  const chip = ({ icon, value, label, cls = '' }) =>
    `<div class="chip ${cls}">${icon ? ico(icon) : ''}<b class="v">${value}</b>${label ? `<span class="l">${label}</span>` : ''}</div>`;
  const coins = (v, cls = '') => chip({ icon: 'monetization_on', value: fmt(v), cls: 'coins ' + cls });
  const tag = (text, cls = '', icon) => `<span class="tag ${cls}">${icon ? ico(icon) : ''}${text}</span>`;
  const shadowTag = (cls = '') => tag('Shadow Duel', 'shadow ' + cls, 'skull');
  const pips = (n, of) =>
    `<div class="pips">${Array.from({ length: of }, (_, k) => `<i class="${k < n - 1 ? 'done' : k === n - 1 ? 'now' : ''}"></i>`).join('')}</div>`;
  // The right stick has no glyph in assets/img/gamepad: a drawn one.
  const keycap = (k, cls = '') => k === 'rs' ? `<span class="key key-rs ${cls}"><i>R</i></span>` : `<span class="key ${cls}" data-k="${k.toUpperCase()}"><img src="${IMG()}/gamepad/xbox/${k}.svg" alt=""><span class="kt">${k.toUpperCase()}</span></span>`;
  const ribbon = keys => `<div class="ribbon">${keys.map(([k, l]) => `<span class="rk">${keycap(k)}<span class="rl">${l}</span></span>`).join('')}</div>`;
  // LP fill up to `max` (8,000); LP above it (persisting between rounds) is a
  // second bar drawn over the full one.
  const lpbar = (lp, max, cls = '') => {
    const over = Math.max(lp - max, 0);
    return `<div class="lpbar ${cls} ${over ? 'has-over' : ''}"><i style="--pct:${Math.round((Math.min(lp, max) / max) * 100)}%"></i>${over ? `<i class="over" style="--pct:${Math.round((Math.min(over, max) / max) * 100)}%"></i>` : ''}</div>`;
  };
  const LP_MAX = 8000;
  const lpMeter = lp => `
    <div class="sb-lp">${ico('favorite')}
      <div class="sb-lp-main">
        <div class="sb-lp-top"><b>${fmt(lp)}</b><span class="l">LP</span>${lp > LP_MAX ? `<span class="ov">+${fmt(lp - LP_MAX)}</span>` : ''}</div>
        ${lpbar(lp, LP_MAX, 'sb')}
      </div>
    </div>`;
  const stars = n => `<div class="stars">${Array.from({ length: n }, () => ico('star')).join('')}</div>`;
  const bgfx = () => `<div class="bgfx"><i class="l1"></i><i class="l2"></i><i class="l3"></i><i class="l4"></i></div>`;
  const overlay = () => `<div class="overlay"></div>`;
  // SH: rendering a Shadow Duel variant (true), an ordinary one (false) or n/a (null).
  let SH = null;
  const shCls = () => (SH === true ? 'is-shadow' : SH === false ? 'is-normal' : '');
  const scr = (name, inner) => `<div class="scr scr-${name} ${shCls()}">${bgfx()}${inner}${overlay()}</div>`;
  // Render `f` with D.run = run and SH = run.shadow.
  const variant = (run, f) => () => {
    const keep = [D.run, SH];
    D.run = run; SH = run.shadow;
    try { return f(); } finally { [D.run, SH] = keep; }
  };

  // A cursed sigil's row: red, with a skull mark.
  const sigilRow = (s, i, cls = '') => `
    <div class="sigil-row ${s.cursed ? 'cursed' : ''} ${cls} enter" style="--i:${i}">
      <div class="sig-wrap">${sigil(s.icon)}</div>
      <div class="sig-txt"><b>${s.name}</b></div>
      ${s.cursed ? `<span class="cu-mark">${ico('skull')}</span>` : ''}
    </div>`;

  // ---------------------------------------------------------------- screens
  const S = {};

  S.title = () => scr('title', `
    <div class="title-hero">${D.heroCards.map((id, k) => card(id, `hero hero-${k}`, `--k:${k}`)).join('')}</div>
    <header class="logo enter" style="--i:0">
      <span class="logo-a">Duel</span><span class="logo-b">Simulator</span>
      <span class="logo-tag">Card battles · Rogue runs</span>
    </header>
    <nav class="menu title-menu">
      ${btn({ ...D.modes[0], label: D.modes[0].name, cls: 'focus primary', i: 1, key: 'a' })}
      ${btn({ ...D.modes[1], label: D.modes[1].name, i: 2, badge: 'Run in progress', key: null })}
      ${btn({ label: 'Settings', icon: 'settings', cls: 'small', i: 3 })}
      ${btn({ label: 'Quit', icon: 'logout', cls: 'small', i: 4 })}
    </nav>
    <div class="press">Press ${keycap('a')} to start</div>
    <div class="foot">v0.1</div>
    ${ribbon(D.ribbon.title)}`);

  // A save slot: your run's character is its face, then the round, Shadow
  // Duel, coins and sigils. No next duelist (you pick from five at random, so
  // naming one gives it away), no deck size, no win–loss (a live run has only
  // wins).
  const slotRound = s => `<div class="slot-title"><span class="l">Round</span><b>${s.round}</b><span class="of">/${s.rounds}</span></div>`;
  const slotSig = (s, x) => sigil(x, (s.cursed || []).includes(x) ? 'cursed' : '');
  // The sigils as overlapped tokens, like a hand of cards: up to eight,
  // else seven and a +N. Cursed ones lead, so the +N never hides one.
  const SIG_FAN = 8;
  const slotSigils = s => {
    const l = [...s.sigils].sort((a, b) => (s.cursed || []).includes(b) - (s.cursed || []).includes(a));
    const shown = l.length > SIG_FAN ? l.slice(0, SIG_FAN - 1) : l;
    return `<div class="slot-sigils">${shown.map(x => slotSig(s, x)).join('')}${l.length > shown.length ? `<span class="sig-more">+${l.length - shown.length}</span>` : ''}</div>`;
  };
  // Coins keep five digits' room (mono), so the sigils always start at the same place.
  const slotCoins = s => `<div class="chip coins slot-coins">${ico('monetization_on')}<b class="v">${fmt(s.coins)}</b></div>`;
  const slotCard = (s, i, focus) => {
    if (s.kind === 'empty') {
      return `<div class="slot empty enter" style="--i:${i}">
        <div class="slot-n">0${s.n}</div>
        <div class="slot-empty"><i class="slot-plus">+</i><b>New Run</b><span>Empty slot</span></div>
      </div>`;
    }
    return `<div class="slot ${focus ? 'focus' : ''} ${s.shadow ? 'is-shadow' : ''} enter" style="--i:${i}">
      <div class="sv-me">${portrait(s.duelist.portrait, 'sv-me-img')}<span class="sv-me-n">0${s.n}</span><span class="sv-me-name">${s.duelist.name}</span></div>
      <div class="slot-main">
        <div class="slot-top">${slotRound(s)}</div>
        ${pips(s.round, s.rounds)}
        ${s.shadow ? `<div class="sv-tags">${shadowTag()}</div>` : ''}
        <div class="sv-foot">${slotCoins(s)}${slotSigils(s)}</div>
      </div>
      <button class="icon-btn danger">${ico('delete')}</button>
    </div>`;
  };
  const slotsBody = (slots = D.slots) => `
    <header class="pagehead enter" style="--i:0">${ico('casino', 'ph-ico')}<h1>Rogue Mode</h1><span class="kicker">Choose a save</span></header>
    <div class="slots">${slots.map((s, k) => slotCard(s, k + 1, k === 0)).join('')}</div>
    <div class="back-row">${btn({ label: 'Back', icon: 'arrow_back', cls: 'small', i: 6 })}</div>
    ${ribbon(D.ribbon.slots)}`;
  S.slots = () => scr('slots', slotsBody());
  S['slots-delete'] = () => scr('slots', slotsBody().replace('slot focus', 'slot') + `
    <div class="modal-dim"><div class="modal enter" style="--i:0">
      <div class="modal-ico">${ico('delete')}</div>
      <h2>Delete Slot 02?</h2>
      <p>Joey Wheeler · Round 6 · 5 sigils · 1,120 coins. This run is gone for good.</p>
      <div class="modal-btns">${btn({ label: 'Delete', icon: 'delete', cls: 'danger small', i: 1 })}${btn({ label: 'Cancel', icon: 'close', cls: 'small focus', i: 2, key: 'b' })}</div>
    </div></div>`);
  // Many sigils: slot 01 has 7 (one cursed), slot 02 has 14 (+7); the most coins.
  S['slots-many'] = () => scr('slots', slotsBody(D.slotsMany));

  // FUSION TAGS (top right of a sigil's info): one per fusion the sigil is a
  // material of. Each is the fusion's icon, a black silhouette until it has
  // been made once in any run (DATA.fused, the game-wide save), in colour
  // after; and a parallelogram badge, materials owned / needed. `owned`: the
  // run's sigils (this one counts if owned). `buying` (shop, a shop boost):
  // a fusion this one would complete glows lime.
  const fusionsOf = icon => D.fusions.filter(f => f.of.includes(icon));
  const fuseState = (f, owned, buying) => {
    const have = f.of.filter(m => owned.includes(m)).length;
    return { have, need: f.of.length, known: D.fused.includes(f.id), ready: buying && have === f.of.length - 1 };
  };
  const fuseTag = (f, st) => `
    <div class="fuse-tag ${st.known ? 'known' : 'unknown'} ${st.ready ? 'ready' : ''}">
      <span class="ft-sig">${sigil(f.id)}</span><span class="ft-n"><b>${st.have}</b>/${st.need}</span>
    </div>`;
  const fuseTags = (icon, owned = [], buying = false, cls = '') => {
    const l = fusionsOf(icon);
    return l.length ? `<div class="fuse-tags ${cls}">${l.map(f => fuseTag(f, fuseState(f, owned, buying))).join('')}</div>` : '';
  };

  // Rows the sigil column shows before it scrolls.
  const SIGIL_ROWS = 7;
  // SIGIL INFO (Y): the checked sigil's icon, name and what it does. A
  // cursed one: its boon and its curse, each under its header. Nothing
  // checked (g null): the same box as a placeholder, as the game shows it
  // (sigils.rs sigil_info): an empty icon square, a dash, an empty text box.
  // On the hub it is always there, one height for a sigil or a cursed one.
  const sigilInfo = (g, owned = []) => !g ? `
    <div class="sig-info placeholder enter" style="--i:9">
      <h4>Sigil info</h4>
      <div class="si-body">
        <div class="sig-wrap empty"></div>
        <div class="si-txt"><b>\u2014</b><div class="tdi-text"></div></div>
      </div>
    </div>` : `
    <div class="sig-info ${g.cursed ? 'cursed' : ''} enter" style="--i:9">
      <h4>${g.cursed ? `${ico('skull')}Cursed sigil` : 'Sigil info'}${fuseTags(g.icon, owned)}</h4>
      <div class="si-body">
        <div class="sig-wrap">${sigil(g.icon)}</div>
        <div class="si-txt"><b>${g.name}</b>${g.cursed ? `<div class="tdi-text cs-box ${g.long ? 'overflow' : ''}"><div class="cs-scroll">${cursedSplit(g)}</div>${g.long ? '<div class="tx-bar"><i></i></div>' : ''}</div>` : textBox(g.text)}</div>
      </div>
    </div>`;
  // The run's status bar (ready.rs status_bar): round, LP, coins, deck,
  // sigils. Over the round hub and the shop (with_status).
  const statusBar = r => `
    <div class="statusbar enter" style="--i:0">
      <div class="sb-round"><span class="l">Round</span><b>${r.round}</b><span class="of">/${r.rounds}</span>${pips(r.round, r.rounds)}</div>
      ${r.shadow ? shadowTag() : ''}
      <div class="sb-chips">${lpMeter(r.lp)}${coins(r.coins)}${chip({ icon: 'style', value: `${r.deck}/${r.deckMin}`, label: 'Deck' })}${chip({ icon: 'auto_awesome', value: r.sigils.length, label: 'Sigils' })}</div>
    </div>`;
  S.round = () => {
    const r = D.run;
    const checking = r.checking !== undefined;
    const owned = r.sigils.map(id => D.ownedSigils.find(x => x.icon === id));
    return scr('round', `
    ${statusBar(r)}
    <div class="round-body">
      <div class="round-left">
        <div class="opp-card deckcard enter" style="--i:1">
          ${card(r.you.ace, 'dc-ace')}
          <div class="opp-info">
            <h2>Your deck</h2>
            <div class="dc-count"><b>${r.deck}</b><span>cards</span></div>
            <div class="ratio"><i class="m" style="flex:${r.mine.mon}"></i><i class="s" style="flex:${r.mine.spl}"></i><i class="t" style="flex:${r.mine.trp}"></i></div>
            <div class="ratio-l"><span class="m">${r.mine.mon} Monsters</span><span class="s">${r.mine.spl} Spells</span><span class="t">${r.mine.trp} Traps</span></div>
            ${r.shadow ? `<div class="shadow-rule">${ico('skull')}<span>Boss duel · win it and your deck minimum rises to 30</span></div>` : ''}
          </div>
        </div>
        <nav class="menu round-menu">
          ${btn({ label: 'Duel', icon: 'swords', sub: `Opponent · ${fmt(r.opp.lp)} LP`, cls: `primary big ${checking ? '' : 'focus'}`, i: 2, key: 'a' })}
          ${btn({ label: 'Shop', icon: 'shopping_bag', sub: '10 cards · 3 packs · 3 sigils', i: 3 })}
          ${btn({ label: 'Trunk', icon: 'inventory_2', sub: '40 in deck', i: 4 })}
          ${btn({ label: 'Save & Quit', icon: 'logout', cls: 'small', i: 5 })}
        </nav>
      </div>
      <aside class="sigils-col panel ${checking ? 'checking' : ''} enter" style="--i:3">
        <h3>${ico('auto_awesome')} Sigils <span class="count">${r.sigils.length}</span></h3>
        <div class="sl-wrap ${owned.length > SIGIL_ROWS ? 'overflow' : ''}">
          <div class="sigil-list">${owned.map((s, k) => sigilRow(s, k + 4, checking ? (k === r.checking ? 'checked' : 'checkable') : '')).join('')}</div>
          ${owned.length > SIGIL_ROWS ? `<div class="td-bar sl-bar"><span class="tb-up"></span><div class="tb-track"><i style="height:${Math.round((SIGIL_ROWS / owned.length) * 100)}%"></i></div><span class="tb-down"></span></div>` : ''}
        </div>
        ${sigilInfo(checking ? owned[r.checking] : null, r.sigils)}
      </aside>
    </div>
    ${ribbon(checking ? D.ribbon.roundInfo : D.ribbon.round)}`);
  };

  // The game's card-info icons (assets/img/icons/ygo, as card_icons.rs draws them):
  // level stars, [attr] ATTR / [type] Type, [atk] ATK [def] DEF.
  const yg = rel => `<img class="yg" src="${IMG()}/icons/ygo/${rel}" alt="">`;
  const ygMeta = c => `
    <div class="yg-stars">${Array.from({ length: c.level }, () => yg('stats/stat_level.png')).join('')}</div>
    <div class="yg-line"><span class="yg-attr">${yg(`attributes/att_${c.attr.toLowerCase()}.png`)}${c.attr}</span><span class="yg-sep">/</span><span>${yg(`monster_types/type_${c.race.toLowerCase().replace(/[- ]/g, '_')}.png`)}${c.race}</span></div>
    <div class="yg-stats"><span>${yg('stats/stat_atk.png')}<b>${tabNum(c.atk)}</b></span><span>${yg('stats/stat_def.png')}<b>${tabNum(c.def)}</b></span></div>`;
  // A card's text in an inset box that scrolls (a sample scroll bar).
  const textBox = text => `<div class="tdi-text"><p>${text}</p><div class="tx-bar"><i></i></div></div>`;
  // The trunk's card info (name, art beside level/attr/type/ATK/DEF, text
  // box); the battle's detail panel uses it too.
  // With c.raised ({ atk, def }), the figures with sigils, green where raised;
  // c.sigils lists what raises them.
  const tdcFig = (icon, was, now = was) => `<div class="tdc-row tdc-fig ${now > was ? 'up' : ''}">${yg(icon)}<b>${tabNum(now)}</b></div>`;
  const tdcInfo = c => `
        <h2>${c.name}</h2>
        <div class="tdc-top">
          ${card(c.id, 'tdc-img')}
          <div class="tdc-stats">
            <div class="tdc-row"><span class="tdc-lv">${yg('stats/stat_level.png')}<b>${c.level}</b></span><span class="tdc-kind">${yg(`attributes/att_${c.attr.toLowerCase()}.png`)}${yg(`monster_types/type_${c.race.toLowerCase().replace(/[- ]/g, '_')}.png`)}</span></div>
            ${tdcFig('stats/stat_atk.png', c.atk, c.raised?.atk)}
            ${tdcFig('stats/stat_def.png', c.def, c.raised?.def)}
          </div>
        </div>${c.sigils ? `
        <div class="tdc-sigs">${c.sigils.map(g => `<div class="tdc-sig">${sigil(g.icon)}<b>${g.name}</b><span>${g.bonus}</span></div>`).join('')}</div>` : ''}
        <div class="tdc-text"><p>${c.text}</p><div class="tx-bar"><i></i></div></div>`;

  // Rogue shop (ui/src/screens/rogue/shop.rs), under the run's status bar:
  // the guided category's 5 cards, 5 more cards (rows with room for 6), 3
  // packs and 3 sigils (room for 4). `at` is what the highlight is on
  // ('card' | 'pack' | 'sigil'); the info panel at the right describes it.
  const shopScreen = (at, shop) => () => {
    const s = shop || D.shop;
    const ware = row => (c, k) => `<div class="ware ${at === 'card' && row === 'cards' && k === 0 ? 'focus' : ''} ${c.sold ? 'sold' : ''} enter" style="--i:${k + (row === 'cards' ? 3 : 1)}">
        ${card(c.id)}
        <span class="rarity r-${c.rarity.toLowerCase()}">${c.rarity}</span>
        <div class="price">${ico('monetization_on')}${c.price}</div>
        ${c.sold ? '<div class="sold-stamp">Sold</div>' : ''}
      </div>`;
    const pack = (p, k) => `<div class="ware pack ${at === 'pack' && k === s.packFocus.i ? 'focus' : ''} enter" style="--i:${k + 6}"><img class="pack-img" src="${IMG()}/packs/${p.img}" alt=""><div class="price">${ico('monetization_on')}${p.price}</div></div>`;
    // The sigil's plate (icon and name), its price under it like the cards' and packs'.
    const sig = (g, k) => `<div class="ware sigil-item ${at === 'sigil' && k === s.sigilFocus.i ? 'focus' : ''} enter" style="--i:${k + 9}"><div class="sigilware"><div class="sig-wrap">${sigil(g.icon)}</div><b>${g.name}</b></div><div class="price">${ico('monetization_on')}${g.price}</div></div>`;
    const buy = price => btn({ label: 'Buy', icon: 'shopping_bag', cls: 'primary focus buy', price, key: 'a' });
    let panel;
    if (at === 'pack') {
      const p = s.packFocus;
      panel = `
        <div class="ins-hero"><img class="ins-pack" src="${IMG()}/packs/${p.img}" alt=""></div>
        <div class="ins-txt">
          <span class="rarity r-pack">Booster pack</span>
          <h2>${p.name}</h2>
          <div class="ins-sub">${p.code} · ${p.year}</div>
          <div class="ins-facts"><span>${ico('style')}<b>${p.perPack}</b> cards a pack</span><span>${ico('inventory_2')}<b>${p.inSet}</b> in the set</span></div>
          <div class="ins-label">Rare slot</div>
          <div class="odds">${p.odds.map(([r, n]) => `<i class="r-${r.toLowerCase()}" style="flex:${n}"></i>`).join('')}</div>
          <div class="odds-l">${p.odds.map(([r, n]) => `<span class="o-${r.toLowerCase()}">${r} <b>${n}%</b></span>`).join('')}</div>
          <div class="ins-label">Chase cards</div>
          <div class="chase">${p.chase.map(id => card(id, 'chase-card')).join('')}</div>
        </div>
        ${buy(p.price)}`;
    } else if (at === 'sigil') {
      const g = s.sigilFocus;
      // Under the text: each fusion buying it would make (its icon and name
      // only once made before; "???" and a silhouette until then).
      const done = fusionsOf(g.icon).filter(f => fuseState(f, s.owned, true).ready);
      const notes = done.map(f => {
        const known = D.fused.includes(f.id), others = f.of.filter(m => m !== g.icon);
        const name = m => D.sigilNames[m] || m;
        return `
          <div class="fuse-note ${known ? '' : 'unknown'}">
            <div class="fn-icons">${sigil(g.icon)}${others.map(m => `<span class="op">+</span>${sigil(m)}`).join('')}<span class="op">=</span>${sigil(f.id, 'into')}</div>
            <div class="fn-txt"><b>Fuses into ${known ? f.name : '???'}</b><span>You own ${others.map(name).join(', ')} · ${known ? 'made before' : 'a fusion you have never made'}</span></div>
          </div>`;
      }).join('');
      panel = `
        ${fuseTags(g.icon, s.owned, true, 'ft-inspect')}
        <div class="ins-hero"><div class="ins-sigil">${sigil(g.icon)}</div></div>
        <div class="ins-txt">
          <span class="rarity r-sigil">Sigil</span>
          <h2>${g.name}</h2>
          ${textBox(g.text)}
          ${notes}
          <div class="ins-own">You own ${s.owned.length} sigils</div>
        </div>
        ${buy(g.price)}`;
    } else {
      const f = s.focus;
      panel = `
        ${card(f.id, 'inspect-card')}
        <div class="ins-txt">
          <span class="rarity r-ultra">${f.rarity}</span>
          <h2>${f.name}</h2>
          ${ygMeta(f)}
          ${textBox(f.text)}
          <div class="ins-own">You own ×${f.owned}</div>
        </div>
        ${buy(f.price)}`;
    }
    const run = Object.assign({}, D.runNormal, { coins: s.coins, sigils: s.owned });
    return scr('shop', `
    ${statusBar(run)}
    <header class="shophead enter" style="--i:0">
      <h1>${ico('storefront', 'ph-ico')}Shop</h1>
      <span class="kicker">Buy cards, packs and sigils</span>
      <div class="spacer"></div>
      ${btn({ label: 'Reroll', icon: 'refresh', cls: 'small reroll', price: s.reroll, key: 'y' })}
      ${btn({ label: 'Back', icon: 'arrow_back', cls: 'small' })}
    </header>
    <div class="shop-body">
      <div class="shop-main">
        <section class="shelf shelf-theme"><h3>${ico('star')}${s.theme.name}</h3><div class="shelf-row">${s.staples.map(ware('staples')).join('')}</div></section>
        <section class="shelf shelf-cards"><h3>${ico('style')}Cards</h3><div class="shelf-row">${s.cards.map(ware('cards')).join('')}</div></section>
        <div class="shelf-split">
          <section class="shelf shelf-packs"><h3>${ico('inventory_2')}Packs</h3><div class="shelf-row">${s.packs.map(pack).join('')}</div></section>
          <section class="shelf shelf-sigils"><h3>${ico('auto_awesome')}Sigils</h3><div class="shelf-row">${s.sigils.map(sig).join('')}</div></section>
        </div>
      </div>
      <aside class="inspect at-${at} panel enter" style="--i:2">${panel}</aside>
    </div>
    ${ribbon(D.ribbon.shop)}`);
  };
  S.shop = shopScreen('card');
  S['shop-pack'] = shopScreen('pack');
  S['shop-sigil'] = shopScreen('sigil');
  S['shop-sigil-fuse'] = shopScreen('sigil', D.shopFuse);

  // Your side shows the duelist you picked for the run (default), or, with the
  // 'card' option, your ace card's artwork. Under both: one banner across
  // the halves, each a name and LP, the round in a diamond on the seam.
  const npLong = name => (name.length > 14 ? 'np-long' : '');
  // LP: the label beside a monospace number boxed to 5 digits (99,999), the bar under them.
  const nbLp = (lp, max) => `<div class="ns nb-lp"><div class="nb-lprow"><span class="ns-l">LP</span><b class="ns-v">${fmt(lp)}</b></div>${lpbar(lp, max, 'ns-bar')}</div>`;
  const banner = r => {
    const d = r.you.duelist, o = r.opp;
    return `<div class="np-banner">
      <div class="nb-half nb-you ${npLong(d.name)}"><b class="np-name">${d.name}</b><div class="np-stats">${nbLp(r.lp, 8000)}</div></div>
      <div class="nb-mid"><div class="nb-dia"><span>Round</span><b>${r.round}</b><span>of ${r.rounds}</span></div></div>
      <div class="nb-half nb-opp ${npLong(o.name)}"><b class="np-name">${o.name}</b><div class="np-stats">${nbLp(o.lp, o.lp)}</div></div>
    </div>`;
  };
  const vsScreen = show => () => {
    const r = D.run, d = r.you.duelist;
    const you = show === 'card' ? art(r.you.ace, 'vs-art') : portrait(d.portrait, 'vs-portrait vs-me');
    return `<div class="scr scr-vs vs-show-${show} ${shCls()}">${bgfx()}
      <div class="vs-side vs-you"><div class="vs-bg"></div>${you}</div>
      <div class="vs-side vs-opp"><div class="vs-bg"></div>${portrait(r.opp.portrait, 'vs-portrait')}</div>
      <div class="vs-seam"></div>
      <div class="vs-mark"><span>VS</span></div>
      ${banner(r)}
      ${r.shadow ? shadowTag('vs-shadow') : ''}
      <div class="vs-flash"></div>
      ${ribbon(D.ribbon.vs)}${overlay()}</div>`;
  };
  S.vs = vsScreen('duelist');
  S['vs-card'] = vsScreen('card');

  // ---------------------------------------------------------------- battle
  // Every face-up monster's ATK / DEF on a plate the card's width under it:
  // yours with the run's sigils added, green where that changes a figure.
  const statPlate = (id, pos, mine) => {
    const [attr, race, atk, def] = D.fieldStats[id];
    let a = atk, d = def;
    if (mine) for (const s of D.run.sigils) {
      const b = D.sigilBonus[s];
      if (b && (b.races?.includes(race) || b.attrs?.includes(attr))) { a += b.atk; d += b.def; }
    }
    const f = (now, was, k) => `<span class="${now !== was ? 'up' : ''} ${pos === k ? 'cur' : ''}">${now}</span>`;
    return `<div class="stat-plate">${f(a, atk, 'atk')}<i>/</i>${f(d, def, 'def')}</div>`;
  };
  const zone = (z, kind, mine) => {
    if (!z) return `<div class="zone z-${kind}"></div>`;
    // extra: markup laid over the zone (counters.js: counter and timer badges).
    const [id, pos, hl = '', extra = ''] = z;
    const plate = kind === 'mon' && id !== 'back' ? statPlate(id, pos, mine) : '';
    return `<div class="zone z-${kind} filled ${hl}">${card(id, `fc pos-${pos}`)}${plate}${extra}</div>`;
  };
  const side = (cls, content = '') => `<div class="zone z-side ${cls}">${content}</div>`;
  const pile = (n, top) => `<div class="pile">${Array.from({ length: Math.min(n, 4) }, (_, k) => card(top ?? 'back', 'pc', `--d:${k}`)).join('')}</div>`;
  const hudSide = (who, p, avatar) => `
    <div class="hud-side hud-${who} enter" style="--i:${who === 'opp' ? 0 : 1}">
      <div class="avatar">${avatar}</div>
      <div class="lpbox">
        <div class="nm">${p.name}</div>
        ${lpbar(p.lp, p.max)}
        <div class="lp-row"><span class="lp-l">LP</span><b class="lp">${fmt(p.lp)}</b></div>
      </div>
    </div>`;
  const battleBody = () => {
    const b = D.battle;
    const fieldRows = `
      <div class="row r-opp-st">${side('deck', pile(b.opp.deck))}${b.oppST.map(z => zone(z, 'st')).join('')}${side('extra')}</div>
      <div class="row r-opp-mon">${side('gy', pile(b.opp.gy, 38199696))}${b.oppMon.map(z => zone(z, 'mon')).join('')}${side('fz')}</div>
      <div class="row r-you-mon">${side('fz')}${b.youMon.map(z => zone(z, 'mon', true)).join('')}${side('gy', pile(b.you.gy, 46130346))}</div>
      <div class="row r-you-st">${side('extra')}${b.youST.map(z => zone(z, 'st')).join('')}${side('deck', pile(b.you.deck))}</div>`;
    const n = b.hand.length;
    const d = b.detail;
    return `
    <div class="arena-bg"></div>
    <div class="field-wrap"><div class="field"><div class="mat"></div><div class="midline"></div>${fieldRows}</div></div>
    ${hudSide('opp', b.opp, portrait(b.opp.portrait))}
    ${hudSide('you', b.you, b.you.portrait ? portrait(b.you.portrait) : art(D.run.you.ace))}
    <div class="phase-track enter" style="--i:2">
      <span class="turn-no"><em>Turn</em><b>${b.turn}</b></span>
      ${D.phases.map(p => `<span class="ph ${p === b.phase ? 'cur' : ''} ${D.phases.indexOf(p) < D.phases.indexOf(b.phase) ? 'past' : ''}">${p}</span>`).join('')}
      ${btn({ label: 'End Turn', icon: 'hourglass_top', cls: 'small endturn' })}
    </div>
    ${b.damage ? `<div class="dmg">${fmt(b.damage)}</div>` : ''}
    <aside class="detail td-card panel enter" style="--i:3">${tdcInfo(d)}
    </aside>
    <div class="opp-hand">${Array.from({ length: b.opp.hand }, (_, k) => card('back', 'oh', `--k:${k};--n:${b.opp.hand}`)).join('')}</div>
    <div class="hand">${b.hand.map((id, k) => card(id, `h ${k === b.handFocus ? 'focus' : ''}`, `--k:${k};--n:${n}`)).join('')}${b.handRaise ? `
      <div class="hand-raise" style="--k:${b.handFocus};--n:${n}">${yg('stats/stat_atk.png')}<b>${b.handRaise.atk}</b>${yg('stats/stat_def.png')}<b>${b.handRaise.def}</b></div>` : ''}</div>
    ${b.actions.length ? `<div class="actions">${b.actions.map((a, k) => btn({ label: a.label, icon: a.icon, cls: `small act ${a.cls || ''} ${k === 0 ? 'focus' : ''}`, i: k, key: a.key })).join('')}</div>` : ''}
    ${ribbon(b.ribbon || D.ribbon.battle)}`;
  };
  S.battle = () => scr('battle', battleBody());
  // A response window, as the game asks it (battle_view.rs window_prompt):
  // what just happened + "Activate the effect of a card?", Yes / No one
  // above the other, No (the default) highlighted.
  S['battle-prompt'] = () => {
    const keep = D.battle, p = D.battlePrompt;
    D.battle = { ...keep, ...p.battle };
    try {
      return scr('battle', battleBody() + `
    <div class="wprompt-layer"><div class="wprompt panel enter" style="--i:4">
      <div class="wp-event">${p.event}</div>
      <div class="wp-title">${p.title}</div>
      ${p.chain.length ? `<div class="wp-chain">Chain: ${p.chain.join('&nbsp;&nbsp;&nbsp;')}</div>` : ''}
      <div class="wp-opts">${p.options.map((o, k) => btn({ label: o, cls: `small wp-btn ${k === p.focus ? 'focus primary' : ''}`, i: 5 + k })).join('')}</div>
    </div></div>`);
    } finally { D.battle = keep; }
  };
  // A sigil's optional effect (D.sigilAct). The prompt says which sigil it
  // is and asks what the effect does ("Special Summon a "Dark Magician"
  // monster?"), Yes / No side by side at its foot, No (the default) lit.
  const sigilActBattle = (extra, f) => variant(D.sigilAct.run, () => {
    const keep = D.battle;
    D.battle = { ...keep, ...D.sigilAct.battle, ...extra };
    try { return f(); } finally { D.battle = keep; }
  });
  const sigilSrc = (g, i) => `<div class="sa-src enter" style="--i:${i}"><div class="sig-wrap">${sigil(g.icon)}</div><span><em>Sigil</em><b>${g.name}</b></span></div>`;
  S['battle-sigil-ask'] = sigilActBattle({}, () => {
    const a = D.sigilAct.ask;
    return scr('battle', battleBody() + `
    <div class="wprompt-layer"><div class="wprompt sa-prompt panel enter" style="--i:4">
      ${sigilSrc(D.sigilAct.sigil, 5)}
      <div class="wp-event">${a.event}</div>
      <div class="wp-title">${a.title}</div>
      ${a.more ? `<div class="sa-more">${a.more}</div>` : ''}
      <div class="wp-opts sa-opts">${['Yes', 'No'].map((o, k) => btn({ label: o, cls: `small wp-btn ${k === a.focus ? 'focus primary' : ''}`, i: 6 + k, key: k ? 'b' : 'a' })).join('')}</div>
    </div></div>`);
  });
  // Yes: the cards the effect can take, in a grid over the dimmed field; the
  // card info at the left follows the highlighted one. A pick from more than
  // one place tags each card with where it is, at its bottom right.
  const LOC = { all: 'All', deck: 'Deck', hand: 'Hand', gy: 'GY', extra: 'Extra', banished: 'Banished' };
  // Overflow: copies in one place share a cell (xN); 2 rows of 6 show, the
  // 3rd peeks in faded, and the grid scrolls a row at a time (p.scroll rows
  // down, a scroll bar at its right, "focus / total" in the head). Cards from
  // more than one place get tabs (All, then each place; LB / RB) when they
  // overflow; All tags each card, a one-place tab doesn't.
  const SP_ROWS = 2;
  const FROM = { deck: 'From your Deck', hand: 'From your hand', gy: 'From your GY', extra: 'From your Extra Deck', banished: 'From your banished cards' };
  const sigilPick = p => () => {
    const places = ['hand', 'deck', 'extra', 'gy', 'banished'].filter(l => p.cards.some(c => c.loc === l));
    const tab = p.tab || 'all';
    const cards = tab === 'all' ? p.cards : p.cards.filter(c => c.loc === tab);
    const cols = Math.min(cards.length, 6), rows = Math.ceil(cards.length / 6);
    const over = rows > SP_ROWS;
    const tabs = places.length > 1 && p.cards.length > SP_ROWS * 6;
    const tagged = places.length > 1 && tab === 'all';
    const scroll = p.scroll || 0;
    const cell = (c, k) => `
      <div class="sp-cell ${k === p.focus ? 'focus' : ''} enter" style="--i:${Math.min(6 + k, 20)}">
        <div class="sp-card">${card(c.id)}${c.n > 1 ? `<span class="sp-n">×${c.n}</span>` : ''}${tagged ? `<span class="sp-loc loc-${c.loc}">${LOC[c.loc]}</span>` : ''}</div>
      </div>`;
    const tabRow = tabs ? `<div class="sp-tabs enter" style="--i:5">${keycap('lb')}${['all', ...places].map(t => {
      const n = t === 'all' ? p.cards.length : p.cards.filter(c => c.loc === t).length;
      return `<span class="sp-tab ${t === tab ? 'on' : ''} loc-${t}">${LOC[t]}<b>${n}</b></span>`;
    }).join('')}${keycap('rb')}</div>` : '';
    // The thumb: the rows showing over all of them, moved down by the scroll.
    const bar = over ? `<div class="td-bar sp-bar"><span class="tb-up"></span><div class="tb-track"><i style="height:${(SP_ROWS / rows) * 100}%;top:${(scroll / rows) * 100}%"></i></div><span class="tb-down"></span></div>` : '';
    const count = over || tabs ? `<div class="sp-count enter" style="--i:5"><b>${p.focus + 1}</b><i>/</i>${cards.length}</div>` : '';
    const focused = cards[p.focus];
    if (p.info && focused) D.battle = { ...D.battle, detail: p.info[focused.id] };
    D.battle = { ...D.battle, ribbon: p.ribbon };
    return scr('battle', battleBody() + `
    <div class="sp-layer"><div class="sp panel enter" style="--i:3">
      <div class="sp-head">
        ${sigilSrc(p.sigil || D.sigilAct.sigil, 4)}
        <div class="sp-q enter" style="--i:5"><div class="wp-title">${p.title}</div><div class="sp-from">${tab === 'all' ? p.from : FROM[tab]}</div></div>
        ${count}
        ${p.step ? `<div class="sp-step enter" style="--i:5"><b>${p.step[0]}</b><i>/</i>${p.step[1]}</div>` : ''}
      </div>
      ${tabRow}
      <div class="sp-win ${over ? 'over' : ''} ${scroll ? 'scrolled' : ''} ${scroll + SP_ROWS >= rows ? 'at-end' : ''}">
        <div class="sp-grid" style="--cols:${cols};--scroll:${scroll}">${cards.map(cell).join('')}</div>${bar}
      </div>
    </div></div>`).replace('scr-battle', 'scr-battle scr-spick');
  };
  S['battle-sigil-pick'] = sigilActBattle({ detail: { id: 46986414, name: 'Dark Magician', attr: 'DARK', race: 'Spellcaster', level: 7, atk: 2500, def: 2100, text: 'The ultimate wizard in terms of attack and defense.' } }, sigilPick(D.sigilAct.pick));
  S['battle-sigil-pick-multi'] = sigilActBattle(D.sigilAct.pickMulti.battle, sigilPick(D.sigilAct.pickMulti));
  // Overflow (Dark Lotus): the top of All; scrolled two rows down; the
  // Extra tab (RB), one place, so no tags and no scroll.
  const lotus = extra => sigilPick({ ...D.sigilAct.pickMany, cards: D.sigilAct.lotusCards, info: D.sigilAct.lotusInfo, ...extra });
  const standby = { phase: 'SP', turn: 2, youMon: [null, null, null, null, null], youST: [null, ['back', 'set'], null, null, null], oppMon: [null, [89631139, 'atk'], null, null, null], hand: [63391643, 99789342, 2314238, 13604200, 46986414, 38033121] };
  S['battle-sigil-pick-many'] = sigilActBattle(standby, lotus({ focus: 0 }));
  S['battle-sigil-pick-many-scrolled'] = sigilActBattle(standby, lotus({ focus: 15, scroll: 2 }));
  S['battle-sigil-pick-many-tab'] = sigilActBattle(standby, lotus({ focus: 1, tab: 'extra' }));
  S['battle-sigil-pick-hand'] = sigilActBattle(D.sigilAct.pickHand.battle, sigilPick(D.sigilAct.pickHand));

  // The phase overlay (X or a right click on the field): the phase track's
  // chips in a modal (past ones and the current dim, the ones you can go to
  // lit, the next one highlighted), End Turn after them, and Close under all
  // of them, the full width.
  S['battle-phases'] = () => {
    const keep = D.battle, m = D.phaseModal, at = D.phases.indexOf(keep.phase);
    const chip = (p, k) => {
      const state = p === keep.phase ? 'cur' : m.can.includes(p) ? 'go' : D.phases.indexOf(p) < at ? 'past' : 'off';
      return `<span class="ph phm-chip ${state} ${p === m.focus ? 'focus' : ''} enter" style="--i:${3 + k}">${p}</span>`;
    };
    D.battle = { ...keep, actions: [], ribbon: D.ribbon.phases };
    try {
      return scr('battle', battleBody() + `
    <div class="phm-layer"><div class="phm panel enter" style="--i:2">
      <div class="phm-row">${D.phases.map(chip).join('')}<span class="ph phm-chip phm-end off enter" style="--i:9">${ico('hourglass_top')}</span></div>
      ${btn({ label: 'Close', icon: 'close', cls: 'small phm-close', i: 10, key: 'b' })}
    </div></div>`);
    } finally { D.battle = keep; }
  };
  // Sigils on the field: your monsters' ATK/DEF with the run's sigils, raised
  // figures green; the focused hand card previews its raised figures.
  S['battle-sigils'] = variant(D.runNormal, () => {
    const keep = D.battle;
    D.battle = { ...keep, ...D.battleSigils.battle };
    try { return scr('battle', battleBody()); } finally { D.battle = keep; }
  });
  S.turn = () => scr('battle', battleBody() + `
    <div class="splash">
      <div class="splash-band"></div><div class="splash-band b2"></div>
      <div class="splash-text"><span class="splash-k">Turn ${D.battle.turn} · Draw Phase</span><b>Your Turn</b></div>
    </div>`).replace('scr-battle', 'scr-battle scr-turn');

  S.victory = () => {
    const v = D.score;
    const tiers = (n, of) => (of ? `<span class="tiers">${Array.from({ length: of }, (_, k) => `<i class="${k < n ? 'on' : ''}"></i>`).join('')}</span>` : `<span class="tiers feat">${ico('star')}</span>`);
    let row = 0;
    const groups = v.sections.map(([sec, lines]) => `
      <div class="t-group"><div class="t-sec">${sec}</div>${lines.map(([label, detail, n, of, coins]) => `
        <div class="t-row enter" style="--i:${3 + row++}"><span class="t-label">${label}</span><span class="t-detail">${detail}</span>${tiers(n, of)}<b class="t-coins">+${coins}</b></div>`).join('')}
      </div>`).join('');
    return scr('victory', `
    <div class="vic-rays"></div>
    <div class="vic-banner enter" style="--i:0">
      <span class="vic-k">Round ${v.round} · Shadow Duel</span>
      <h1>Victory</h1>
      <span class="vic-sub">${v.opp} defeated on turn ${v.turn}</span>
    </div>
    <div class="tally panel enter" style="--i:1">
      <div class="tally-head"><span class="l">Coins earned</span><b class="tally-total">${ico('monetization_on')}+${v.total}</b><span class="ms">${v.milestones} milestones reached</span></div>
      <div class="tally-rows">${groups}</div>
    </div>
    <div class="vic-foot enter" style="--i:18">
      <div class="vic-notice">${ico('skull')}<span>${v.notice}</span></div>
      ${btn({ label: 'Continue', icon: 'arrow_forward', cls: 'primary focus small', key: 'a' })}
    </div>
    ${ribbon(D.ribbon.score)}`);
  };

  // A new run: pick 1 of 3 starting sigils (rogue_view.rs choose_sigil_screen).
  S.sigil = () => scr('sigil', `
    <div class="vic-rays"></div>
    <header class="sigil-head enter" style="--i:0"><span class="kicker">New run · it lasts the whole run</span><h1>Choose a sigil</h1><span class="vic-sub">It powers up matching monsters for the rest of the run</span></header>
    <div class="offers">${D.startSigils.map((o, k) => `
      <div class="offer-col enter" style="--i:${k + 2}">
        <div class="offer ${k === 1 ? 'focus' : ''}">
          <div class="sig-wrap">${sigil(o.icon)}</div>
          <b>${o.name}</b>
        </div>
      </div>`).join('')}</div>
    <!-- One box under all three: the highlighted sigil's effect (CSS :has picks it). -->
    <div class="sig-say enter" style="--i:5"><div class="tdi-text"><div class="ss-pages">${D.startSigils.map(o => `
      <div class="ss-page">${fuseTags(o.icon)}<b>${o.name}</b><p>${o.text}</p></div>`).join('')}</div><div class="tx-bar"><i></i></div></div></div>
    ${ribbon(D.ribbon.sigil)}`);

  // After a Shadow Duel win: pick 1 of 3 cursed sigils, each with a boon and
  // a curse. No skip. Built on the starting-sigil screen (scr-sigil keeps its
  // layout); the box under the cards splits the boon (lime) from the curse
  // (red), each under its own header.
  const cursedSplit = o => `
    <div class="cs-row boon"><span class="cs-tag">${ico('auto_awesome')}Boon</span><p>${o.boon}</p></div>
    <div class="cs-row bane"><span class="cs-tag">${ico('skull')}Curse</span><p>${o.curse}</p></div>`;
  const cursedScreen = c => () => {
    return scr('sigil scr-sigil-cursed', `
    <div class="vic-rays"></div>
    <header class="sigil-head enter" style="--i:0"><span class="kicker">Shadow Duel won · it lasts the whole run</span><h1>Choose a cursed sigil</h1><span class="vic-sub">Power at a price. You must take one.</span></header>
    <div class="offers">${c.offers.map((o, k) => `
      <div class="offer-col enter" style="--i:${k + 2}">
        <div class="offer cursed ${k === c.focus ? 'focus' : ''}">
          <span class="cu-mark">${ico('skull')}</span>
          <div class="sig-wrap">${sigil(o.icon)}</div>
          <b>${o.name}</b>
          <em>Cursed</em>
        </div>
      </div>`).join('')}</div>
    <div class="sig-say cs-say enter" style="--i:5"><div class="tdi-text"><div class="ss-pages">${c.offers.map(o => `
      <div class="ss-page"><b>${o.name}</b>${cursedSplit(o)}</div>`).join('')}</div><div class="tx-bar"><i></i></div></div></div>
    ${ribbon(D.ribbon.cursedSigil)}`);
  };
  S['sigil-cursed'] = () => cursedScreen(D.cursedSigils)();
  S['sigil-cursed-long'] = () => cursedScreen(D.cursedSigilsLong)();

  // A trunk tile (trunk_view.rs): ×N copies left in the trunk at its corner,
  // the copies in the deck on a lime badge under it. A ghost (every copy in
  // the deck) keeps its place, faded, and still shows its lime badge.
  const miniCard = (id, owned, inDeck, focus = false) => {
    const left = owned - inDeck;
    return `<div class="mini ${focus ? 'focus' : ''} ${left === 0 ? 'ghost' : ''}">${card(id)}${left ? `<span class="own">×${left}</span>` : ''}${inDeck ? `<span class="indeck">${inDeck}</span>` : ''}</div>`;
  };

  // ---------------------------------------------------------------- component library
  // Shared pieces, on three sheets. Each cell is the real markup the screens use.
  const sheet = (n, title, rows) => scr('components', `
    <h1 class="sheet-h">Components (${n})<span class="kicker">${title}</span></h1>
    <div class="sheet lib">${rows.map(([label, cells]) => `<div class="srow"><label>${label}</label>${cells.join('')}</div>`).join('')}</div>
    ${ribbon([['lb', 'Prev'], ['rb', 'Next'], ['b', 'Back']])}`);
  const cell = (html, note = '', cls = '') => `<div class="cell ${cls}">${html}${note ? `<span>${note}</span>` : ''}</div>`;
  const KEYS = ['a', 'b', 'x', 'y', 'lb', 'rb', 'dpad', 'start', 'select'];

  // (1) Buttons & controls
  S.components = () => sheet(1, 'Buttons & controls', [
    ['Menu button', [
      cell(btn({ label: 'Idle', icon: 'swords' }), 'idle'),
      cell(btn({ label: 'Hover', icon: 'swords', cls: 'hover' }), 'hover'),
      cell(btn({ label: 'Pressed', icon: 'swords', cls: 'pressed' }), 'pressed'),
      cell(btn({ label: 'Focus', icon: 'swords', cls: 'focus' }), 'gamepad focus'),
      cell(btn({ label: 'Disabled', icon: 'lock', cls: 'disabled' }), 'disabled'),
    ]],
    ['Variants', [
      cell(btn({ label: 'Duel', icon: 'swords', sub: 'Subtitle', cls: 'primary' }), 'primary'),
      cell(btn({ label: 'Delete', icon: 'delete', cls: 'danger' }), 'danger'),
      cell(btn({ label: 'Buy', icon: 'shopping_bag', cls: 'primary buy', price: 180, key: 'a' }), 'buy · price · key'),
      cell(`<button class="icon-btn">${ico('settings')}</button><button class="icon-btn danger">${ico('delete')}</button>`, 'icon'),
    ]],
    ['Small', [
      cell(btn({ label: 'Back', icon: 'arrow_back', cls: 'small' }), 'back (top right, mouse)'),
      cell(btn({ label: 'Reroll', icon: 'refresh', cls: 'small reroll', price: 40, key: 'y' }), 'reroll · price · key'),
      cell(`<div class="wp-opts">${btn({ label: 'Yes', cls: 'small wp-btn' })}${btn({ label: 'No', cls: 'small wp-btn focus primary' })}</div>`, 'prompt choices', 'in-prompt'),
    ]],
    ['Menus & filters', [
      cell(`<div class="act-stack">${[['Tribute Summon', 'north_east', 'a'], ['Set', 'layers', 'x'], ['Cancel', 'close', 'b']].map(([l, i, k], n) => btn({ label: l, icon: i, key: k, cls: `small act ${n === 0 ? 'focus' : ''}` })).join('')}</div>`, 'action menu (Cancel last)'),
      cell(`<div class="td-filters">${D.trunk.filters.map(f => `<button class="tf ${f.on ? 'on' : ''}"><img src="${IMG()}/icons/ygo/${f.icon}" alt=""></button>`).join('')}${keycap('x', 'tf-key')}</div>`, 'filters (icons only)', 'filters'),
      cell(`<div class="sortbox">${ico('swap_vert')}<span class="l">Sort</span><b>Card type</b>${keycap('y')}</div>`, 'sort'),
    ]],
    ['Controller', [
      cell(`<div class="keyrow">${KEYS.map(k => keycap(k)).join('')}</div>`, 'keycaps'),
      cell(ribbon([['a', 'Select'], ['y', 'Sigil info'], ['b', 'Back']]), 'button hints (bottom bar)', 'hints'),
    ]],
  ]);

  // (2) Stats & info
  S['components-2'] = () => sheet(2, 'Stats & info', [
    ['Chips & tags', [
      cell(coins(1120), 'coins'),
      cell(chip({ icon: 'style', value: '40/20', label: 'Deck' }), 'deck / min'),
      cell(chip({ icon: 'auto_awesome', value: 3, label: 'Sigils' }), 'sigils'),
      cell(chip({ icon: 'favorite', value: '4,500', label: 'LP', cls: 'lp' }), 'LP'),
      cell(shadowTag(), 'shadow'),
      cell(tag('New!', 'new', 'star'), 'new'),
    ]],
    ['Shop labels', [
      ...['Ultra', 'Super', 'Rare', 'Common'].map(r => cell(`<span class="rarity r-${r.toLowerCase()}">${r}</span>`, r === 'Ultra' ? 'rarity' : '')),
      cell(`<div class="price">${ico('monetization_on')}180</div>`, 'price', 'ware'),
    ]],
    ['Life points', [
      cell(`<div class="lp-demo"><b class="lp">8,000</b>${lpbar(8000, 8000)}</div>`, 'full', 'wide'),
      cell(`<div class="lp-demo"><b class="lp">3,300</b>${lpbar(3300, 8000)}</div>`, 'hurt', 'wide'),
      cell(`<div class="lp-demo low"><b class="lp">600</b>${lpbar(600, 8000, 'low')}</div>`, 'critical', 'wide'),
      cell(lpMeter(6150), 'run LP', 'meter'),
      cell(lpMeter(9350), 'over 8,000: second bar', 'meter'),
    ]],
    ['Progress', [
      cell(pips(3, 9), 'round pips'),
      cell(`<div class="runmap">${runMap({ round: 4, rounds: 9, shadowRounds: [3, 5, 9], boss: 9 })}</div>`, 'run map', 'map'),
      cell(danger(1), 'danger'),
      cell(danger(3), ''),
    ]],
    ['Card info', [
      cell(`<div class="info-demo">${ygMeta(D.trunk.card)}${textBox(D.trunk.card.text)}</div>`, 'stats + text box (scrolls)', 'info'),
      cell(`<div class="deck-demo"><div class="ratio"><i class="m" style="flex:22"></i><i class="s" style="flex:12"></i><i class="t" style="flex:6"></i></div><div class="ratio-l"><span class="m">22 Monsters</span><span class="s">12 Spells</span><span class="t">6 Traps</span></div></div>`, 'deck ratio', 'deckr'),
      cell(`<div class="curve">${D.trunk.deck.curve.map((v, k) => `<div class="bar"><i style="--h:${Math.round((v / Math.max(...D.trunk.deck.curve)) * 100)}%"></i><b>${v || ''}</b><span>${['1', '2', '3', '4', '5', '6', '7+'][k]}</span></div>`).join('')}</div>`, 'level curve', 'curvec'),
      cell(`<div class="td-bar"><span class="tb-up"></span><div class="tb-track"><i></i></div><span class="tb-down"></span></div>`, 'scroll bar', 'sbar'),
    ]],
  ]);

  // (3) Panels, rows & cards
  S['components-3'] = () => {
    const sh = D.shop;
    const ware = c => `<div class="ware ${c.sold ? 'sold' : ''}">${card(c.id)}<span class="rarity r-${c.rarity.toLowerCase()}">${c.rarity}</span><div class="price">${ico('monetization_on')}${c.price}</div>${c.sold ? '<div class="sold-stamp">Sold</div>' : ''}</div>`;
    const sold = sh.staples.find(c => c.sold) || Object.assign({}, sh.cards[0], { sold: true });
    const g = D.ownedSigils;
    return sheet(3, 'Panels, rows & cards', [
      ['Panels', [
        cell(`<div class="panel demo-panel"><h3>${ico('auto_awesome')} Panel title</h3><p>Body text sits on panels like this one. Numbers like <b>2,500 ATK</b> pop.</p></div>`, 'panel', 'wide2'),
        cell(`<div class="toast">${ico('monetization_on')}<b>+180</b><span>coins</span></div>`, 'toast'),
        cell(sigilInfo(g[2]), 'sigil info', 'siginfo'),
        cell(sigilInfo(g.find(x => x.icon === 'emberorb'), ['emberorb', 'galeorb']), 'sigil info · 3 fusions', 'siginfo'),
      ]],
      ['Sigil rows', [
        cell(sigilRow(g[0], 0), 'idle', 'srowc'),
        cell(`<div class="sigils-col checking lib-plain">${sigilRow(g[1], 0, 'checkable')}</div>`, 'Sigil info on', 'srowc'),
        cell(`<div class="sigils-col checking lib-plain">${sigilRow(g[2], 0, 'checked')}</div>`, 'checked', 'srowc'),
      ]],
      ['Fusion tags', [
        cell(fuseTag(D.fusions[2], { have: 1, need: 4, known: false }), 'never made'),
        cell(fuseTag(D.fusions[3], { have: 1, need: 2, known: true }), 'made before'),
        cell(fuseTag(D.fusions[7], { have: 1, need: 2, known: false, ready: true }), 'buying it fuses'),
        cell(fuseTags('emberorb', ['emberorb', 'galeorb']).replace('fuse-tags', 'fuse-tags lib-static'), 'a sigil in 3 fusions'),
      ]],
      ['Lists', [
        cell(shopBoost(D.path.choices[0].boost), 'shop boost', 'boostc'),
        cell(`<div class="curse"><div class="cu-badge">${ico('skull')}</div><div class="cu-txt"><b>${D.shadowDuelist.curses[0].name}</b><span>${D.shadowDuelist.curses[0].text}</span></div></div>`, 'curse', 'cursec'),
      ]],
      ['Cards & items', [
        cell(ware(sh.cards[0]), 'card'),
        cell(ware(sold), 'sold'),
        cell(`<div class="ware pack"><img class="pack-img" src="${IMG()}/packs/${sh.packs[2].img}" alt=""><div class="price">${ico('monetization_on')}${sh.packs[2].price}</div></div>`, 'pack'),
        cell(`<div class="ware sigil-item"><div class="sigilware"><div class="sig-wrap">${sigil(sh.sigils[0].icon)}</div><b>${sh.sigils[0].name}</b></div><div class="price">${ico('monetization_on')}${sh.sigils[0].price}</div></div>`, 'sigil'),
        cell(miniCard(6368038, 3, 1), 'trunk · in deck'),
        cell(miniCard(70781052, 2, 0), 'none in deck'),
        cell(miniCard(46986414, 1, 1), 'ghost: all in deck'),
        cell(`<div class="dcard k-m">${card(6368038)}</div>`, 'deck'),
        cell(`<div class="d-slot"></div>`, 'empty', 'slotc'),
        cell(`<div class="ex-slot"></div>`, 'extra', 'slotc'),
      ]],
    ]);
  };

  // ---------------------------------------------------------------- trunk (deck builder)
  // Trunk on the left, the focused card beside it, the deck (a grid of every
  // copy) filling the rest. The card stays next to the trunk, so reading it
  // doesn't mean looking across the deck.
  // The trunk's popups (trunk_view.rs): a filter's options under its button
  // (an icon grid, 4 to a row; Level is a word list), "None" to clear it;
  // and the sort list under the sort box. Picked options have a gold edge.
  const ATTRS = ['DARK', 'EARTH', 'FIRE', 'LIGHT', 'WATER', 'WIND'];
  const TYPES = ['aqua', 'beast', 'beast-warrior', 'dinosaur', 'dragon', 'fairy', 'fiend', 'fish', 'insect', 'machine', 'plant', 'pyro', 'reptile', 'rock', 'sea serpent', 'spellcaster', 'thunder', 'warrior', 'winged beast', 'zombie'];
  const typeIcon = k => `monster_types/type_${k.replace(/[- ]/g, '_')}.png`;
  const POPS = {
    attr: { at: 1, title: 'Attribute', opts: ATTRS.map(k => [k, `attributes/att_${k.toLowerCase()}.png`]), picked: ['DARK', 'LIGHT'], focus: 'LIGHT' },
    type: { at: 2, title: 'Monster Type', opts: TYPES.map(k => [k, typeIcon(k)]), picked: ['warrior', 'dragon'], focus: 'dragon' },
    level: { at: 3, title: 'Level', words: ['1-4', '5-6', '7+'], picked: ['7+'], focus: '5-6' },
  };
  const SORTS = ['Card Type', 'Newest', 'Attribute', 'Monster Type', 'Attack', 'Defense', 'Name'];
  // Stay inside the trunk column. The type grid is the wide one, and the card
  // panel now sits in the gap it used to spill into.
  const filterPop = p => `
    <div class="popover pop-filter enter" style="--i:2; left:${Math.min(12 + p.at * 44, p.words ? 168 : 58)}px">
      <h4>${p.title}</h4>
      ${p.words
        ? `<div class="pop-words">${p.words.map(w => `<button class="popt word ${p.picked.includes(w) ? 'picked' : ''} ${w === p.focus ? 'focus' : ''}">Level ${w}</button>`).join('')}</div>`
        : `<div class="pop-grid">${p.opts.map(([k, icon]) => `<button class="popt ${p.picked.includes(k) ? 'picked' : ''} ${k === p.focus ? 'focus' : ''}" title="${k}"><img src="${IMG()}/icons/ygo/${icon}" alt=""></button>`).join('')}</div>`}
      <button class="popt none">None</button>
    </div>`;
  const sortPop = cur => `
    <div class="popover pop-sort enter" style="--i:2">
      <div class="ps-list">${SORTS.map(n => `<button class="popt sort ${n === cur ? 'current' : ''} ${n === 'Newest' ? 'focus' : ''}">${n === cur ? ico('check') : ''}<span>${n}</span></button>`).join('')}</div>
      <div class="ps-bar"><i></i></div>
    </div>`;

  // SELECT on the trunk: the highlighted card's details over the trunk, big
  // enough to read. The card at full size; its name, stats (raised by
  // sigils in lime, the printed value struck under it), the sigils raising
  // it, its whole text in a large box that scrolls, and the copies owned.
  // D-pad left/right steps to the trunk's previous / next card in place.
  // Up to 2 sigils: a full row each. More: a total line, then the sigils as
  // compact chips 2 to a row, scrolling past 3 rows, so the text keeps room.
  const SIG_ROWS = 3;
  const czSigils = z => {
    if (z.sigils.length <= 2) return `<div class="cz-sigils">${z.sigils.map(g => `<div class="cz-sig">${sigil(g.icon)}<b>${g.name}</b><span>${g.bonus}</span></div>`).join('')}</div>`;
    const over = Math.ceil(z.sigils.length / 2) > SIG_ROWS;
    return `<div class="cz-sigils many">
      <div class="cz-sum"><span class="n">${ico('auto_awesome')}${z.sigils.length} sigils</span><span class="t">${z.total}</span></div>
      <div class="cz-sgrid-wrap ${over ? 'overflow' : ''}">
        <div class="cz-sgrid">${z.sigils.map(g => `<div class="cz-chip">${sigil(g.icon)}<b>${g.name}</b><span>${g.bonus}</span></div>`).join('')}</div>
        ${over ? `<div class="td-bar"><span class="tb-up"></span><div class="tb-track"><i style="height:${Math.round((SIG_ROWS * 2 / z.sigils.length) * 100)}%"></i></div><span class="tb-down"></span></div>` : ''}
      </div>
    </div>`;
  };
  const cardDetail = (z = D.trunkDetail) => {
    const c = D.trunk.card;
    const stat = (icon, now, was) => `<span class="${now > was ? 'up' : ''}">${yg(icon)}<b>${fmt(now)}</b>${now > was ? `<s>${fmt(was)}</s>` : ''}</span>`;
    return `
    <div class="modal-dim cz-dim"><div class="cardzoom panel enter" style="--i:0">
      <div class="cz-art">
        ${card(c.id, 'cz-card')}
        <div class="cz-step">${keycap('dpad')}<span><b>${z.at}</b> / ${z.of}</span></div>
      </div>
      <div class="cz-body">
        <div class="cz-top"><span class="rarity r-${z.rarity.toLowerCase()}">${z.rarity}</span><span class="cz-set">${z.set}</span>${keycap('select', 'cz-close')}</div>
        <h2>${c.name}</h2>
        <div class="yg-stars">${Array.from({ length: c.level }, () => yg('stats/stat_level.png')).join('')}</div>
        <div class="yg-line"><span>${yg(`attributes/att_${c.attr.toLowerCase()}.png`)}${c.attr}</span><span class="yg-sep">/</span><span>${yg(`monster_types/type_${c.race.toLowerCase().replace(/[- ]/g, '_')}.png`)}${c.race}</span><span class="yg-sep">/</span><span>${z.kind}</span></div>
        <div class="yg-stats cz-stats">${stat('stats/stat_atk.png', z.atk, c.atk)}${stat('stats/stat_def.png', z.def, c.def)}</div>
        ${czSigils(z)}
        <div class="cz-text"><p>${z.text}</p><div class="tx-bar"><i></i></div></div>
        <div class="cz-own">
          <div class="cz-n"><span class="l">In deck</span><b class="lime">${c.inDeck}</b></div>
          <div class="cz-n"><span class="l">In trunk</span><b>${c.owned - c.inDeck}</b></div>
          <div class="cz-n"><span class="l">Owned</span><b>${c.owned}</b></div>
          <div class="spacer"></div>
          ${btn({ label: 'Back', icon: 'arrow_back', cls: 'small focus', key: 'b' })}
        </div>
      </div>
    </div></div>`;
  };

  // Figures in fixed-width cells, one per digit: Orbitron has no tabular
  // figures (its 1 is half a 0's width), so stacked numbers line up.
  const tabNum = n => String(n).split('').map(d => `<i class="tn">${d}</i>`).join('');
  const trunkScreen = (pop, detail = null) => () => {
    const t = D.trunk, c = t.card, d = t.deck;
    const fp = POPS[pop];
    const LV = ['1', '2', '3', '4', '5', '6', '7+'];
    const peak = Math.max(...d.curve);
    const copies = D.deckGrid.flatMap(([id, n, k]) => Array.from({ length: n }, () => [id, k]));
    return scr('trunkdeck', `
    <header class="trunkhead enter" style="--i:0">
      <h1>${ico('inventory_2', 'ph-ico')}Trunk</h1><span class="kicker">${t.shown} cards</span>
      <div class="spacer"></div>
      <div class="sort-wrap"><div class="sortbox ${pop === 'sort' ? 'open' : ''}">${ico('swap_vert')}<span class="l">Sort</span><b>${t.sort}</b>${keycap('y')}</div>${pop === 'sort' ? sortPop('Card Type') : ''}</div>
      ${btn({ label: 'Back', icon: 'arrow_back', cls: 'small' })}
    </header>
    <div class="td-body">
      <div class="td-side">
        <section class="td-trunk panel enter" style="--i:1">
          <div class="td-filters">${t.filters.map((f, k) => `<button class="tf ${f.on || (fp && fp.at === k) ? 'on' : ''} ${fp && fp.at === k ? 'open' : ''}" title="${f.name}"><img src="${IMG()}/icons/ygo/${f.icon}" alt=""></button>`).join('')}${keycap('x', 'tf-key')}</div>
          ${fp ? filterPop(fp) : ''}
          <div class="td-scroll">
            <div class="mini-grid">${t.cards.concat(D.trunkMore).map(([id, owned, inDeck], k) => `
              ${miniCard(id, owned, inDeck, k === t.focus)}`).join('')}</div>
            <div class="td-bar"><span class="tb-up"></span><div class="tb-track"><i></i></div><span class="tb-down"></span></div>
          </div>
        </section>
      </div>
      <aside class="td-card panel enter" style="--i:2">
        ${tdcInfo(c)}
        <div class="tdc-own">
          <div class="cz-n"><span class="l">In deck</span><b class="lime">${c.inDeck}</b></div>
          <div class="cz-n"><span class="l">In trunk</span><b>${c.owned - c.inDeck}</b></div>
          <div class="cz-n"><span class="l">Owned</span><b>${c.owned}</b></div>
        </div>
      </aside>
      <section class="td-deck panel enter" style="--i:3">
        <div class="tdd-head">
          <h3>${ico('style')} Main Deck</h3>
          <b class="deck-n">${d.n}</b><span class="deck-range">/ ${d.min}–${d.max}</span>
          <div class="tdd-ratio">
            <div class="ratio"><i class="m" style="flex:${d.mon}"></i><i class="s" style="flex:${d.spl}"></i><i class="t" style="flex:${d.trp}"></i></div>
            <div class="ratio-l"><span class="m">${d.mon} Monsters</span><span class="s">${d.spl} Spells</span><span class="t">${d.trp} Traps</span></div>
          </div>
          <div class="curve">${d.curve.map((v, k) => `<div class="bar"><i style="--h:${Math.round((v / peak) * 100)}%"></i><b>${v || ''}</b><span>${LV[k]}</span></div>`).join('')}</div>
        </div>
        <div class="tdd-scroll">
          <div class="deck-grid">${copies.map(([id, k], i) => `
            <div class="dcard k-${k} enter" style="--i:${4 + Math.floor(i / 10)}">${card(id)}</div>`).join('')}${Array.from({ length: d.max - copies.length }, () => '<div class="d-slot"></div>').join('')}</div>
          <div class="td-bar"><span class="tb-up"></span><div class="tb-track"><i></i></div><span class="tb-down"></span></div>
        </div>
        <div class="tdd-extra">
          <div class="ex-head"><b>${ico('layers')} Extra Deck</b><span>${d.extra} / ${d.extraMax}</span></div>
          <div class="ex-row">${Array.from({ length: d.extraMax }, () => '<div class="ex-slot"></div>').join('')}</div>
        </div>
      </section>
    </div>
    ${detail ? cardDetail(detail) : ''}
    ${ribbon(detail ? D.ribbon.trunkDetail : pop === 'sort' ? D.ribbon.trunkSort : pop ? D.ribbon.trunkFilter : D.ribbon.trunk)}`);
  };
  S.trunk = trunkScreen(null);
  S['trunk-attr'] = trunkScreen('attr');
  S['trunk-type'] = trunkScreen('type');
  S['trunk-level'] = trunkScreen('level');
  S['trunk-sort'] = trunkScreen('sort');
  S['trunk-detail'] = () => trunkScreen(null, D.trunkDetail)();
  S['trunk-detail-many'] = () => trunkScreen(null, D.trunkDetailMany)();

  // ---------------------------------------------------------------- trunk: Related slideout
  // LB on the trunk slides in the cards related to the highlighted one from
  // the left, over the trunk; the card panel beside it shows the related card
  // highlighted in the list. At the top, how they can relate
  // ("links"), most specific first: named by name, the archetype, the
  // Monster Type, the Attribute. The list keeps that order, one section per
  // link, each card under the first link it matches. X flips Owned /
  // Unowned; A adds an owned card's copy to the deck, as on the trunk;
  // B closes. The card panel says why the highlighted card is related (the
  // words that matched lit up) and where its copies are, or where to find it.
  const relMark = t => t.replace(/\[\[(.+?)\]\]/g, '<mark>$1</mark>');
  const relLinkIco = (l, R) => (l.art ? art(R.card.id, 'rl-art') : l.glyph ? ico(l.glyph, 'rl-glyph') : l.icons ? `<span class="rl-icons">${l.icons.map(yg).join('')}</span>` : yg(l.icon));
  const relatedPanel = ({ view, owned, focus, added, end, R = D.related }) => {
    const c = R.card;
    const has = x => (owned ? x.owned > 0 : x.owned === 0);
    const cards = R.cards.map(x => (added && x.id === focus ? Object.assign({}, x, { inDeck: x.inDeck + 1 }) : x));
    const shown = cards.filter(has);
    const nOwned = cards.filter(x => x.owned > 0).length, nNot = cards.length - nOwned;
    const fc = cards.find(x => x.id === focus);
    // Strength pips: 4 for the most specific link, 1 for the broadest.
    const strength = k => `<span class="rl-str">${[0, 1, 2, 3].map(n => `<i class="${n < 4 - k ? 'on' : ''}"></i>`).join('')}</span>`;
    const tile = x => {
      const left = x.owned - x.inDeck;
      return `<div class="rs-tile mini ${x.id === focus ? 'focus' : ''} ${owned && left === 0 ? 'ghost' : ''} ${owned ? '' : 'unowned'} ${added && x.id === focus ? 'just-added' : ''}">${card(x.id)}${owned && left ? `<span class="own">×${left}</span>` : ''}${owned && x.inDeck ? `<span class="indeck">${x.inDeck}</span>` : ''}</div>`;
    };
    const row = x => {
      const left = x.owned - x.inDeck;
      return `<div class="rs-row ${x.id === focus ? 'focus' : ''} ${owned ? '' : 'unowned'}">
        ${art(x.id, 'rs-thumb')}
        <b class="rs-rname">${x.name}</b>
        ${owned ? `<div class="rs-rn">${left ? `<span class="own">×${left}</span>` : ''}${x.inDeck ? `<span class="indeck">${x.inDeck}</span>` : ''}</div>` : ''}
      </div>`;
    };
    // Shown links, numbered 1.. without gaps once empty ones are left out.
    let n = 0;
    const rank = R.links.map((l, k) => (shown.some(x => x.link === k) ? ++n : 0));
    const sections = R.links.map((l, k) => {
      const list = shown.filter(x => x.link === k);
      // A link with no cards in this mode is left out.
      if (!list.length) return '';
      const body = view === 'list' ? `<div class="rs-rows">${list.map(row).join('')}</div>` : `<div class="rs-grid">${list.map(tile).join('')}</div>`;
      return `<section class="rs-sec ${fc && fc.link === k ? 'cur' : ''}">
        <div class="rs-sech"><span class="rs-n">${rank[k]}</span>${relLinkIco(l, R)}<b>${l.label}</b><span class="rs-sub">${l.sub}</span>${strength(k)}<span class="rs-cnt">${list.length}</span></div>
        ${body}
      </section>`;
    }).join('');
    const kindIcons = fc.atk !== undefined
      ? `${yg(`attributes/att_${fc.attr.toLowerCase()}.png`)}${yg(`monster_types/type_${fc.race.toLowerCase().replace(/[- ]/g, '_')}.png`)}`
      : `${yg(`attributes/att_${/Trap/.test(fc.kind) ? 'trap' : 'spell'}.png`)}${fc.st ? yg(`st_types/${fc.st}.png`) : ''}`;
    const info = `
      <aside class="td-card panel rs-info ${owned ? '' : 'is-unowned'}">
        <h2>${fc.name}</h2>
        <div class="tdc-top">
          ${card(fc.id, 'tdc-img')}
          <div class="tdc-stats">${fc.atk !== undefined ? `
            <div class="tdc-row"><span class="tdc-lv">${yg('stats/stat_level.png')}<b>${fc.level}</b></span><span class="tdc-kind">${kindIcons}</span></div>
            <div class="tdc-row tdc-fig">${yg('stats/stat_atk.png')}<b>${tabNum(fc.atk)}</b></div>
            <div class="tdc-row tdc-fig">${yg('stats/stat_def.png')}<b>${tabNum(fc.def)}</b></div>` : `
            <div class="tdc-row"><span class="tdc-kind rs-stk">${kindIcons}</span></div>`}
          </div>
        </div>
        <div class="tdc-text"><p>${relMark(fc.text)}</p><div class="tx-bar"><i></i></div></div>
        ${owned ? `<div class="tdc-own">
          <div class="cz-n"><span class="l">In deck</span><b class="lime">${fc.inDeck}</b></div>
          <div class="cz-n"><span class="l">In trunk</span><b>${fc.owned - fc.inDeck}</b></div>
          <div class="cz-n"><span class="l">Owned</span><b>${fc.owned}</b></div>
        </div>` : `<div class="tdc-own rs-found">${ico('lock')}<b>Not owned</b></div>`}
      </aside>`;
    return [info, `
    <aside class="rs-panel panel ${view === 'list' ? 'is-list' : ''} ${owned ? '' : 'is-unowned'}">
      <div class="rs-head">
        ${ico('stacks', 'ph-ico')}<h2>Related</h2>
        <div class="rs-to">${art(c.id, 'rs-toart')}<span class="l">to</span><b>${c.name}</b></div>
        <div class="spacer"></div>
        ${keycap('b', 'rs-close')}
      </div>
      <div class="rs-mode">
        <div class="rs-seg"><button class="${owned ? 'on' : ''}">${ico('inventory_2')}Owned<b>${nOwned}</b></button><button class="${owned ? '' : 'on'}">${ico('storefront')}Unowned<b>${nNot}</b></button></div>
        ${keycap('x')}
      </div>
      <div class="rs-scroll">
        <div class="rs-list ${end ? 'at-end' : ''}">${sections}</div>
        <div class="td-bar"><span class="tb-up"></span><div class="tb-track"><i></i></div><span class="tb-down"></span></div>
      </div>
      ${added ? `<div class="toast rs-toast">${ico('add_circle')}<b>+1</b><span>${fc.name} → Main Deck</span></div>` : ''}
    </aside>`];
  };
  const relatedScreen = opts => () => {
    const R = opts.R || D.related;
    const keep = [D.trunk, D.deckGrid, D.ribbon.trunk];
    // The trunk's own card panel is swapped out; only Dark Magician is in the
    // mocked trunk, so the others leave its highlight where it was.
    D.trunk = Object.assign({}, D.trunk, R.trunkFocus === undefined ? {} : { focus: R.trunkFocus, card: R.card });
    if (opts.added) {
      D.trunk.deck = Object.assign({}, D.trunk.deck, { n: 41, spl: 13 });
      const at = D.deckGrid.findIndex(x => x[2] === 't');
      D.deckGrid = D.deckGrid.slice(0, at).concat([[opts.focus, 1, 's']], D.deckGrid.slice(at));
    }
    D.ribbon.trunk = opts.owned ? D.ribbon.trunkRelated : D.ribbon.trunkRelatedUnowned;
    try {
      let html = trunkScreen(null)();
      if (opts.added) {
        html = html.replace(new RegExp(`(<div class="dcard k-s)( enter" style="--i:\\d+"><div class="card " style=""><img src="[^"]*/${opts.focus}\\.png")`), '$1 just-added$2')
          .replace(/<b class="deck-n">41<\/b>/, '<b class="deck-n bump">41</b>');
      }
      const [info, panel] = relatedPanel(opts);
      html = html.replace(/<aside class="td-card[\s\S]*?<\/aside>/, () => info);
      return html.replace('<div class="ribbon">', panel + '<div class="ribbon">').replace('scr-trunkdeck', 'scr-trunkdeck has-related');
    } finally { [D.trunk, D.deckGrid, D.ribbon.trunk] = keep; }
  };
  S['trunk-related'] = relatedScreen({ view: 'grid', owned: true, focus: 2314238 });
  S['trunk-related-unowned'] = relatedScreen({ view: 'grid', owned: false, focus: 68334074 });
  S['trunk-related-added'] = relatedScreen({ view: 'grid', owned: true, focus: 2314238, added: true });
  S['trunk-related-list'] = relatedScreen({ view: 'list', owned: true, focus: 2314238 });
  S['trunk-related-list-unowned'] = relatedScreen({ view: 'list', owned: false, focus: 68334074 });
  // Scrolled to the end: the broadest links (any Level 7, Normal or any monster).
  S['trunk-related-end'] = relatedScreen({ view: 'grid', owned: true, focus: 40619825, end: true });
  S['trunk-related-field'] = relatedScreen({ view: 'grid', owned: true, focus: 18605135, R: D.relatedUmi });
  S['trunk-related-trap'] = relatedScreen({ view: 'grid', owned: true, focus: 67287533, R: D.relatedBoard });

  // ---------------------------------------------------------------- choose the next opponent
  // The run's rounds as hex nodes: done, now, Shadow Duels, the boss.
  const runMap = p => Array.from({ length: p.rounds }, (_, k) => {
    const n = k + 1;
    const cls = [n < p.round ? 'done' : n === p.round ? 'now' : '', p.shadowRounds.includes(n) ? 'shadow' : '', n === p.boss ? 'boss' : ''].join(' ');
    return `<div class="node ${cls}"><span>${n < p.round ? ico('check') : n === p.boss ? ico('crown') : n}</span>${p.shadowRounds.includes(n) && n !== p.boss && n !== p.round ? `<i class="nskull">${ico('skull')}</i>` : ''}</div>`;
  }).join('<b class="link"></b>');
  // rogue_view.rs danger(): flames by the strongest cards an opponent plays.
  const DANGER = ['Unknown', 'Fair', 'Tough', 'Brutal'];
  const danger = n => `<div class="danger">${[1, 2, 3].map(d => ico('local_fire_department', d <= n ? 'on' : '')).join('')}<span>${DANGER[n]}</span></div>`;
  // SHOP BOOST: what the shop after a win leans towards, a lime strip each.
  const shopBoost = (b, head = true) => `
    <div class="sboost">
      ${head ? `<div class="sb-head">${ico('bolt')}<span>Shop boost</span></div>` : ''}
      <div class="bstrip"><i class="bs-i">${ico('style', 'bs-ico')}</i><span>${b.cards}</span></div>
      <div class="bstrip"><i class="bs-i"><img class="bs-pack" src="${IMG()}/packs/${b.pack.img}" alt=""></i><span>${b.pack.name}</span></div>
      <div class="bstrip"><i class="bs-i">${sigil(b.sigil.icon, 'bs-sig')}</i><span>${b.sigil.name}</span></div>
    </div>`;

  // For mouse players: a Back button in the top right corner (B on a controller).
  const backBtn = () => `<div class="corner-back enter" style="--i:1">${btn({ label: 'Back', icon: 'arrow_back', cls: 'small' })}</div>`;

  // ---------------------------------------------------------------- starting character
  // A new run: pick a duelist (grid, left) and see their kit (right): the
  // loadout (X switches; the second unlocks at Challenge Lv. 2), its 4 packs,
  // staples and relic, and the Challenge level (LB/RB), whose modifiers stack.
  const ROMAN = ['I', 'II'];
  const characterScreen = c => () => {
    const who = D.characters[c.focus], soon = !who.img, locked = soon || !!who.lock, lo = c.loadouts[c.loadout];
    // Not in the game yet: a hatched placeholder with the duelist's initials.
    const initials = n => n.split(' ').filter(w => /^[A-Z]/.test(w)).map(w => w[0]).join('').slice(0, 2);
    const tiles = D.characters.map((d, k) => (d.era && !(D.characters[k - 1] || {}).era ? `<div class="cg-era"><span>${d.era}</span></div>` : '') + `
      <div class="ctile ${k === c.focus ? 'focus' : ''} ${d.img && d.lock ? 'locked' : ''} ${d.img ? '' : 'soon'}">${d.img
        ? portrait(d.img) + (d.lock ? `<i class="ct-lock">${ico('lock')}</i>` : '')
        : `<i class="ct-soon"><b>${initials(d.name)}</b><span>Soon</span></i>`}</div>`).join('');
    const soonN = D.characters.filter(d => !d.img).length;
    const tabs = c.loadouts.map((l, k) => {
      const shut = k === 1 && !c.loadoutOpen;
      return `<div class="lo-tab ${k === c.loadout ? 'on' : ''} ${shut ? 'shut' : ''}">
        <span class="lo-n">Loadout ${ROMAN[k]}</span>
        ${shut ? `<span class="lo-sub">${ico('lock')}${c.loadoutLock}</span>` : `<span class="lo-sub">${l.name}</span>`}
      </div>`;
    }).join('');
    const fan = lo.packs.map((p, k) => `<img class="pf-pack" style="--k:${k}" src="${IMG()}/packs/${p.img}" alt="">`).join('');
    const pips = Array.from({ length: c.levels.length }, (_, k) => {
      const st = k > c.unlocked ? 'locked' : k === c.level ? 'now' : k < c.unlocked ? 'beaten' : 'open';
      return `<div class="lv ${st}"><span>${st === 'locked' ? ico('lock') : k}</span></div>`;
    }).join('<b class="link"></b>');
    // Lv 0 is "No modifiers"; from Lv 1 up, every level's modifier so far.
    const mods = c.level === 0 ? [[0, c.levels[0]]] : c.levels.map((m, k) => [k, m]).slice(1, c.level + 1);
    return scr('character', `
    <header class="chead enter" style="--i:0"><span class="kicker">New run · ${D.characters.filter(d => d.img && !d.lock).length} of ${D.characters.length} unlocked${soonN ? ` · ${soonN} coming soon` : ''}</span><h1>Choose a duelist</h1></header>
    ${backBtn()}
    <div class="ch-left enter" style="--i:1">
      <div class="cg-wrap ${who.era ? 'scrolled' : ''}"><div class="cgrid">${tiles}</div>
        <div class="td-bar"><span class="tb-up"></span><div class="tb-track"><i></i></div><span class="tb-down"></span></div></div>
      <div class="cname ${soon ? 'soon' : locked ? 'locked' : ''}"><b>${who.name}</b>${soon ? `<span>${ico('hourglass_top')}Coming soon</span>` : locked ? `<span>${ico('lock')}Locked</span>` : `<span>${ico('check')}Unlocked</span>`}</div>
    </div>
    <section class="ch-kit panel enter ${locked ? 'is-locked' : ''} ${soon ? 'is-soon' : ''}" style="--i:2">
      <div class="ck-body">
        <div class="ck-loadout">
          <div class="lo-tabs">${tabs}${keycap('x', 'lo-key')}</div>
          <div class="ck-row">
            <div class="ck-sec ck-packs">
              <h3>${ico('layers')}Starting packs</h3>
              <div class="pf-wrap"><div class="pack-fan">${fan}</div>
                <ol class="pf-names">${lo.packs.map(p => `<li>${p.name}</li>`).join('')}</ol></div>
            </div>
          </div>
          <div class="ck-sec ck-staples">
            <h3>${ico('style')}Staple cards</h3>
            <div class="st-row">${lo.staples.map(id => card(id)).join('')}</div>
          </div>
          <div class="ck-sec ck-relic">
            <h3>${ico('auto_awesome')}Starting relic</h3>${fuseTags(lo.relic.icon, [lo.relic.icon])}
            <div class="rl-row"><div class="sig-wrap">${sigil(lo.relic.icon)}</div><div class="rl-txt"><b>${lo.relic.name}</b>${textBox(lo.relic.text)}</div></div>
          </div>
        </div>
        <div class="ck-challenge">
          <h3>${ico('local_fire_department')}Challenge level</h3>
          <div class="lv-head">${keycap('lb')}<div class="lv-big"><span>Lv.</span><b>${c.level}</b></div>${keycap('rb')}</div>
          <div class="lv-pips">${pips}</div>
          <div class="mods">${mods.map(([k, m]) => `<div class="mod ${k === c.level ? 'new' : ''}"><span class="md-lv">${k}</span><span class="md-t">${m}</span></div>`).join('')}</div>
          <p class="lv-note">${c.unlocked < c.levels.length - 1 ? `Win on Lv. ${c.unlocked} to unlock Lv. ${c.unlocked + 1}` : 'Every level unlocked'}</p>
        </div>
      </div>
      ${soon ? `<div class="ck-lockcard soon">${ico('hourglass_top', 'lc-ico')}<b>Coming soon</b><span>${who.name} isn't in the game yet</span>${who.lock ? `<em>${ico('lock')}${who.lock}</em>` : ''}</div>`
        : locked ? `<div class="ck-lockcard">${ico('lock', 'lc-ico')}<b>Locked</b><span>${who.lock}</span></div>` : ''}
    </section>
    ${ribbon(locked ? [['dpad', 'Move'], ['b', 'Back']] : D.ribbon.character)}`);
  };
  S.character = characterScreen(D.character);
  S['character-loadout'] = characterScreen(D.characterB);
  S['character-locked'] = characterScreen(D.characterLocked);
  S['character-soon'] = characterScreen(D.characterSoon);

  // X: the highlighted opponent's shop-boost sigil (the one you could buy
  // after beating them) in a modal of a fixed size over a dimmed screen.
  const pathSigil = c => {
    const g = c.boost.sigil;
    return `
    <div class="modal-dim ps-dim"><div class="sig-modal panel enter" style="--i:0">
      <div class="sm-head">${ico('auto_awesome', 'sm-ico')}<h4>Sigil info</h4>${fuseTags(g.icon, D.run.sigils, true)}${keycap('b', 'sm-close')}</div>
      <div class="si-body">
        <div class="sig-wrap">${sigil(g.icon)}</div>
        <div class="si-txt"><b>${g.name}</b>${textBox(g.text)}</div>
      </div>
      <div class="sm-src">${ico('bolt')}<span>Shop boost · in the shop after you beat <b>${c.mystery ? '???' : c.name}</b></span></div>
    </div></div>`;
  };
  const pathScreen = info => () => {
    const p = D.path;
    const choice = (c, k) => `
      <div class="choice ${c.focus ? 'focus' : ''} ${c.mystery ? 'mystery' : ''} enter" style="--i:${k + 2}">
        <div class="ch-portrait">${c.mystery ? `<div class="ch-q">?</div><div class="ch-reveal">${keycap('y')}<span>Reveal</span>${ico('monetization_on')}<b>${c.reveal}</b></div>` : portrait(c.portrait)}</div>
        <div class="ch-body">
          <h2>${c.mystery ? '???' : c.name}</h2>
          ${danger(c.mystery ? 0 : c.danger)}
          <div class="ch-stats">${chip({ icon: 'favorite', value: fmt(p.lp), label: 'LP', cls: 'lp' })}</div>
          ${shopBoost(c.boost)}
        </div>
      </div>`;
    return scr('path', `
    <header class="pathhead enter" style="--i:0"><span class="kicker">Round ${p.round} of ${p.rounds}</span><h1>Choose your opponent</h1></header>
    <div class="runmap enter" style="--i:1">${runMap(p)}</div>
    ${backBtn()}
    <div class="choices">${p.choices.map(choice).join('')}</div>
    ${info ? pathSigil(p.choices.find(c => c.focus)) : ''}
    ${ribbon(info ? D.ribbon.pathSigil : D.ribbon.path)}`);
  };
  S.path = pathScreen(false);
  S['path-sigil'] = pathScreen(true);

  // ---------------------------------------------------------------- shadow duelist
  // A Shadow Duel round: one duelist drawn at random from the shadow pool,
  // a reroll for coins, the curses they bring, and a fixed shop boost.
  // With info, X's sigil modal over it, as on Choose opponent.
  const shadowScreen = info => () => {
    const p = D.shadowDuelist, d = p.duelist;
    return scr('shadowduel', `
    <header class="pathhead enter" style="--i:0"><span class="kicker">Round ${p.round} of ${p.rounds}</span><h1>Shadow Duel</h1></header>
    <div class="runmap enter" style="--i:1">${runMap(p)}</div>
    ${backBtn()}
    <div class="sd-body">
      <div class="choice sd-duelist enter" style="--i:2">
        <div class="ch-portrait">${portrait(d.portrait)}${shadowTag('sd-tag')}</div>
        <div class="ch-body">
          <h2>${d.name}</h2>
          ${danger(d.danger)}
          <div class="ch-stats">${chip({ icon: 'favorite', value: fmt(p.lp), label: 'LP', cls: 'lp' })}</div>
          ${shopBoost(p.boost)}
        </div>
      </div>
      <div class="sd-right">
        <section class="curses panel enter" style="--i:3">
          <h3>${ico('skull')} Curses</h3>
          <div class="cu-list">${p.curses.map((c, k) => `
            <div class="curse enter" style="--i:${k + 4}">
              <div class="cu-badge">${ico('skull')}</div>
              <div class="cu-txt"><b>${c.name}</b><span>${c.text}</span></div>
            </div>`).join('')}</div>
        </section>
        <div class="sd-actions">
          ${btn({ label: 'Duel', icon: 'swords', cls: 'primary focus big', i: 7, key: 'a' })}
          ${btn({ label: 'Reroll', icon: 'refresh', sub: 'Draw another duelist', cls: 'reroll', i: 8, price: p.reroll, key: 'y' })}
        </div>
      </div>
    </div>
    ${info ? pathSigil({ name: d.name, boost: p.boost }) : ''}
    ${ribbon(info ? D.ribbon.pathSigil : D.ribbon.shadowDuelist)}`);
  };
  S['shadow-duelist'] = shadowScreen(false);
  S['shadow-duelist-sigil'] = shadowScreen(true);

  // ---------------------------------------------------------------- final scorecard
  const runEnd = s => () => {
    const runPips = s.won ? '' : `<div class="run-pips">${Array.from({ length: s.rounds }, (_, k) => {
      const n = k + 1;
      const c = n < s.reached ? 'done' : n === s.reached ? 'lost' : '';
      return `<i class="${c} ${s.shadowRounds.includes(n) ? 'shadow' : ''}">${n < s.reached ? ico('check') : n === s.reached ? ico('close') : n}</i>`;
    }).join('')}</div>`;
    const fate = s.won ? '' : `
    <div class="fate panel enter" style="--i:7">
      <div class="fate-portrait">${portrait(s.fate.portrait)}</div>
      <div class="fate-txt">
        <span class="kicker">Defeated by</span><b>${s.fate.name}</b>
        <span class="fate-round">Round ${s.fate.round}${s.fate.shadow ? ' · Shadow Duel' : ''}</span>
        <span class="fate-blow">${ico('swords')}${s.fate.blowText}</span>
        <span class="fate-lp">${s.fate.lpLeft}</span>
      </div>
    </div>`;
    return `<div class="scr scr-runend ${s.won ? 'is-won' : 'is-lost'}">${bgfx()}
    <div class="score-rays"></div>
    <div class="score-head enter" style="--i:0"><span class="kicker">Rogue Mode · Slot 01</span><h1>${s.title}</h1><span class="score-sub">${s.sub}</span>${runPips}</div>
    <div class="grade enter" style="--i:1"><span class="g-l">Rank</span><b>${s.grade}</b></div>
    <div class="score-stats">${s.stats.map((x, k) => `<div class="stat ${x.cls || ''} enter" style="--i:${k + 2}">${ico(x.icon)}<b class="v">${x.value}</b><span class="l">${x.label}</span></div>`).join('')}</div>
    <div class="mvp panel enter" style="--i:8">${card(s.mvp.id, 'mvp-card')}<div class="mvp-txt"><span class="kicker">MVP card</span><b>${s.mvp.name}</b><span>${s.mvp.note}</span></div></div>
    <div class="score-sigils panel enter" style="--i:9"><h3>${ico('auto_awesome')} Sigils <span class="count">${s.sigils.length}</span></h3><div class="ss-row">${s.sigils.map(x => sigil(x)).join('')}</div></div>
    ${fate}
    <div class="score-actions enter" style="--i:10">${btn({ label: 'Finish run', icon: 'flag', cls: 'primary focus', key: 'a' })}</div>
    ${ribbon(D.ribbon.runend)}${overlay()}</div>`;
  };
  S.runend = runEnd(D.runend);
  S['runend-lost'] = runEnd(D.runendLost);

  const R = S.round, V = S.vs, B = S.battle;
  S.round = variant(D.run, R);
  S['round-normal'] = variant(D.runNormal, R);
  S['round-many'] = variant(D.runMany, R);
  S['round-info'] = variant(D.runInfo, R);
  S['round-fuse'] = variant(D.runFuse, R);
  S['round-cursed'] = variant(D.runCursed, R);
  S['round-cursed-info'] = variant(D.runCursedInfo, R);
  S['round-cursed-long'] = variant(D.runCursedLong, R);
  S['shadow-duelist'] = variant(D.run, S['shadow-duelist']);
  S['shadow-duelist-sigil'] = variant(D.run, S['shadow-duelist-sigil']);
  S['sigil-cursed'] = variant(D.run, S['sigil-cursed']);
  S['sigil-cursed-long'] = variant(D.run, S['sigil-cursed-long']);
  S.path = variant(D.runNormal, S.path);
  S['path-sigil'] = variant(D.runNormal, S['path-sigil']);
  S.vs = variant(D.run, V);
  S['vs-normal'] = variant(D.runNormal, V);
  S['vs-card'] = variant(D.runNormal, S['vs-card']);
  S['vs-long'] = variant(D.runLong, S.vs);
  S.battle = variant(D.runNormal, B);
  S['battle-shadow'] = variant(D.run, B);
  // The prompt and the turn splash are the normal duel's: the field's plates
  // add its sigils.
  S['battle-prompt'] = variant(D.runNormal, S['battle-prompt']);
  S.turn = variant(D.runNormal, S.turn);
  // ---------------------------------------------------------------- sigil overflow (Trello #171)
  // A monster boosted by 7 sigils. Today the list sits inside the card info
  // panel and runs out of it; the designs take it out into a panel Select
  // opens (Start becomes the menu, End Turn lives in the phase overlay).
  const SS = () => D.sigilStack;
  const total = k => SS().base[k] + SS().sigils.reduce((n, s) => n + s[k], 0);
  const signed = n => (n > 0 ? `+${fmt(n)}` : n < 0 ? `\u2212${fmt(-n)}` : '\u00b10');
  const stackCard = () => ({ ...D.battle.detail, raised: { atk: total('atk'), def: total('def') } });
  const figUD = (icon, was, now) => `<div class="tdc-row tdc-fig ${now > was ? 'up' : now < was ? 'down' : ''}">${yg(icon)}<b>${tabNum(now)}</b></div>`;
  const infoTop = c => `
        <h2>${c.name}</h2>
        <div class="tdc-top">
          ${card(c.id, 'tdc-img')}
          <div class="tdc-stats">
            <div class="tdc-row"><span class="tdc-lv">${yg('stats/stat_level.png')}<b>${c.level}</b></span><span class="tdc-kind">${yg(`attributes/att_${c.attr.toLowerCase()}.png`)}${yg(`monster_types/type_${c.race.toLowerCase().replace(/[- ]/g, '_')}.png`)}</span></div>
            ${figUD('stats/stat_atk.png', c.atk, c.raised.atk)}
            ${figUD('stats/stat_def.png', c.def, c.raised.def)}
          </div>
        </div>`;
  // The info panel's new footer: one line, whatever the count. Overlapped
  // icons (4 at most, then +N), the count, and Select. `open`: lit, joined to
  // the side panel.
  const sigBadge = open => {
    const g = SS().sigils, show = g.slice(0, 4);
    return `<div class="sg-badge ${open ? 'open' : ''}">
        <span class="sg-stack">${show.map(s => `<span class="sg-chip ${s.cursed ? 'cursed' : ''}">${sigil(s.icon)}</span>`).join('')}${g.length > show.length ? `<span class="sg-more">+${g.length - show.length}</span>` : ''}</span>
        <b>${g.length} sigils</b>
        ${keycap('select', 'sg-key')}
      </div>`;
  };
  // The card info without the sigil list: stats (lime up, red down), text, badge.
  const cleanInfo = (c, open) => `${infoTop(c)}
        <div class="tdc-text"><p>${c.text}</p><div class="tx-bar"><i></i></div></div>
        ${sigBadge(open)}`;
  // A sigil's effect: its text, or a cursed one's boon and curse.
  const sigFx = s => s.cursed
    ? `<p class="fx-boon"><em>Boon</em>${s.boon}</p><p class="fx-curse"><em>Curse</em>${s.curse}</p>`
    : `<p>${s.text}</p>`;
  // Built around the battle screen: `detail` replaces the info panel's
  // content, `extra` is laid over the screen, `ribbon` its hints.
  const sigilBattle = (detail, extra, ribbonKeys, cls = '') => variant(D.runNormal, () => {
    const keep = D.battle;
    D.battle = { ...keep, ...D.battleSigils.battle, handRaise: { atk: total('atk'), def: total('def') }, ribbon: ribbonKeys };
    try {
      return scr('battle', battleBody())
        .replace(/<aside class="detail td-card panel enter" style="--i:3">[\s\S]*?<\/aside>/, `<aside class="detail td-card panel ${cls} enter" style="--i:3">${detail}</aside>${extra}`)
        .replace('scr-battle', `scr-battle scr-sigilp ${cls}`);
    } finally { D.battle = keep; }
  });

  // Today: the list inside the info panel, as boosting_sigils draws it (icon,
  // name in lime, the effect under it), pushing the card text out and running
  // past the frame.
  S['sigil-overflow'] = sigilBattle(`${infoTop(stackCard())}
        <div class="tdc-sigs today">${SS().sigils.map(s => `<div class="tdc-sig2">${sigil(s.icon)}<div><b>${s.name}</b><span>${s.cursed ? `${s.boon} ${s.curse}` : s.text}</span></div></div>`).join('')}</div>
        <div class="tdc-text"><p>${D.battle.detail.text}</p><div class="tx-bar"><i></i></div></div>`,
  `<div class="mk-note mk-bad">Today · 7 sigils push the card text out and run past the frame</div>`,
  [['a', 'Summon'], ['x', 'Set'], ['b', 'Cancel'], ['y', 'Details'], ['rb', 'Next phase'], ['select', 'Menu'], ['start', 'End Turn']]);

  // The new info panel, side panel shut: it never grows, the badge is one line.
  S['sigil-closed'] = sigilBattle(cleanInfo(stackCard(), false), `<div class="mk-note">Info panel: no list, one-line badge · Select opens the sigils</div>`, D.ribbonSigil.closed);

  // A · Drawer: a panel docked to the info panel's right edge, under the
  // phase track. One row a sigil (icon, name, its effect), scrolling with
  // the right stick. No ATK/DEF figures: not every sigil changes stats.
  const drawerRow = (s, k) => `
      <div class="sgp-row ${s.cursed ? 'cursed' : ''} enter" style="--i:${4 + k}">
        <div class="sgp-ico">${sigil(s.icon)}</div>
        <div class="sgp-body">
          <div class="sgp-name"><b>${s.name}</b>${s.cursed ? ico('skull', 'sgp-skull') : ''}</div>
          ${sigFx(s)}
        </div>
      </div>`;
  const drawer = (note, cls) => sigilBattle(cleanInfo(stackCard(), true), `
    <aside class="sgp sgp-a panel enter" style="--i:3">
      <div class="sgp-head"><h3>${ico('auto_awesome')}Sigils on this card</h3><span class="count">${SS().sigils.length}</span></div>
      <div class="sgp-scroll"><div class="sgp-list">${SS().sigils.map(drawerRow).join('')}</div><div class="tx-bar"><i></i></div></div>
      <div class="sgp-foot">${keycap('rs')}<span>Scroll</span>${keycap('select')}<span>Close</span></div>
    </aside>
    <div class="mk-note">${note}</div>`, D.ribbonSigil.open, cls);
  S['sigil-a-drawer'] = drawer('A · Drawer: docked beside the info panel, full effects, scrolls', 'is-a');
  // Scrolled to the end (right stick): the cursed ones, boon and curse split.
  S['sigil-a-scrolled'] = drawer('A · Drawer, scrolled to the end: cursed sigils show boon and curse', 'is-a scrolled');

  // B · Ledger: the same place, but a sum. Base, one line a sigil with its
  // change in an ATK and a DEF column, the total pinned at the bottom; each
  // line's effect in small type under it.
  const ledgerRow = (s, k) => {
    const col = n => `<span class="lg-n ${n > 0 ? 'up' : n < 0 ? 'down' : 'zero'}">${n ? signed(n) : '\u2014'}</span>`;
    return `
      <div class="lg-row ${s.cursed ? 'cursed' : ''} enter" style="--i:${4 + k}">
        <div class="lg-line">${sigil(s.icon)}<span class="lg-nm"><b>${s.name}</b>${s.cursed ? ico('skull', 'sgp-skull') : ''}</span>${col(s.atk)}${col(s.def)}</div>
        <div class="lg-fx">${s.cursed ? `<span class="fx-boon">${s.boon}</span> <span class="fx-curse">${s.curse}</span>` : s.text}</div>
      </div>`;
  };
  S['sigil-b-ledger'] = sigilBattle(cleanInfo(stackCard(), true), `
    <aside class="sgp sgp-b panel enter" style="--i:3">
      <div class="lg-head"><span>Sigils</span>${yg('stats/stat_atk.png')}${yg('stats/stat_def.png')}</div>
      <div class="lg-row lg-base"><div class="lg-line"><span class="lg-dot"></span><span class="lg-nm"><b>Printed</b></span><span class="lg-n">${fmt(SS().base.atk)}</span><span class="lg-n">${fmt(SS().base.def)}</span></div></div>
      <div class="sgp-scroll"><div class="sgp-list">${SS().sigils.map(ledgerRow).join('')}</div><div class="tx-bar"><i></i></div></div>
      <div class="lg-row lg-total"><div class="lg-line"><span class="lg-dot"></span><span class="lg-nm"><b>Now</b></span><span class="lg-n ${total('atk') > SS().base.atk ? 'up' : 'down'}">${fmt(total('atk'))}</span><span class="lg-n ${total('def') > SS().base.def ? 'up' : 'down'}">${fmt(total('def'))}</span></div></div>
    </aside>
    <div class="mk-note">B · Ledger: the sum, line by line · total pinned</div>`, D.ribbonSigil.open, 'is-b');

  // C · Flip: no second panel. Select turns the info panel over to its
  // sigil side (tabs on top); the field stays clear. The card name stays,
  // so you still know what you're looking at.
  const flipRow = (s, k) => `
      <div class="fl-row ${s.cursed ? 'cursed' : ''} enter" style="--i:${4 + k}">
        <div class="fl-line">${sigil(s.icon)}<b>${s.name}</b>${s.cursed ? ico('skull', 'sgp-skull') : ''}</div>
        ${sigFx(s)}
      </div>`;
  S['sigil-c-flip'] = sigilBattle(`
        <div class="fl-tabs"><span class="fl-tab">${ico('style')}Card</span><span class="fl-tab on">${ico('auto_awesome')}Sigils <i>${SS().sigils.length}</i></span>${keycap('select', 'fl-key')}</div>
        <h2>${D.battle.detail.name}</h2>
        <div class="sgp-scroll"><div class="sgp-list">${SS().sigils.map(flipRow).join('')}</div><div class="tx-bar"><i></i></div></div>`,
  `<div class="mk-note">C · Flip: the info panel turns over · nothing covers the field</div>`,
  [['dpad', 'Move'], ['rs', 'Scroll sigils'], ['select', 'Card side'], ['b', 'Close'], ['start', 'Menu']], 'is-c');

  window.SCREENS = S;
  window.SCREEN_ORDER = ['title', 'slots', 'slots-delete', 'path', 'round', 'round-normal', 'trunk', 'shop', 'vs', 'vs-normal', 'battle', 'battle-shadow', 'turn', 'victory', 'sigil', 'runend', 'runend-lost', 'components', 'battle-prompt', 'shop-pack', 'shop-sigil', 'round-many', 'round-info', 'shadow-duelist', 'components-2', 'components-3', 'trunk-attr', 'trunk-type', 'trunk-level', 'trunk-sort', 'character', 'character-loadout', 'character-locked', 'trunk-detail', 'trunk-detail-many', 'character-soon', 'trunk-related', 'trunk-related-unowned', 'trunk-related-added', 'trunk-related-list', 'trunk-related-list-unowned', 'trunk-related-field', 'trunk-related-trap', 'trunk-related-end', 'battle-sigils', 'path-sigil', 'shadow-duelist-sigil', 'sigil-cursed', 'round-cursed', 'round-cursed-info', 'round-cursed-long', 'sigil-cursed-long', 'battle-phases', 'vs-card', 'slots-many', 'vs-long', 'battle-sigil-ask', 'battle-sigil-pick', 'battle-sigil-pick-multi', 'battle-sigil-pick-hand', 'battle-sigil-pick-many', 'battle-sigil-pick-many-scrolled', 'battle-sigil-pick-many-tab', 'round-fuse', 'shop-sigil-fuse'];
  window.H = { ico, card, art, sigil, portrait, btn, chip, coins, tag, pips, keycap, ribbon, lpbar, stars, fmt };
})();
