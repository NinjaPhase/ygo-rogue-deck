// Card roulette lab: the post-duel reward reels (ygo-rogue-duelist's reward
// slots) in four styles. The prize of every slot is picked before its reel
// starts, as core would pick it; the reel only shows it off.
//
// URL: ?style=A|B|C|D &count=1|2|5|6 &layout=grid|row &rar=mixed|common|rare|super|ultra
//      &seed=N (repeatable picks) &freeze=MS (spin every slot at once and hold the
//      frame MS in: for screenshots) &sound=off
(function () {
  const $ = id => document.getElementById(id);
  const Q = new URLSearchParams(location.search);
  const SND = '../../../assets/sound/';
  const BACK = `${window.TEX}/cover.png`;
  const src = id => (id === 'back' ? BACK : `${window.IMG}/cards/${id}.png`);

  // ---------------------------------------------------------------- data
  // Seto Kaiba's Deck (assets/data/rogue/opponents/001_seto_kaiba.json).
  const NAMES = { 89631139: 'Blue-Eyes White Dragon', 76184692: 'Hitotsu-Me Giant', 15303296: 'Ryu-Kishin', 6285791: 'The Wicked Worm Beast', 5053103: 'Battle Ox', 67724379: 'Koumori Dragon', 30113682: 'Judge Man', 91939608: 'Rogue Doll', 1184620: 'Kojikocy', 1784619: 'Uraby', 31122090: 'Gyakutenno Megami', 68516705: 'Mystic Horseman', 63308047: 'Terra the Terrible', 89494469: 'Dark Titan of Terror', 41949033: 'Dark Assailant', 75499502: 'Master & Expert', 97360116: 'Unknown Warrior of Fiend', 47060154: 'Mystic Clown', 45121025: 'Ogre of the Black Shadow', 4614116: 'Dark Energy', 98374133: 'Invigoration', 97169186: 'Smashing Ground', 19523799: 'Ookazi', 24611934: 'Ryu-Kishin Powered', 50005633: 'Swordstalker', 97590747: 'La Jinn the Mystical Genie of the Lamp', 26378150: 'Rude Kaiser', 73481154: 'Destroyer Golem', 10202894: 'Skull Red Bird', 81057959: 'D. Human', 21263083: 'Pale Beast', 66788016: 'Fissure', 4206964: 'Trap Hole', 83887306: 'Two-Pronged Attack', 19159413: 'De-Spell', 83764718: 'Monster Reborn', 17985575: 'Lord of D.', 43973174: 'The Flute of Summoning Dragon', 31553716: 'Spear Dragon', 11091375: 'Luster Dragon', 43586926: 'Twin-Headed Behemoth', 17655904: 'Burst Stream of Destruction' };
  const BY_RARITY = {
    ultra: [89631139, 83764718],
    super: [17985575, 43973174, 63308047, 17655904],
    rare: [66788016, 4206964, 89494469, 97590747, 11091375],
  };
  const special = new Set(Object.values(BY_RARITY).flat());
  BY_RARITY.common = Object.keys(NAMES).map(Number).filter(id => !special.has(id));
  const POOL = Object.keys(NAMES).map(Number);
  const LABEL = { common: 'COMMON', rare: 'RARE', super: 'SUPER RARE', ultra: 'ULTRA RARE' };
  // Small slots: the pack lab's badges.
  const SHORT = { common: 'C', rare: 'R', super: 'SR', ultra: 'UR' };
  const RCOL = { common: '#19f0ff', rare: '#60a5fa', super: '#a78bfa', ultra: '#facc15' };
  const PRICE = 15;

  // Each count's layout: card width, slot window. `wB`: the slot machine's
  // taller window, so the next and last cards peek out.
  const LAYOUTS = {
    1: { cw: 220, ww: 600, wh: 360, whB: 440 },
    2: { cw: 196, ww: 420, wh: 330, whB: 400 },
    grid: { cw: 112, ww: 290, wh: 192, whB: 196, gap: '10px 24px' },
    row5: { cw: 122, ww: 184, wh: 214, whB: 250, gap: '0 12px', sm: true },
    row6: { cw: 104, ww: 154, wh: 186, whB: 222, gap: '0 10px', sm: true },
  };

  // ---------------------------------------------------------------- options
  // C2: the carousel as GPUI could draw it (no 3D transforms).
  const kind = () => (opt.style === 'C2' ? 'C' : opt.style);
  const opt = {
    count: +(Q.get('count') || 2), layout: Q.get('layout') || 'grid', style: Q.get('style') || 'C',
    rar: Q.get('rar') || 'mixed', speed: 1, reduced: Q.get('reduced') === 'on', sound: Q.get('sound') || 'on', vol: .6,
  };
  let rnd = Math.random;
  if (Q.has('seed')) {
    let s = +Q.get('seed') >>> 0;
    rnd = () => { s = (s + 0x6d2b79f5) >>> 0; let t = s; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
  }
  const pick = a => a[(rnd() * a.length) | 0];
  function seg(id, key, conv = v => v) {
    const box = $(id);
    box.querySelectorAll('.pill').forEach(b => {
      b.classList.toggle('on', String(conv(b.dataset.v)) === String(opt[key]));
      b.onclick = () => {
        opt[key] = conv(b.dataset.v);
        box.querySelectorAll('.pill').forEach(x => x.classList.toggle('on', x === b));
        if (['count', 'layout', 'style', 'rar'].includes(key)) build();
      };
    });
  }
  seg('opt-count', 'count', Number);
  seg('opt-layout', 'layout');
  seg('opt-style', 'style');
  seg('opt-rar', 'rar');
  seg('opt-speed', 'speed', Number);
  seg('opt-reduced', 'reduced', v => v === 'on');
  seg('opt-sound', 'sound');
  $('vol').oninput = e => { opt.vol = e.target.value / 100; if (master) master.gain.value = opt.vol; };

  // ---------------------------------------------------------------- stage
  const scr = $('scr');
  let SCALE = 1;
  function fit() { SCALE = $('stage').clientWidth / 1280; scr.style.transform = `scale(${SCALE})`; }
  addEventListener('resize', fit);
  fit();

  // ---------------------------------------------------------------- sound
  let ctx, master;
  function ac() {
    if (!ctx) {
      ctx = new (window.AudioContext || window.webkitAudioContext)();
      master = ctx.createGain();
      master.gain.value = opt.vol;
      master.connect(ctx.destination);
    }
    if (ctx.state === 'suspended') ctx.resume();
    return ctx;
  }
  addEventListener('pointerdown', () => ac());
  const logs = [];
  function log(s) { logs.push(s); if (logs.length > 9) logs.shift(); $('log').innerHTML = '♪ ' + logs.join(' <b>·</b> '); }
  const quiet = () => opt.sound !== 'on' || FROZEN;
  function file(name, gain = 1, rate = 1) {
    if (FROZEN) return;
    log(name);
    if (quiet()) return;
    const a = new Audio(SND + name);
    a.preservesPitch = false;
    a.playbackRate = rate;
    a.volume = Math.max(0, Math.min(1, opt.vol * gain));
    a.play().catch(() => {});
  }
  // A reel tick: a short square blip, lower as the reel slows.
  let lastTick = 0;
  function tick(speed) {
    if (quiet() || !ctx) return;
    const now = performance.now();
    if (now - lastTick < 28) return;
    lastTick = now;
    const t = ctx.currentTime, o = ctx.createOscillator(), g = ctx.createGain();
    o.type = 'square';
    o.frequency.value = 420 + Math.min(1, speed * 60) * 700;
    g.gain.setValueAtTime(.05, t);
    g.gain.exponentialRampToValueAtTime(.0001, t + .03);
    o.connect(g).connect(master);
    o.start(t);
    o.stop(t + .035);
  }

  // ---------------------------------------------------------------- clock
  // Game time: real time × speed, so Fast 4× speeds up spins already under way.
  let G = 0, last = performance.now(), FROZEN = false;
  const freezeAt = Q.has('freeze') ? +Q.get('freeze') : null;

  // ---------------------------------------------------------------- easing
  const outCubic = t => 1 - (1 - t) ** 3;
  const inOut = t => (t < .5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2);
  // Where reel `s` stands at game time `g`, in cards along its sequence, and
  // whether it has landed. Styles B and C overshoot, then settle back.
  function position(s, g) {
    const e = g - s.t0, W = s.win;
    if (e <= 0) return [0, false];
    if (opt.style === 'A' || opt.style === 'D') {
      const target = W + s.bias;
      if (e < s.dur) return [target * outCubic(e / s.dur), false];
      const u = Math.min(1, (e - s.dur) / 280);
      return [W + s.bias * (1 - inOut(u)), true];
    }
    const over = opt.style === 'B' ? .32 : .14, main = s.dur * .86;
    if (e < main) return [(W + over) * outCubic(e / main), false];
    const u = Math.min(1, (e - main) / (s.dur - main));
    return [W + over * (1 - u) * Math.cos(u * Math.PI * 1.5), e >= s.dur];
  }

  // ---------------------------------------------------------------- slots
  let slots = [], wallet = 1120;
  const grid = $('grid'), rw = $('rw');
  function rarity() {
    if (opt.rar !== 'mixed') return opt.rar;
    const r = rnd();
    return r < .07 ? 'ultra' : r < .2 ? 'super' : r < .45 ? 'rare' : 'common';
  }
  function layoutKey() { return opt.count <= 2 ? opt.count : opt.layout === 'row' ? 'row' + opt.count : 'grid'; }

  function build() {
    RUN++;
    $('layer').innerHTML = '';
    rw.classList.remove('shake');
    const L = LAYOUTS[layoutKey()];
    const ch = Math.round(L.cw * 204 / 140), wh = opt.style === 'B' ? L.whB : L.wh;
    scr.className = `scr theme-cyberse st-${kind()}${opt.style === 'C2' ? ' st-C2' : ''}${L.sm ? ' sm' : ''}`;
    grid.style.gap = L.gap || '0 40px';
    grid.style.setProperty('--cw', L.cw + 'px');
    grid.style.setProperty('--ch', ch + 'px');
    grid.style.setProperty('--ww', L.ww + 'px');
    grid.style.setProperty('--wh', wh + 'px');
    grid.innerHTML = '';
    slots = [];
    for (let i = 0; i < opt.count; i++) {
      const el = document.createElement('div');
      el.className = 'rs';
      el.innerHTML = `<div class="win">${chrome()}<div class="lane"></div><div class="hit"></div><span class="tap">TAP TO SPIN</span></div>
        <div class="meta"><span class="nm wait">Not spun</span><span class="rt"></span><button class="rr" disabled title="Reroll this card">⟳ <i class="coin"></i>${PRICE}</button></div>`;
      grid.appendChild(el);
      // `win`: the prize's place in `seq`; `winEl`: the slot's window.
      const s = { i, el, winEl: el.querySelector('.win'), lane: el.querySelector('.lane'), hit: el.querySelector('.hit'),
        cw: L.cw, ch, ww: L.ww, wh, seq: ['back'], cards: [], win: 0, t0: Infinity, dur: 1, bias: 0, state: 'idle', shown: -1 };
      s.winEl.onclick = () => spin(s);
      el.querySelector('.rr').onclick = () => reroll(s);
      lay(s);
      render(s, 0);
      slots.push(s);
    }
    controls();
  }

  // Per-style furniture inside a slot window.
  function chrome() {
    switch (kind()) {
      case 'A': return '<i class="ptr t"></i><i class="ptr b"></i>';
      case 'B': return '<i class="pay"></i><span class="bulbs l"><i></i><i></i><i></i><i></i><i></i><i></i></span><span class="bulbs r"><i></i><i></i><i></i><i></i><i></i><i></i></span>';
      case 'C': return '<i class="grid-lines"></i><i class="floor"></i><i class="brk2"></i>';
      case 'D': return '<div class="pile"><i style="transform:translate(4px,4px) rotate(3deg)"></i><i style="transform:translate(2px,2px) rotate(-2deg)"></i><i></i></div><span class="counter"></span>';
    }
    return '';
  }

  // The reel's cards: a card back, a fresh random run of the opponent's other
  // cards (never the same card twice in a row, never the prize), the prize,
  // then two more to show past it.
  function sequence(prize) {
    const others = POOL.filter(x => x !== prize), seq = ['back'];
    const n = opt.style === 'D' ? 11 : 14;
    for (let k = 0; k < n; k++) { let c = pick(others); if (c === seq[seq.length - 1]) c = pick(others); seq.push(c); }
    const W = seq.length;
    seq.push(prize);
    for (let k = 0; k < 2; k++) { let c = pick(others); if (c === seq[seq.length - 1]) c = pick(others); seq.push(c); }
    return [seq, W];
  }

  function lay(s) {
    s.lane.innerHTML = '';
    s.cards = s.seq.map((id, k) => {
      const d = document.createElement('div');
      d.className = 'cd';
      // Style D: the prize comes off the stack face down, and turns over.
      d.innerHTML = `<img alt="" src="${src(opt.style === 'D' && k === s.win && s.state !== 'done' && s.seq.length > 1 ? 'back' : id)}">`;
      s.lane.appendChild(d);
      return d;
    });
  }

  // Draws reel `s` standing at `p` cards along, moving `v` cards per ms.
  function render(s, p, v = 0) {
    const { cw, ch, ww, wh } = s, cx = (ww - cw) / 2, cy = (wh - ch) / 2;
    const blur = opt.reduced ? 0 : Math.min(3.5, v * 140);
    s.cards.forEach((c, k) => {
      const d = k - p;
      let t = '', o = 1, f = '', z = 0, show = true;
      switch (kind()) {
        case 'A': {
          const step = cw + 6;
          show = Math.abs(d) * step < ww / 2 + cw;
          t = `translate(${cx + d * step}px, ${cy}px)`;
          f = blur > .3 ? `blur(${blur}px)` : '';
          break;
        }
        case 'B': {
          const step = ch + 8;
          show = Math.abs(d) * step < wh / 2 + ch;
          t = `translate(${cx}px, ${cy + d * step}px)`;
          f = blur > .3 ? `blur(${blur * 1.2}px) brightness(${1 + blur * .08})` : '';
          break;
        }
        case 'C': {
          // Wide enough that neighbours sit side by side (chord ≈ 1.1 cards).
          const a = 30, R = cw * 2.1;
          show = Math.abs(d) < 3.4;
          if (opt.style === 'C2') {
            // 2.5D: each card a flat image, narrowed by cos(angle) and shrunk
            // by its depth, placed at the ring's projected x. No skew.
            const th = -d * a * Math.PI / 180, P = cw * 6, depth = R * (Math.cos(th) - 1);
            const k = P / (P - depth), sx = Math.max(0, Math.cos(th)) * k;
            t = `translate(${cx + Math.sin(-th) * R * k * -1}px, ${cy}px) scale(${sx}, ${k})`;
          } else t = `translate(${cx}px, ${cy}px) translateZ(${-R}px) rotateY(${-d * a}deg) translateZ(${R}px)`;
          o = Math.max(0, 1 - Math.abs(d) * .26);
          f = `brightness(${1 - Math.min(.6, Math.abs(d) * .22)})${blur > .5 ? ` blur(${blur * .6}px)` : ''}`;
          z = 100 - Math.round(Math.abs(d) * 10);
          break;
        }
        case 'D': {
          // The top card (floor p) flicks off to one side as p moves past it;
          // the one under it waits in the middle. Nothing else shows.
          const top = Math.floor(p + 1e-6), u = p - top;
          if (k === top) {
            const dir = k % 2 ? 1 : -1, tilt = ((k * 37) % 11) - 5;
            t = `translate(${cx + dir * u * ww * .62}px, ${cy - Math.sin(u * Math.PI) * ch * .12}px) rotate(${dir * u * 28 + tilt * u}deg)`;
            o = 1 - Math.max(0, u - .55) * 2.2;
            z = 3;
          } else if (k === top + 1) {
            t = `translate(${cx}px, ${cy}px)`;
            z = 2;
          } else show = false;
          if (s.state === 'idle' && k === 0) { show = true; t = `translate(${cx}px, ${cy}px)`; }
          break;
        }
      }
      c.style.display = show ? '' : 'none';
      if (!show) return;
      c.style.transform = t;
      c.style.opacity = o;
      c.style.filter = f;
      c.style.zIndex = z;
    });
    if (opt.style === 'D') {
      const left = Math.max(0, s.win - Math.floor(p));
      const cnt = s.el.querySelector('.counter');
      if (cnt) cnt.textContent = left ? `${left} LEFT` : '';
    }
  }

  // ---------------------------------------------------------------- spin
  let RUN = 0;
  function spin(s, g = G, stagger = 0) {
    if (s.state === 'spinning' || s.state === 'done') return;
    s.rarity = rarity();
    s.prize = pick(BY_RARITY[s.rarity]);
    [s.seq, s.win] = sequence(s.prize);
    s.bias = opt.style === 'A' || opt.style === 'D' ? (rnd() * 2 - 1) * .2 : 0;
    s.state = 'spinning';
    s.el.className = 'rs spinning';
    s.hit.innerHTML = '';
    s.winEl.querySelector('.rays')?.remove();
    s.el.querySelector('.nm').textContent = 'Revealing…';
    s.el.querySelector('.nm').className = 'nm wait';
    lay(s);
    // Upstream: 3.2 s, plus 80 ms per slot further along. The slot machine
    // stops its reels one by one, left to right.
    const base = opt.reduced ? 180 : opt.style === 'D' ? 2600 : 3200;
    const per = opt.reduced ? 0 : opt.style === 'B' ? 350 : 80;
    s.dur = base + (stagger || s.i) * per;
    s.t0 = g;
    s.shown = 0;
    controls();
  }
  function spinAll() {
    ac();
    const idle = slots.filter(s => s.state === 'idle');
    if (!idle.length) return;
    file('cyber_whoosh.mp3', .7);
    idle.forEach((s, n) => spin(s, G, n));
  }
  function reroll(s) {
    if (s.state !== 'done' || wallet < PRICE) return;
    wallet -= PRICE;
    $('wallet').textContent = wallet.toLocaleString();
    const w = $('wallet').parentElement;
    w.classList.remove('paid'); void w.offsetWidth; w.classList.add('paid');
    file('coinflip.wav', .8);
    s.state = 'idle';
    spin(s, G, 0);
  }

  function controls() {
    const idle = slots.filter(s => s.state === 'idle').length, busy = slots.some(s => s.state === 'spinning');
    $('spin-all').disabled = !idle;
    $('continue').disabled = idle > 0 || busy;
    slots.forEach(s => { s.el.querySelector('.rr').disabled = s.state !== 'done' || wallet < PRICE; });
    $('hint').textContent = busy ? 'Revealing…' : idle ? (idle === slots.length ? 'Tap a card to spin' : `${idle} left to spin`) : 'All cards added to your trunk';
  }

  // ---------------------------------------------------------------- landing
  function land(s) {
    s.state = 'done';
    const r = s.rarity, card = s.cards[s.win];
    s.el.className = `rs done l-${r}`;
    s.el.style.setProperty('--rc', RCOL[r]);
    const nm = s.el.querySelector('.nm');
    nm.textContent = NAMES[s.prize];
    nm.className = 'nm';
    nm.title = NAMES[s.prize];
    const rt = s.el.querySelector('.rt');
    rt.textContent = scr.classList.contains('sm') ? SHORT[r] : LABEL[r];
    rt.title = LABEL[r];
    rt.className = 'rt rt-' + r;
    controls();
    const fx = () => effects(s, r, card);
    if (opt.style === 'B') file('carddrop.wav', .8);
    if (opt.style === 'D') {
      // Squash flip: narrow to nothing, swap to the face, widen again.
      const img = card.querySelector('img');
      const half = opt.reduced ? 60 : 170;
      file('flip.wav', .9);
      if (FROZEN) { img.src = src(s.prize); fx(); return; }
      card.animate([{ scale: '1 1' }, { scale: '0 1' }], { duration: half, easing: 'ease-in', fill: 'forwards' }).finished.then(() => {
        img.src = src(s.prize);
        return card.animate([{ scale: '0 1' }, { scale: '1 1' }], { duration: half, easing: 'ease-out', fill: 'forwards' }).finished;
      }).then(fx);
      return;
    }
    fx();
  }

  function effects(s, r, card) {
    const run = RUN;
    if (!FROZEN) card.classList.add('pop');
    const add = (cls, html = '') => { const d = document.createElement('div'); d.className = cls; d.innerHTML = html; s.hit.appendChild(d); return d; };
    add('glowbox');
    file({ common: 'cardpick.wav', rare: 'pack_rare.wav', super: 'pack_super.wav', ultra: 'pack_ultra.wav' }[r], r === 'common' ? .6 : .9);
    if (r === 'rare') {
      const tr = add('trace');
      tr.style.inset = '-5px';
      if (FROZEN || opt.reduced) tr.classList.add('rest');
      else tr.animate([{ '--a': '0deg' }, { '--a': '720deg' }], { duration: 1100, easing: 'ease-in-out' }).finished.then(() => tr.classList.add('rest'));
      if (!opt.reduced && !FROZEN) {
        const w = add('', '<div class="scan"></div>');
        Object.assign(w.style, { inset: 0, overflow: 'hidden', borderRadius: '3px' });
        w.firstChild.animate([{ top: '-25%' }, { top: '110%' }], { duration: 700, easing: 'ease-in', fill: 'forwards' });
      }
    }
    if (r === 'super') {
      add('ovl holo', '<i></i>').style.cssText = 'left:0;top:0;width:100%;height:100%';
      if (!opt.reduced && !FROZEN) {
        const ring = add('ring');
        ring.animate([{ transform: 'scale(.4)', opacity: 1 }, { transform: `scale(${s.cw / 50})`, opacity: 0 }], { duration: 700, easing: 'ease-out', fill: 'forwards' });
      }
    }
    if (r === 'ultra') {
      add('ovl gold', '<i></i>').style.cssText = 'left:0;top:0;width:100%;height:100%';
      if (opt.reduced) return;
      const rays = document.createElement('div');
      rays.className = 'rays spinny';
      const big = Math.max(s.ww, s.wh) * 1.3;
      Object.assign(rays.style, { width: big + 'px', height: big + 'px', margin: `${-big / 2}px`, left: '50%', top: '50%', position: 'absolute', zIndex: 0 });
      s.winEl.insertBefore(rays, s.lane);
      if (!FROZEN) {
        rays.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 400, fill: 'forwards' });
        ultraScreen(s, run);
      }
    }
  }

  // The whole screen answers an Ultra Rare: flash, shake, gold beams, sparks
  // and a banner.
  let lastUltra = 0;
  function ultraScreen(s, run) {
    if (performance.now() - lastUltra < 900) return;
    lastUltra = performance.now();
    const layer = $('layer');
    const fl = document.createElement('div');
    fl.className = 'flashw';
    layer.appendChild(fl);
    fl.animate([{ opacity: .85 }, { opacity: 0 }], { duration: 450, fill: 'forwards' }).finished.then(() => fl.remove());
    rw.classList.remove('shake'); void rw.offsetWidth; rw.classList.add('shake');
    const r = s.winEl.getBoundingClientRect(), sr = scr.getBoundingClientRect();
    const x = (r.left + r.width / 2 - sr.left) / SCALE, y = (r.top + r.height / 2 - sr.top) / SCALE;
    [-28, -9, 9, 28].forEach((a, n) => {
      const b = document.createElement('div');
      b.className = 'beam';
      b.style.left = x + 'px';
      b.style.transformOrigin = `50% ${y + 160}px`;
      layer.appendChild(b);
      b.animate([{ transform: `rotate(${a}deg) scaleX(.2)`, opacity: 0 }, { transform: `rotate(${a * .6}deg) scaleX(1)`, opacity: 1, offset: .25 }, { transform: `rotate(${-a * .4}deg) scaleX(.6)`, opacity: 0 }],
        { duration: 1800 + n * 120, easing: 'ease-out', fill: 'forwards' }).finished.then(() => b.remove());
    });
    for (let n = 0; n < 34; n++) {
      const p = document.createElement('i');
      p.className = 'spark';
      p.style.left = x + 'px';
      p.style.top = y + 'px';
      layer.appendChild(p);
      const a = Math.random() * Math.PI * 2, d = 120 + Math.random() * 260;
      p.animate([{ transform: 'translate(0,0) rotate(0)', opacity: 1 },
        { transform: `translate(${Math.cos(a) * d}px, ${Math.sin(a) * d + 160}px) rotate(${Math.random() * 720}deg)`, opacity: 0 }],
      { duration: 900 + Math.random() * 700, easing: 'cubic-bezier(.2,.7,.4,1)', fill: 'forwards' }).finished.then(() => p.remove());
    }
    const ban = document.createElement('div');
    ban.className = 'ultra-banner';
    ban.textContent = 'Ultra Rare';
    layer.appendChild(ban);
    ban.animate([{ opacity: 0, transform: 'scale(1.6)', letterSpacing: '.5em' }, { opacity: 1, transform: 'scale(1)', letterSpacing: '.14em', offset: .18 },
      { opacity: 1, offset: .75 }, { opacity: 0, transform: 'scale(.96)' }], { duration: 1700, easing: 'ease-out', fill: 'forwards' }).finished.then(() => ban.remove());
  }

  // ---------------------------------------------------------------- loop
  function frame(now) {
    const dt = Math.min(64, now - last);
    last = now;
    if (!FROZEN) G += dt * opt.speed;
    step(G, dt * opt.speed);
    requestAnimationFrame(frame);
  }
  function step(g, dg = 16) {
    for (const s of slots) {
      if (s.state !== 'spinning') continue;
      const [p, done] = position(s, g), [p0] = position(s, g - Math.max(1, dg));
      const v = Math.abs(p - p0) / Math.max(1, dg);
      render(s, p, v);
      const at = Math.floor(p + .5);
      if (at !== s.shown) { s.shown = at; tick(v); }
      if (done) { render(s, p, 0); land(s); }
    }
  }

  // ---------------------------------------------------------------- buttons
  $('spin-all').onclick = spinAll;
  $('spin-all-lab').onclick = spinAll;
  $('reset').onclick = () => { wallet = 1120; $('wallet').textContent = '1,120'; build(); };
  $('skip').onclick = () => { for (const s of slots) if (s.state === 'spinning') s.t0 = G - s.dur - 1000; };
  $('continue').onclick = () => { file('cyber_select.mp3', .8); log('→ Continue: on to the shop'); };

  build();
  if (freezeAt !== null) {
    FROZEN = true;
    slots.forEach((s, n) => spin(s, 0, n));
    G = freezeAt;
    step(G, 16);
  }
  requestAnimationFrame(frame);
  // Ready for screenshots once the fonts and card images are in.
  Promise.all([document.fonts.ready, ...[...document.images].map(i => i.decode?.().catch(() => {}))])
    .then(() => setTimeout(() => document.documentElement.setAttribute('data-ready', ''), 150));
})();
