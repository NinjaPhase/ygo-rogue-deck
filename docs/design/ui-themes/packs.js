// Pack opening lab: deals a pack, flips each card with a sound, plays a
// rarity effect (variant A or B) and, for the ace cards, a signature popup.
// Sounds: the game's files in assets/sound/ plus Web Audio placeholder stingers.
(function () {
  const $ = id => document.getElementById(id);
  const SND = '../../../assets/sound/';
  const cardSrc = id => (id === 'back' ? `${window.TEX}/cover.png` : `${window.IMG}/cards/${id}.png`);

  // Legend of Blue Eyes White Dragon, by rarity (cards/cards.db set_cards).
  const POOL = {
    common: [76184692, 32274490, 89091579, 40374923, 90357090, 9159938, 77827521, 90963488, 32864, 34460851, 36121917, 53293545, 53375573, 2863439],
    short_print: [61854111, 46009906, 15052462, 91595718],
    rare: [37421579, 17881964, 1641882, 85639257, 66788016, 13039848],
    super: [45231177, 91152256, 53129443, 12580477, 15025844, 28279543],
    ultra: [89631139, 36996508, 6368038, 74677422, 83764718, 33396948],
    secret: [39111158, 66889139],
  };
  const LABEL = { common: 'Common', short_print: 'Short Print', rare: 'Rare', super: 'Super Rare', ultra: 'Ultra Rare', secret: 'Secret Rare' };
  const COLOR = { common: '#bfbfbf', short_print: '#e6e6e6', rare: '#60a5fa', super: '#a78bfa', ultra: '#facc15', secret: '#f472b6' };
  const DM = { kind: 'dm', name: 'Dark Magician', atk: 2500, def: 2100, color: '#c084fc', kick: 'Signature pull · Spellcaster', tag: 'The ultimate wizard in terms of attack and defense.' };
  const ACES = {
    89631139: { kind: 'bewd', name: 'Blue-Eyes White Dragon', atk: 3000, def: 2500, color: '#9fdcff', kick: 'Signature pull · Dragon', tag: 'This legendary dragon is a powerful engine of destruction.' },
    74677422: { kind: 'rebd', name: 'Red-Eyes Black Dragon', atk: 2400, def: 2000, color: '#ff4a4a', kick: 'Signature pull · Dragon', tag: 'A ferocious dragon with a deadly attack.' },
    46986414: DM,
    36996508: DM,
    33396948: { kind: 'exodia', name: 'Exodia the Forbidden One', atk: 1000, def: 1000, color: '#ffd34d', kick: 'Signature pull · Forbidden One', tag: 'Sealed away, waiting for all five pieces.' },
  };

  const opt = { flip: '3d', intro: 'on', speed: 1, sound: 'on', vol: 0.7 };
  let RUN = 0;
  let skipping = false;
  let dismiss = null;
  class Stop extends Error {}
  const check = run => { if (run !== RUN) throw new Stop(); };
  const ms = t => (skipping ? 0 : t / opt.speed);
  const sleep = (t, run) => new Promise(r => setTimeout(r, ms(t))).then(() => check(run));
  const anim = (el, frames, t, o = {}) => el.animate(frames, { duration: ms(t), easing: 'ease', fill: 'forwards', ...o }).finished.catch(() => {});
  const add = (parent, cls, html = '', tag = 'div') => {
    let d;
    if (tag === 'svg') {
      // Parsed as SVG (createElement('svg') would make an HTML element).
      const w = document.createElement('div');
      w.innerHTML = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 800" width="1280" height="800">${html}</svg>`;
      d = w.firstChild;
      if (cls) d.setAttribute('class', cls);
    } else {
      d = document.createElement(tag);
      d.className = cls;
      d.innerHTML = html;
    }
    parent.appendChild(d);
    return d;
  };
  const pick = a => a[(Math.random() * a.length) | 0];
  const shuffle = a => a.map(v => [Math.random(), v]).sort((x, y) => x[0] - y[0]).map(v => v[1]);

  // ---------------------------------------------------------------- stage
  const scr = $('scr');
  let SCALE = 1;
  function fit() { SCALE = $('stage').clientWidth / 1280; scr.style.transform = `scale(${SCALE})`; }
  addEventListener('resize', fit);
  fit();
  function rectOf(el) {
    const r = el.getBoundingClientRect(), s = scr.getBoundingClientRect();
    return { x: (r.left - s.left) / SCALE, y: (r.top - s.top) / SCALE, w: r.width / SCALE, h: r.height / SCALE };
  }
  const centre = el => { const r = rectOf(el); return [r.x + r.w / 2, r.y + r.h / 2, r]; };

  // ---------------------------------------------------------------- sound
  let ctx, master, noiseBuf;
  // Rendering a stinger to a file (`exportStinger`): no files, no log.
  let offline = false;
  function ac() {
    if (!ctx) {
      ctx = new (window.AudioContext || window.webkitAudioContext)();
      master = ctx.createGain();
      master.gain.value = opt.vol;
      master.connect(ctx.destination);
    }
    if (ctx.state === 'suspended' && !offline) ctx.resume();
    return ctx;
  }
  addEventListener('pointerdown', () => ac());
  const logs = [];
  window.SOUND_LOG = [];
  function log(s) {
    window.SOUND_LOG.push(s);
    logs.push(s);
    if (logs.length > 9) logs.shift();
    $('log').innerHTML = '♪ ' + logs.join(' <b>·</b> ');
  }
  const audible = () => opt.sound === 'on' && !skipping;
  // Long sounds (the thunder tails) playing now, faded out when a popup closes.
  const ringing = new Set();
  // `name` is in the game's assets/sound/, or a path from here (sounds/...).
  // `from`: start this many seconds in.
  function file(name, rate = 1, gain = 1, from = 0) {
    if (skipping || offline) return null;
    log(rate === 1 ? name.replace(/^sounds\//, '') : `${name} ×${rate.toFixed(2)}`);
    if (!audible()) return null;
    const a = new Audio(name.includes('/') ? name : SND + name);
    a.preservesPitch = false;
    a.playbackRate = rate;
    a.volume = Math.max(0, Math.min(1, opt.vol * gain));
    if (from) a.currentTime = from;
    a.play().catch(() => {});
    ringing.add(a);
    a.onended = () => ringing.delete(a);
    return a;
  }
  function fadeOut(secs = 0.5) {
    for (const a of ringing) {
      const v0 = a.volume, t0 = performance.now();
      const step = now => {
        const k = (now - t0) / (secs * 1000);
        if (k >= 1) { a.pause(); ringing.delete(a); return; }
        a.volume = v0 * (1 - k);
        requestAnimationFrame(step);
      };
      requestAnimationFrame(step);
    }
  }
  function env(g, t0, attack, peak, decay) {
    g.gain.setValueAtTime(0.0001, t0);
    g.gain.exponentialRampToValueAtTime(peak, t0 + attack);
    g.gain.exponentialRampToValueAtTime(0.0001, t0 + attack + decay);
  }
  function tone(f, at, dur, { type = 'sine', gain = 0.2, attack = 0.005, to, out } = {}) {
    const c = ac(), t0 = c.currentTime + at;
    const o = c.createOscillator(), g = c.createGain();
    o.type = type;
    o.frequency.setValueAtTime(f, t0);
    if (to) o.frequency.exponentialRampToValueAtTime(to, t0 + attack + dur);
    env(g, t0, attack, gain, dur);
    o.connect(g).connect(out || master);
    o.start(t0);
    o.stop(t0 + attack + dur + 0.05);
  }
  function noise(at, dur, { type = 'bandpass', f = 1000, to, q = 1, gain = 0.2, attack = 0.01, swell = false } = {}) {
    const c = ac(), t0 = c.currentTime + at;
    if (!noiseBuf) {
      noiseBuf = c.createBuffer(1, c.sampleRate * 2, c.sampleRate);
      const d = noiseBuf.getChannelData(0);
      for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    }
    const s = c.createBufferSource();
    s.buffer = noiseBuf;
    s.loop = true;
    const fl = c.createBiquadFilter();
    fl.type = type;
    fl.frequency.setValueAtTime(f, t0);
    if (to) fl.frequency.exponentialRampToValueAtTime(to, t0 + dur);
    fl.Q.value = q;
    const g = c.createGain();
    if (swell) {
      g.gain.setValueAtTime(0.0001, t0);
      g.gain.exponentialRampToValueAtTime(gain, t0 + dur);
      g.gain.setValueAtTime(0.0001, t0 + dur + 0.01);
    } else env(g, t0, attack, gain, dur);
    s.connect(fl).connect(g).connect(master);
    s.start(t0);
    s.stop(t0 + attack + dur + 0.1);
  }
  // A gain with a tremolo, for shimmering pads.
  function tremolo(rate, depth, secs) {
    const c = ac(), g = c.createGain(), l = c.createOscillator(), lg = c.createGain();
    g.gain.value = 1 - depth;
    l.frequency.value = rate;
    lg.gain.value = depth;
    l.connect(lg).connect(g.gain);
    g.connect(master);
    l.start();
    l.stop(c.currentTime + secs);
    return g;
  }
  function clank(at) {
    const c = ac(), t0 = c.currentTime + at;
    const car = c.createOscillator(), mod = c.createOscillator(), mg = c.createGain(), g = c.createGain();
    car.frequency.value = 620;
    mod.frequency.value = 1530;
    mg.gain.value = 900;
    mod.connect(mg).connect(car.frequency);
    env(g, t0, 0.002, 0.22, 0.4);
    car.connect(g).connect(master);
    car.start(t0); mod.start(t0); car.stop(t0 + 0.5); mod.stop(t0 + 0.5);
    noise(at, 0.08, { type: 'highpass', f: 3000, gain: 0.15, attack: 0.001 });
  }
  const boom = at => { tone(62, at, 1, { gain: 0.7, to: 30 }); noise(at, 0.6, { type: 'lowpass', f: 320, gain: 0.35 }); };

  let flips = 0;
  const SFX = {
    flip: () => file(flips++ % 2 ? 'flip2.wav' : 'flip.wav', 0.94 + Math.random() * 0.12, 0.9),
    deal: () => file('cardpick.wav', 1 + Math.random() * 0.1, 0.35),
    tear: () => file('cyber_whoosh.mp3', 1, 0.8),
    sp() { log('synth: tick'); if (!audible()) return; tone(2600, 0, 0.08, { gain: 0.12 }); tone(3900, 0.03, 0.06, { gain: 0.06 }); },
    rare() {
      log('synth: glass chime'); if (!audible()) return;
      tone(1318.5, 0, 0.7, { type: 'triangle', gain: 0.18 }); tone(1760, 0.09, 0.9, { type: 'triangle', gain: 0.16 }); tone(3520, 0.09, 0.5, { gain: 0.04 });
    },
    super() {
      log('synth: chime + sparkle'); if (!audible()) return;
      [1046.5, 1318.5, 1568, 2093].forEach((f, i) => tone(f, i * 0.07, 0.8, { type: 'triangle', gain: 0.13 }));
      noise(0, 1.2, { type: 'highpass', f: 6000, gain: 0.06, attack: 0.2 });
    },
    rise(sec) {
      log('synth: riser'); if (!audible()) return;
      noise(0, sec, { type: 'bandpass', f: 300, to: 5000, q: 2, gain: 0.25, swell: true });
      tone(110, 0, 0.05, { type: 'sawtooth', gain: 0.05, attack: sec, to: 440 });
    },
    segTick(i) { if (audible()) tone(600 + i * 90, 0, 0.05, { type: 'square', gain: 0.05 }); },
    ultraHit() {
      file('reveal.wav', 1, 0.9);
      log('synth: bell'); if (!audible()) return;
      [[880, 0.22], [880 * 2.76, 0.1], [880 * 5.4, 0.05], [440, 0.12]].forEach(([f, g]) => tone(f, 0, 1.8, { gain: g }));
      noise(0, 0.4, { type: 'highpass', f: 4000, gain: 0.12 });
    },
    swell(sec) {
      log('synth: reverse swell'); if (!audible()) return;
      noise(0, sec, { type: 'lowpass', f: 200, to: 8000, gain: 0.3, swell: true });
      [220, 277, 330].forEach(f => tone(f, 0, 0.05, { type: 'sawtooth', gain: 0.04, attack: sec }));
    },
    secretHit() {
      log('synth: boom + arpeggio'); if (!audible()) return;
      boom(0);
      [2093, 2637, 3136, 4186, 5274].forEach((f, i) => tone(f, 0.15 + i * 0.06, 0.6, { type: 'triangle', gain: 0.08 }));
    },
    // Blue-Eyes: the clap (its hit is 0.5 s in, so start there) lands on the
    // flash, the dry thunder rolls underneath, the loud thunder comes with
    // the second big strike (see `bigStrike`).
    bewd() {
      file('sounds/u_q2hb2391vb-thunder-clap-521194.mp3', 1, 1, 0.5);
      file('sounds/dragon-studio-dry-thunder-443132.mp3', 1, 0.55);
      file('specialsummon.wav', 0.9, 0.7);
      log('synth: roar'); if (!audible()) return;
      tone(180, 0.55, 1.4, { type: 'sawtooth', gain: 0.08, attack: 0.25, to: 55 });
      noise(0.5, 1.4, { type: 'bandpass', f: 500, to: 200, q: 3, gain: 0.12, attack: 0.2 });
    },
    // Peaks about 0.3 s in.
    loudThunder: () => file('sounds/universfield-loud-thunder-192165.mp3', 1, 0.8),
    rebd() {
      file('summon.wav', 0.85, 0.9);
      log('synth: fire + growl'); if (!audible()) return;
      noise(0, 1.8, { type: 'bandpass', f: 300, to: 1500, q: 1.5, gain: 0.3, attack: 0.4 });
      const g = tremolo(28, 0.6, 2.2);
      tone(92, 0.3, 1.6, { type: 'sawtooth', gain: 0.14, attack: 0.3, to: 60, out: g });
    },
    dm() {
      file('activate.wav', 1, 0.9);
      log('synth: arcane shimmer'); if (!audible()) return;
      const g = tremolo(7, 0.45, 3);
      [660, 663, 990, 1320, 1980].forEach((f, i) => tone(f, i * 0.05, 2.2, { gain: 0.07, attack: 0.4, out: g }));
    },
    exodiaPad() {
      log('synth: chains + pad'); if (!audible()) return;
      [55, 82.5, 110].forEach(f => tone(f, 0, 3, { type: 'triangle', gain: 0.1, attack: 0.6 }));
    },
    clank(at = 0) { if (audible()) clank(at); },
    boom() { log('synth: boom'); if (audible()) boom(0); },
  };

  // ---------------------------------------------------------------- particles
  const fx = $('fx'), g2 = fx.getContext('2d');
  let parts = [];
  const hooks = new Set();
  let last = performance.now();
  function loop(now) {
    const dt = Math.min(0.05, (now - last) / 1000) * opt.speed;
    last = now;
    g2.clearRect(0, 0, 1280, 800);
    g2.globalCompositeOperation = 'lighter';
    for (const h of [...hooks]) h(dt);
    parts = parts.filter(p => (p.age += dt) < p.life);
    for (const p of parts) {
      p.vy += p.g * dt;
      const k = Math.pow(p.drag, dt * 60);
      p.vx *= k; p.vy *= k;
      p.x += p.vx * dt; p.y += p.vy * dt;
      const left = 1 - p.age / p.life, s = p.s * (p.shrink ? 0.4 + 0.6 * left : 1);
      g2.globalAlpha = Math.max(0, left * p.a);
      g2.fillStyle = p.c;
      if (p.shape === 'star') {
        g2.fillRect(p.x - s * 3, p.y - 0.7, s * 6, 1.4);
        g2.fillRect(p.x - 0.7, p.y - s * 3, 1.4, s * 6);
        g2.beginPath(); g2.arc(p.x, p.y, s * 0.6, 0, 7); g2.fill();
      } else if (p.shape === 'shard') {
        g2.save(); g2.translate(p.x, p.y); g2.rotate(p.age * 8 + p.s); g2.fillRect(-s, -s / 3, s * 2, s * 0.66); g2.restore();
      } else {
        g2.beginPath(); g2.arc(p.x, p.y, s, 0, 7); g2.fill();
      }
    }
    g2.globalAlpha = 1;
    g2.globalCompositeOperation = 'source-over';
    requestAnimationFrame(loop);
  }
  requestAnimationFrame(loop);
  function burst(x, y, n, { speed = 200, spread = Math.PI * 2, dir = 0, life = 1, size = 2, color = '#fff', g = 0, drag = 1, shape = 'dot', a = 1, jx = 0, jy = 0, shrink = true } = {}) {
    if (skipping) return;
    for (let i = 0; i < n; i++) {
      const ang = dir + (Math.random() - 0.5) * spread, sp = speed * (0.3 + Math.random() * 0.7);
      parts.push({
        x: x + (Math.random() - 0.5) * jx, y: y + (Math.random() - 0.5) * jy,
        vx: Math.cos(ang) * sp, vy: Math.sin(ang) * sp,
        life: life * (0.6 + Math.random() * 0.4), age: 0, s: size * (0.5 + Math.random()),
        c: Array.isArray(color) ? color[i % color.length] : color, g, drag, shape, a, shrink,
      });
    }
  }
  // Run `fn(dt)` every frame until the returned stop is called.
  const during = fn => { hooks.add(fn); return () => hooks.delete(fn); };

  // ---------------------------------------------------------------- cards
  const BADGE = { short_print: 'SP', rare: 'R', super: 'SR', ultra: 'UR', secret: 'ScR' };
  function cardEl(c, big) {
    const d = document.createElement('div');
    d.className = `pc rr-${c.r}${big ? ' pk-big' : ''}`;
    d.innerHTML = `<div class="flip"><img class="back" src="${cardSrc('back')}" alt=""><img class="face" src="${cardSrc(c.id)}" alt=""></div><div class="fxl"></div>`;
    return d;
  }
  const flipOf = el => el.querySelector('.flip');

  async function flip(el, t, run) {
    const f = flipOf(el);
    SFX.flip();
    if (opt.flip === '3d') {
      await anim(f, [{ transform: 'rotateY(0deg)' }, { transform: 'rotateY(180deg)' }], t, { easing: 'cubic-bezier(.3,.7,.3,1)' });
      el.classList.add('up');
    } else {
      await anim(f, [{ transform: 'scaleX(1)' }, { transform: 'scaleX(0)' }], t / 2, { easing: 'ease-in' });
      el.classList.add('up');
      const sh = add(f, 'sheen');
      anim(sh, [{ opacity: 1 }, { opacity: 0 }], t / 2 + 120).then(() => sh.remove());
      await anim(f, [{ transform: 'scaleX(0)' }, { transform: 'scaleX(1)' }], t / 2, { easing: 'ease-out' });
    }
    check(run);
  }

  function dims(on, t) {
    for (const d of document.querySelectorAll('.dim')) anim(d, [{ opacity: on ? 0.9 : 0 }], t);
  }
  // Glows go on the card's wrapper: a filter on the turning element would
  // flatten the 3D flip (and show the back after it).
  const glow = (el, color, from, to, t) => anim(el, [{ filter: `drop-shadow(0 0 ${from}px ${color})` }, { filter: `drop-shadow(0 0 ${to}px ${color})` }], t);
  // A jolt: `px` at first, settling to rest.
  function shake(el, px, t, steps = 9) {
    const fr = [];
    for (let i = 0; i < steps; i++) {
      const k = 1 - i / steps, j = () => (Math.random() - 0.5) * 2 * px * k;
      fr.push({ transform: `translate(${j()}px, ${j()}px) rotate(${j() * 0.3}deg)` });
    }
    fr.push({ transform: 'translate(0,0)' });
    return anim(el, fr, t, { fill: 'none', easing: 'linear', composite: 'add' });
  }
  // A steady tremble until the returned stop is called.
  function tremble(el, px, period) {
    const a = el.animate([
      { transform: 'translate(0,0)' }, { transform: `translate(${-px}px, ${px / 2}px) rotate(-.6deg)` },
      { transform: `translate(${px}px, ${-px / 2}px) rotate(.6deg)` }, { transform: `translate(${-px / 2}px, ${-px}px)` }, { transform: 'translate(0,0)' },
    ], { duration: ms(period) || 1, iterations: Infinity, composite: 'add' });
    return () => a.cancel();
  }
  // A foil layer over the card (clipped to `clip`, an inset()), its stripes
  // running on a loop with no seam.
  function foil(el, kind, clip) {
    const o = add(el, `ovl ${kind}`, '<i></i>');
    if (clip) o.style.clipPath = clip;
    anim(o, [{ opacity: 0 }, { opacity: 1 }], 400);
    return o;
  }
  const ART = 'inset(18% 11% 33% 11%)';
  const NAME = 'inset(3.5% 6% 86.5% 6%)';
  function badge(el, r) {
    const b = add(el, `rbadge rb-${r}`, BADGE[r]);
    anim(b, [{ transform: 'scale(0)' }, { transform: 'scale(1.3)', offset: 0.6 }, { transform: 'scale(1)' }], 320);
  }
  function flash(el, color = '#fff', peak = 0.9, t = 450) {
    const d = add(el, 'flash');
    d.style.background = color;
    d.style.borderRadius = '4px';
    anim(d, [{ opacity: peak }, { opacity: 0 }], t).then(() => d.remove());
  }

  // Before the flip: Ultra and Secret build up (the reveal is the payoff).
  async function pre(el, r, run) {
    if (r === 'ultra') {
      const stop = tremble(el, 2, 110);
      glow(el, '#facc15', 0, 26, 1100);
      SFX.rise(1.1 / opt.speed);
      const [x, y, rc] = centre(el);
      const motes = during(() => burst(x, y + rc.h * 0.2, 1, { dir: -Math.PI / 2, spread: 0.6, speed: 90, life: 0.9, size: 1.6, color: '#ffd34d', jx: rc.w, jy: rc.h * 0.6 }));
      try { await sleep(1100, run); } finally { stop(); motes(); }
    } else if (r === 'secret') {
      el.classList.add('lifted');
      dims(true, 500);
      const stop = tremble(el, 3, 90);
      glow(el, '#f472b6', 0, 24, 1400);
      SFX.swell(1.4 / opt.speed);
      try { await sleep(1400, run); } finally { stop(); }
    }
  }

  // After the flip: each rarity's reaction, growing with the rarity.
  async function post(el, r, run) {
    const layer = el.querySelector('.fxl');
    const [x, y, rc] = centre(el);
    if (r !== 'common') badge(el, r);
    if (r === 'short_print') {
      SFX.sp();
      const gl = add(layer, 'glint');
      await anim(gl, [{ left: '-60%' }, { left: '140%' }], 550, { easing: 'ease-in-out' });
      gl.remove();
    } else if (r === 'rare') {
      // A light runs round the edge like a signal on a circuit, and leaves
      // the card outlined in blue.
      SFX.rare();
      const tr = add(el, 'trace');
      const sc = add(layer, 'scan');
      anim(sc, [{ top: '-25%' }, { top: '105%' }], 700, { easing: 'ease-in-out' }).then(() => sc.remove());
      await anim(tr, [{ '--a': '0deg' }, { '--a': '720deg' }], 900, { easing: 'cubic-bezier(.5,0,.3,1)', fill: 'none' });
      tr.classList.add('rest');
      anim(tr, [{ opacity: 1 }, { opacity: 0.4 }, { opacity: 0.8 }], 500);
      await sleep(200, run);
    } else if (r === 'super') {
      SFX.super();
      foil(el, 'holo', ART);
      shake(el, 4, 380);
      glow(el, '#a78bfa', 0, 16, 400);
      burst(x, y, 12, { speed: 170, life: 0.9, size: 1.6, shape: 'star', color: ['#fff', '#c4b5fd'], jx: rc.w * 0.6, jy: rc.h * 0.6 });
      await sleep(800, run);
    } else if (r === 'ultra') {
      SFX.ultraHit();
      flash(el);
      shake(el, 7, 460);
      shake($('po'), 3, 360);
      foil(el, 'holo', ART);
      foil(el, 'gold', NAME);
      glow(el, '#facc15', 34, 18, 900);
      const rays = document.createElement('div');
      rays.className = 'rays';
      el.prepend(rays);
      anim(rays, [{ opacity: 0 }, { opacity: 1 }], 300);
      rays.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(360deg)' }], { duration: 9000, iterations: Infinity });
      burst(x, y, 80, { speed: 380, life: 1.5, size: 2, g: 420, drag: 0.98, color: ['#ffd34d', '#facc15', '#fff6c2'] });
      await sleep(900, run);
      anim(rays, [{ opacity: 0.4 }], 800);
    } else if (r === 'secret') {
      SFX.secretHit();
      const face = cardSrc(+el.dataset.id);
      const r1 = add(layer, 'rgb r', '', 'img'), r2 = add(layer, 'rgb c', '', 'img');
      r1.src = r2.src = face;
      const glitch = (img, dx) => anim(img, [
        { transform: `translateX(${dx}px)`, opacity: 0.9 }, { transform: `translateX(${-dx}px)`, opacity: 0.6 },
        { transform: `translateX(${dx * 2}px) translateY(2px)`, opacity: 0.9 }, { transform: 'translateX(0)', opacity: 0 },
      ], 500, { easing: 'steps(4)' });
      glitch(r1, 5); glitch(r2, -5).then(() => { r1.remove(); r2.remove(); });
      flash(scr, '#ffd6ee', 0.55, 500);
      shake(el, 10, 520);
      shake($('po'), 6, 480);
      foil(el, 'prism');
      glow(el, '#f472b6', 30, 18, 900);
      const rays = document.createElement('div');
      rays.className = 'rays pink';
      el.prepend(rays);
      rays.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(-360deg)' }], { duration: 12000, iterations: Infinity });
      const title = add($('layer'), 'bigtitle', 'Secret Rare');
      anim(title, [
        { opacity: 0, clipPath: 'inset(0 100% 0 0)', transform: 'translateX(-20px)' },
        { opacity: 1, clipPath: 'inset(0 40% 0 0)', transform: 'translateX(8px)', offset: 0.5 },
        { opacity: 1, clipPath: 'inset(0 0 0 0)', transform: 'translateX(0)' },
      ], 400, { easing: 'steps(6)' });
      burst(x, y, 90, { speed: 420, life: 1.4, size: 1.8, drag: 0.97, shape: 'star', color: ['#f472b6', '#19f0ff', '#fff', '#ffd34d'] });
      await sleep(1500, run);
      anim(title, [{ opacity: 0 }], 400).then(() => title.remove());
      dims(false, 600);
    }
  }

  // ---------------------------------------------------------------- ace popups
  function count(el, to, t) {
    const start = performance.now(), dur = ms(t) || 1;
    const step = now => {
      const k = Math.min(1, (now - start) / dur);
      el.textContent = Math.round(to * (1 - Math.pow(1 - k, 3))).toLocaleString('en-US');
      if (k < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }
  // A jagged bolt by midpoint displacement.
  function bolt(a, b, d) {
    if (d < 5) return [a, b];
    const m = [(a[0] + b[0]) / 2 + (Math.random() - 0.5) * d, (a[1] + b[1]) / 2 + (Math.random() - 0.5) * d];
    return bolt(a, m, d / 2).concat(bolt(m, b, d / 2).slice(1));
  }
  function strokeBolt(pts, alpha, w) {
    g2.globalAlpha = alpha;
    g2.lineJoin = 'round';
    g2.shadowColor = '#4aa8ff'; g2.shadowBlur = 22;
    g2.strokeStyle = '#8fd0ff'; g2.lineWidth = w * 2.4;
    g2.beginPath(); pts.forEach(([x, y], i) => (i ? g2.lineTo(x, y) : g2.moveTo(x, y))); g2.stroke();
    g2.shadowBlur = 0;
    g2.strokeStyle = '#fff'; g2.lineWidth = w;
    g2.stroke();
  }
  // The card in a popup: left 250, top 150, 340 wide (496 high).
  const AC = { x: 250, y: 150, w: 340, h: 496 };
  const ACX = AC.x + AC.w / 2, ACY = AC.y + AC.h / 2;
  function chainHalves(x1, y1, x2, y2) {
    const n = Math.round(Math.hypot(x2 - x1, y2 - y1) / 22), ang = (Math.atan2(y2 - y1, x2 - x1) * 180) / Math.PI;
    const halves = ['', ''];
    for (let i = 0; i < n; i++) {
      const t = (i + 0.5) / n, x = x1 + (x2 - x1) * t, y = y1 + (y2 - y1) * t;
      halves[t < 0.5 ? 0 : 1] += `<ellipse cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" rx="14" ry="${i % 2 ? 3.5 : 8}" transform="rotate(${ang.toFixed(1)} ${x.toFixed(1)} ${y.toFixed(1)})"/>`;
    }
    return halves;
  }
  const runes = 'ᚠᚢᚦᚨᚱᚲᚷᚹᚺᚾᛁᛃᛇᛈᛉᛊᛏᛒᛖᛗᛚᛜᛞᛟ';

  async function acePopup(id, run) {
    const A = ACES[id];
    const d = add($('layer'), 'ace');
    d.style.setProperty('--ak', A.color);
    const pieces = A.kind === 'exodia' ? `<div class="pieces"><i class="on"></i><i></i><i></i><i></i><i></i></div>` : '';
    d.innerHTML = `<div class="bgd"></div>
      <div class="acard"><img src="${cardSrc(id)}" alt=""></div>
      <div class="atxt"><div class="akick">${A.kick}</div><div class="aname">${A.name}</div><div class="atag">${A.tag}</div>
        <div class="astat"><div><span>ATK</span><b class="atk">0</b></div><div><span>DEF</span><b class="def">0</b></div></div>${pieces}</div>
      <div class="ahint">Click or Z to continue</div>`;
    const bgd = d.querySelector('.bgd'), card = d.querySelector('.acard'), img = card.querySelector('img'), txt = d.querySelector('.atxt');
    txt.style.opacity = 0;
    const stops = [];
    let textAt = 500, hold = 4200;
    anim(bgd, [{ opacity: 0 }, { opacity: 1 }], 300);

    if (A.kind === 'bewd') {
      bgd.style.background = 'radial-gradient(circle at 33% 50%, rgba(120,190,255,.4), rgba(2,7,13,.94) 60%), #02070d';
      SFX.bewd();
      hold = 5000;
      flash(d, '#fff', 1, 700);
      anim(card, [{ transform: 'scale(.4)', opacity: 0 }, { transform: 'scale(1)', opacity: 1 }], 500, { easing: 'cubic-bezier(.2,1.4,.4,1)' });
      img.style.filter = 'drop-shadow(0 0 34px #7cc4ff)';
      anim(d, [{ transform: 'translate(0,0)' }, { transform: 'translate(-8px,5px)' }, { transform: 'translate(7px,-6px)' }, { transform: 'translate(-4px,3px)' }, { transform: 'translate(0,0)' }], 380, { easing: 'steps(5)', fill: 'none' });
      let bolts = [], next = 0, age = 0;
      const strike = (w, life = 0.22) => {
        const end = [AC.x + Math.random() * AC.w, AC.y + Math.random() * AC.h * 0.6];
        const main = bolt([80 + Math.random() * 1120, -10], end, 220);
        bolts.push({ pts: main, age: 0, w, life });
        const from = main[(main.length * (0.3 + Math.random() * 0.4)) | 0];
        bolts.push({ pts: bolt(from, [from[0] + (Math.random() - 0.5) * 300, from[1] + 120 + Math.random() * 160], 90), age: 0, w: w / 2, life });
      };
      // The second big strike, on the loud thunder's peak (0.3 s after it starts).
      setTimeout(() => { if (run === RUN && dismiss) SFX.loudThunder(); }, ms(1250));
      setTimeout(() => {
        if (run !== RUN || !dismiss) return;
        for (let i = 0; i < 3; i++) strike(4, 0.4);
        flash(d, '#e6f4ff', 0.85, 450);
        anim(d, [{ transform: 'translate(0,0)' }, { transform: 'translate(6px,-4px)' }, { transform: 'translate(-5px,4px)' }, { transform: 'translate(0,0)' }], 300, { easing: 'steps(4)', fill: 'none' });
      }, ms(1550));
      stops.push(during(dt => {
        age += dt; next -= dt;
        if (next <= 0 && age < 3.2) {
          next = 0.08 + Math.random() * 0.14;
          strike(2.2);
          if (Math.random() < 0.25) flash(d, '#cfe8ff', 0.25, 160);
        }
        bolts = bolts.filter(b => (b.age += dt) < b.life);
        g2.globalCompositeOperation = 'source-over';
        for (const b of bolts) strokeBolt(b.pts, 1 - b.age / b.life, b.w);
        g2.globalCompositeOperation = 'lighter';
      }));
    } else if (A.kind === 'rebd') {
      bgd.style.background = 'linear-gradient(0deg, rgba(150,8,0,.9), rgba(25,0,0,.96) 55%, #000), #02070d';
      SFX.rebd();
      anim(card, [{ transform: 'translateY(60px)', opacity: 0, filter: 'brightness(0)' }, { transform: 'translateY(0)', opacity: 1, filter: 'brightness(1)' }], 900, { easing: 'ease-out' });
      img.style.filter = 'drop-shadow(0 0 30px #ff2a00)';
      stops.push(during(() => {
        for (let i = 0; i < 6; i++) burst(Math.random() * 1280, 820, 1, { dir: -Math.PI / 2, spread: 0.3, speed: 380, life: 1.1, size: 22, a: 0.22, color: pick(['#ff4d00', '#ff8a00', '#c40000', '#ff2a00']) });
        burst(ACX, AC.y + AC.h, 2, { dir: -Math.PI / 2, spread: 0.5, speed: 300, life: 0.9, size: 18, a: 0.25, jx: AC.w, color: pick(['#ff4d00', '#ff8a00']) });
        if (Math.random() < 0.5) burst(Math.random() * 1280, 800, 1, { dir: -Math.PI / 2, spread: 0.6, speed: 160, life: 2.5, size: 1.6, color: '#ffc07a', shrink: false });
      }));
      // The eyes glint once the card is in.
      setTimeout(() => {
        if (run !== RUN) return;
        for (const [ex, ey] of [[0.43, 0.32], [0.55, 0.31]]) {
          const e = add(d, 'eye');
          e.style.left = `${AC.x + AC.w * ex}px`;
          e.style.top = `${AC.y + AC.h * ey}px`;
          anim(e, [{ transform: 'scale(0)', opacity: 0 }, { transform: 'scale(1.8)', opacity: 1, offset: 0.4 }, { transform: 'scale(1)', opacity: 0.9 }], 500);
        }
      }, ms(1000));
      textAt = 900;
    } else if (A.kind === 'dm') {
      bgd.style.background = 'radial-gradient(ellipse at 33% 75%, rgba(150,60,255,.45), rgba(10,2,20,.95) 60%), #02070d';
      SFX.dm();
      const cx = ACX, cy = AC.y + AC.h;
      const svg = add(d, '', `<g transform="translate(${cx} ${cy}) scale(1 .32)"><g class="spin" fill="none" stroke="#c084fc" stroke-width="3">
        <circle r="250"/><circle r="212"/><circle r="120" stroke-width="2"/>
        <polygon points="${[0, 1, 2].map(i => { const a = -Math.PI / 2 + (i * 2 * Math.PI) / 3; return `${200 * Math.cos(a)},${200 * Math.sin(a)}`; }).join(' ')}"/>
        <polygon points="${[0, 1, 2].map(i => { const a = Math.PI / 2 + (i * 2 * Math.PI) / 3; return `${200 * Math.cos(a)},${200 * Math.sin(a)}`; }).join(' ')}"/>
        <path id="rp" d="M -231 0 a 231 231 0 1 1 462 0 a 231 231 0 1 1 -462 0" stroke="none"/>
        <text fill="#e9d5ff" stroke="none" font-size="24" letter-spacing="6"><textPath href="#rp">${runes}${runes}</textPath></text></g></g>`, 'svg');
      svg.setAttribute('viewBox', '0 0 1280 800');
      svg.setAttribute('width', 1280); svg.setAttribute('height', 800);
      svg.style.cssText = 'left:0;top:0;z-index:2;filter:drop-shadow(0 0 10px #a855f7)';
      const spin = svg.querySelector('.spin');
      spin.style.transformBox = 'view-box';
      anim(svg, [{ opacity: 0, transform: 'scale(.6)' }, { opacity: 1, transform: 'scale(1)' }], 500);
      svg.style.transformOrigin = `${cx}px ${cy}px`;
      spin.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(360deg)' }], { duration: 8000, iterations: Infinity });
      const pillar = add(d, '');
      pillar.style.cssText = `position:absolute;left:${AC.x - 20}px;width:${AC.w + 40}px;top:0;height:${cy}px;z-index:1;background:linear-gradient(0deg, rgba(192,132,252,.55), transparent 80%)`;
      anim(pillar, [{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 0.4 }], 1600);
      anim(card, [{ transform: `translateY(${AC.h}px)`, clipPath: 'inset(0 0 100% 0)' }, { transform: 'translateY(0)', clipPath: 'inset(0 0 0 0)' }], 1300, { easing: 'cubic-bezier(.3,.8,.3,1)' });
      img.style.filter = 'drop-shadow(0 0 26px #a855f7)';
      stops.push(during(() => {
        const a = Math.random() * Math.PI * 2;
        burst(cx + Math.cos(a) * 250, cy + Math.sin(a) * 80, 1, { dir: -Math.PI / 2, spread: 0.3, speed: 140, life: 1.4, size: 1.5, shape: 'star', color: pick(['#e9d5ff', '#c084fc', '#f0abfc']) });
      }));
      textAt = 1200;
    } else if (A.kind === 'exodia') {
      bgd.style.background = 'radial-gradient(circle at 33% 50%, rgba(120,80,10,.55), rgba(8,5,0,.96) 62%), #02070d';
      SFX.exodiaPad();
      const chains = [
        [AC.x - 70, AC.y + 40, AC.x + AC.w + 70, AC.y + AC.h - 40],
        [AC.x + AC.w + 70, AC.y + 40, AC.x - 70, AC.y + AC.h - 40],
        [AC.x - 90, AC.y + AC.h * 0.3, AC.x + AC.w + 90, AC.y + AC.h * 0.3],
        [AC.x - 90, AC.y + AC.h * 0.72, AC.x + AC.w + 90, AC.y + AC.h * 0.72],
      ];
      const star = [0, 1, 2, 3, 4].map(i => { const a = -Math.PI / 2 + (i * 4 * Math.PI) / 5; return `${ACX + 300 * Math.cos(a)},${ACY + 300 * Math.sin(a)}`; }).join(' ');
      const seal = add(d, '', `<g class="seal" fill="none" stroke="#ffd34d" stroke-width="3"><circle cx="${ACX}" cy="${ACY}" r="300"/><circle cx="${ACX}" cy="${ACY}" r="270" stroke-width="1.5"/><polygon points="${star}"/></g>`, 'svg');
      const links = add(d, '', chains.map(c => { const [a, b] = chainHalves(...c); return `<g class="h">${a}</g><g class="h">${b}</g>`; }).join(''), 'svg');
      for (const s of [seal, links]) {
        s.setAttribute('viewBox', '0 0 1280 800'); s.setAttribute('width', 1280); s.setAttribute('height', 800);
        s.style.cssText = `left:0;top:0;z-index:${s === seal ? 2 : 4};filter:drop-shadow(0 0 8px #ffb800)`;
      }
      links.setAttribute('fill', 'none'); links.setAttribute('stroke', '#e8c766'); links.setAttribute('stroke-width', '4');
      const sg = seal.querySelector('.seal');
      sg.style.transformBox = 'view-box'; sg.style.transformOrigin = `${ACX}px ${ACY}px`;
      sg.animate([{ transform: 'rotate(0deg)' }, { transform: 'rotate(72deg)' }], { duration: 6000, iterations: Infinity });
      anim(card, [{ opacity: 0, transform: 'scale(.9)' }, { opacity: 1, transform: 'scale(1)' }], 500);
      img.style.filter = 'brightness(.45) saturate(.6)';
      anim(links, [{ opacity: 0 }, { opacity: 1 }], 400);
      const halves = [...links.querySelectorAll('.h')];
      for (let i = 0; i < chains.length; i++) {
        await sleep(i ? 400 : 800, run);
        const [x1, y1, x2, y2] = chains[i], mx = (x1 + x2) / 2, my = (y1 + y2) / 2;
        const ux = (x2 - x1) / Math.hypot(x2 - x1, y2 - y1), uy = (y2 - y1) / Math.hypot(x2 - x1, y2 - y1);
        SFX.clank();
        burst(mx, my, 26, { speed: 300, life: 0.7, size: 1.6, color: ['#fff2b3', '#ffd34d'], g: 300 });
        halves[i * 2].animate([{ transform: 'translate(0,0)', opacity: 1 }, { transform: `translate(${-ux * 160}px, ${-uy * 160 + 140}px)`, opacity: 0 }], { duration: ms(700), easing: 'ease-in', fill: 'forwards' });
        halves[i * 2 + 1].animate([{ transform: 'translate(0,0)', opacity: 1 }, { transform: `translate(${ux * 160}px, ${uy * 160 + 140}px)`, opacity: 0 }], { duration: ms(700), easing: 'ease-in', fill: 'forwards' });
      }
      await sleep(400, run);
      SFX.boom();
      flash(d, '#ffe9a8', 0.85, 600);
      burst(ACX, ACY, 90, { speed: 520, life: 1.4, size: 5, shape: 'shard', drag: 0.97, g: 200, color: ['#ffd34d', '#e8b923', '#fff2b3'] });
      anim(seal, [{ opacity: 1, transform: 'scale(1)' }, { opacity: 0, transform: 'scale(1.35)' }], 600);
      seal.style.transformOrigin = `${ACX}px ${ACY}px`;
      anim(img, [{ filter: 'brightness(.45) saturate(.6)' }, { filter: 'brightness(1) saturate(1) drop-shadow(0 0 30px #ffb800)' }], 500);
      textAt = 200;
      hold = 3600;
    }

    // The name, its stats counting up, and the way out.
    await sleep(textAt, run);
    anim(txt, [{ opacity: 0, transform: 'translateX(40px)' }, { opacity: 1, transform: 'translateX(0)' }], 400, { easing: 'cubic-bezier(.2,1,.3,1)' });
    count(txt.querySelector('.atk'), A.atk, 900);
    count(txt.querySelector('.def'), A.def, 900);
    if (A.kind === 'exodia') {
      const p = txt.querySelector('.pieces i.on');
      anim(p, [{ opacity: 0 }, { opacity: 1 }, { opacity: 0.3 }, { opacity: 1 }], 900);
    }
    try {
      await new Promise(res => {
        const t = setTimeout(res, ms(hold));
        dismiss = () => { clearTimeout(t); res(); };
        d.onclick = () => dismiss();
      });
    } finally {
      dismiss = null;
      stops.forEach(s => s());
      fadeOut(0.6);
    }
    check(run);
    await anim(d, [{ opacity: 1 }, { opacity: 0 }], 300);
    d.remove();
  }

  // ---------------------------------------------------------------- packs
  function rollRare() {
    const x = Math.random() * 100;
    return x < 75 ? 'rare' : x < 91 ? 'super' : x < 99 ? 'ultra' : 'secret';
  }
  function randomPack() {
    const cards = shuffle(POOL.common).slice(0, 8).map(id => ({ id, r: 'common' }));
    if (Math.random() < 1 / 6) cards[(Math.random() * 8) | 0] = { id: pick(POOL.short_print), r: 'short_print' };
    const r = rollRare();
    return [...cards, { id: pick(POOL[r]), r }];
  }
  const fixed = last => [...POOL.common.slice(0, 3).map(id => ({ id, r: 'common' })), { id: 61854111, r: 'short_print' }, ...POOL.common.slice(3, 7).map(id => ({ id, r: 'common' })), last];
  const SCRIPTED = {
    random: () => ['Random pack', randomPack()],
    ultra: () => ['Ultra pull', fixed({ id: 6368038, r: 'ultra' })],
    secret: () => ['Secret pull', fixed({ id: 39111158, r: 'secret' })],
    blueeyes: () => ['Blue-Eyes pull', fixed({ id: 89631139, r: 'ultra' })],
    exodia: () => ['Exodia pull', fixed({ id: 33396948, r: 'ultra' })],
  };

  function reset(title) {
    RUN++;
    skipping = false;
    fadeOut(0.2);
    if (dismiss) dismiss();
    parts = [];
    hooks.clear();
    $('layer').innerHTML = '';
    $('grid').innerHTML = '';
    $('grid').className = 'po-grid';
    for (const d of document.querySelectorAll('.dim')) d.remove();
    const po = $('po');
    const d1 = add(po, 'dim'); d1.style.zIndex = 4;
    const d2 = document.createElement('div'); d2.className = 'dim'; d2.style.zIndex = 9; scr.insertBefore(d2, po);
    $('po-title').textContent = title;
    $('po-count').textContent = '';
    $('po-hint').textContent = 'Opening…';
    $('tally').innerHTML = '';
    return RUN;
  }

  async function intro(els, run) {
    const pack = add($('layer'), 'pack', `<div class="rest"><img src="${window.IMG}/packs/LOB-BoosterEN.webp" alt=""></div><div class="top"><img src="${window.IMG}/packs/LOB-BoosterEN.webp" alt=""></div><img src="${window.IMG}/packs/LOB-BoosterEN.webp" alt="" style="visibility:hidden"><div class="tear"></div>`);
    await anim(pack, [{ transform: 'translateY(-560px) rotate(-8deg)' }, { transform: 'translateY(0) rotate(0)' }], 450, { easing: 'cubic-bezier(.2,1.3,.5,1)' });
    file('carddrop.wav', 0.9, 0.6);
    await anim(pack, [{ transform: 'translate(0,0)' }, { transform: 'translate(-6px,0) rotate(-2deg)' }, { transform: 'translate(6px,0) rotate(2deg)' }, { transform: 'translate(-4px,0) rotate(-1deg)' }, { transform: 'translate(0,0)' }], 350, { fill: 'none' });
    check(run);
    SFX.tear();
    await anim(pack.querySelector('.tear'), [{ transform: 'scaleX(0)' }, { transform: 'scaleX(1)' }], 180);
    anim(pack.querySelector('.top'), [{ transform: 'translate(0,0) rotate(0)' }, { transform: 'translate(-40px,-220px) rotate(-28deg)', opacity: 0 }], 500, { easing: 'ease-in' });
    anim(pack.querySelector('.tear'), [{ opacity: 1 }, { opacity: 0 }], 300);
    await sleep(160, run);
    const [px, py] = centre(pack);
    anim(pack.querySelector('.rest'), [{ transform: 'translateY(0)', opacity: 1 }, { transform: 'translateY(90px)', opacity: 0 }], 450, { easing: 'ease-in' });
    await deal(els, run, [px, py]);
    pack.remove();
  }
  async function deal(els, run, from) {
    for (const el of els) {
      const [x, y] = centre(el);
      const [fx0, fy0] = from || [x, y + 30];
      SFX.deal();
      el.style.opacity = '';
      anim(el, [{ transform: `translate(${fx0 - x}px, ${fy0 - y}px) scale(.5)`, opacity: 0 }, { transform: 'translate(0,0)', opacity: 1 }], 280, { easing: 'cubic-bezier(.2,.9,.3,1)', fill: 'backwards' });
      await sleep(70, run);
    }
    await sleep(300, run);
  }

  async function playCard(el, c, run) {
    const big = c.r !== 'common' && c.r !== 'short_print';
    await pre(el, c.r, run);
    await flip(el, big ? 600 : 300, run);
    await post(el, c.r, run);
    if (ACES[c.id]) await acePopup(c.id, run);
    await sleep(big ? 400 : 200, run);
  }

  function tally(cards) {
    const n = {};
    for (const c of cards) n[c.r] = (n[c.r] || 0) + 1;
    $('tally').innerHTML = Object.keys(LABEL).filter(r => n[r]).map(r => `<i style="color:${COLOR[r]}">${n[r]} ${LABEL[r]}</i>`).join('');
  }

  async function openPack(key) {
    const [title, cards] = SCRIPTED[key]();
    const run = reset(`Legend of Blue Eyes · ${title}`);
    const els = cards.map(c => { const el = cardEl(c); el.dataset.id = c.id; el.style.opacity = 0; $('grid').appendChild(el); return el; });
    try {
      if (opt.intro === 'on') await intro(els, run); else await deal(els, run);
      for (let i = 0; i < cards.length; i++) {
        $('po-count').textContent = `${i + 1} / ${cards.length}`;
        if (skipping) { els[i].classList.add('up'); continue; }
        await playCard(els[i], cards[i], run);
      }
      for (const el of els) { el.style.opacity = 1; el.classList.add('up'); }
      $('po-hint').textContent = 'Pack complete';
      tally(cards);
    } catch (e) { if (!(e instanceof Stop)) throw e; }
  }

  async function openOne(c, title) {
    const run = reset(title);
    $('grid').className = 'po-grid single';
    const el = cardEl(c, true);
    el.dataset.id = c.id;
    el.style.opacity = 0;
    $('grid').appendChild(el);
    try {
      await deal([el], run);
      $('po-count').textContent = LABEL[c.r];
      await playCard(el, c, run);
      $('po-hint').textContent = 'Done · pick another';
    } catch (e) { if (!(e instanceof Stop)) throw e; }
  }

  // ---------------------------------------------------------------- controls
  for (const b of document.querySelectorAll('[data-play]')) b.onclick = () => openPack(b.dataset.play);
  for (const b of document.querySelectorAll('[data-one]')) b.onclick = () => { const r = b.dataset.one; openOne({ id: pick(POOL[r].filter(id => !ACES[id])), r }, `One card · ${LABEL[r]}`); };
  for (const b of document.querySelectorAll('[data-ace]')) b.onclick = () => { const id = +b.dataset.ace; openOne({ id, r: 'ultra' }, `Ace · ${ACES[id].name}`); };
  $('skip').onclick = () => { skipping = true; if (dismiss) dismiss(); for (const t of document.querySelectorAll('.bigtitle')) t.remove(); dims(false, 0); };
  addEventListener('keydown', e => { if ((e.key === 'z' || e.key === ' ') && dismiss) { e.preventDefault(); dismiss(); } });

  function seg(id, fn) {
    const s = $(id);
    for (const b of s.querySelectorAll('.pill')) b.onclick = () => { for (const x of s.querySelectorAll('.pill')) x.classList.toggle('on', x === b); fn(b.dataset.v); };
  }
  seg('opt-flip', v => { opt.flip = v; scr.classList.toggle('flip3d', v === '3d'); });
  scr.classList.add('flip3d');
  seg('opt-intro', v => { opt.intro = v; });
  seg('opt-speed', v => { opt.speed = +v; });
  seg('opt-sound', v => { opt.sound = v; });
  $('vol').oninput = e => { opt.vol = e.target.value / 100; if (master) master.gain.value = opt.vol; };

  // For screenshots: packs.html#ace=89631139 or #one=secret&v=1 or #play=ultra
  // Render one of the synth stingers (`SFX[name](...args)`) to a 16-bit
  // mono WAV, as base64: docs/design/ui-themes/export_sounds.py writes the game's
  // assets/sound/pack_*.wav with it. The files the stinger layers are left out
  // (the game plays them itself).
  async function exportStinger(name, secs, ...args) {
    const rate = 44100;
    const live = [ctx, master, noiseBuf];
    ctx = new OfflineAudioContext(1, Math.ceil(rate * secs), rate);
    master = ctx.createGain();
    master.gain.value = 1;
    master.connect(ctx.destination);
    noiseBuf = null;
    offline = true;
    const sound = opt.sound;
    opt.sound = 'on';
    try {
      SFX[name](...args);
      const buf = await ctx.startRendering();
      const pcm = buf.getChannelData(0);
      const out = new DataView(new ArrayBuffer(44 + pcm.length * 2));
      const str = (at, s) => [...s].forEach((ch, i) => out.setUint8(at + i, ch.charCodeAt(0)));
      str(0, 'RIFF'); out.setUint32(4, 36 + pcm.length * 2, true); str(8, 'WAVE');
      str(12, 'fmt '); out.setUint32(16, 16, true); out.setUint16(20, 1, true); out.setUint16(22, 1, true);
      out.setUint32(24, rate, true); out.setUint32(28, rate * 2, true); out.setUint16(32, 2, true); out.setUint16(34, 16, true);
      str(36, 'data'); out.setUint32(40, pcm.length * 2, true);
      for (let i = 0; i < pcm.length; i++) out.setInt16(44 + i * 2, Math.max(-1, Math.min(1, pcm[i])) * 32767, true);
      let bin = '';
      const bytes = new Uint8Array(out.buffer);
      for (let i = 0; i < bytes.length; i += 32768) bin += String.fromCharCode(...bytes.subarray(i, i + 32768));
      return btoa(bin);
    } finally {
      [ctx, master, noiseBuf] = live;
      offline = false;
      opt.sound = sound;
    }
  }

  window.LAB = { openPack, openOne, opt, ACES, POOL, exportStinger };
  const h = new URLSearchParams(location.hash.slice(1));
  if (h.get('play')) openPack(h.get('play'));
  else if (h.get("one")) document.querySelector(`[data-one="${h.get("one")}"]`).click();
  else if (h.get("ace")) document.querySelector(`[data-ace="${h.get("ace")}"]`).click();
})();
