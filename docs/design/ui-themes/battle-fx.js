// Battle effects lab: one attack, played in each style for each way a battle
// can end. The result comes from the real ATK / DEF, as core works it out; the
// effect only shows it.
//
// Everything on screen is worked out from the time alone (no state carried
// from frame to frame), as ui/src/screens/pack_fx.rs does it, so a style can
// be scrubbed here and ported formula by formula.
//
// URL: ?style=0|A|B|C|D &atk=dark|light|fire|water|wind|earth
//      &res=win|lose|tie|def|wall|flip|direct|final &from=you|opp
//      &bg=dark|bright &reduced=on &nums=off &sound=off
//      &freeze=MS (hold that frame: for screenshots)
(function () {
  const $ = id => document.getElementById(id);
  const Q = new URLSearchParams(location.search);
  const D = window.DATA, SND = '../../../assets/sound/';

  // ---------------------------------------------------------------- data
  // id: name, attribute, race, level, ATK, DEF (assets/data/cards/cards.db).
  const M = {
    46986414: ['Dark Magician', 'dark', 'spellcaster', 7, 2500, 2100, 'The ultimate wizard in terms of attack and defense.'],
    89631139: ['Blue-Eyes White Dragon', 'light', 'dragon', 8, 3000, 2500, 'This legendary dragon is a powerful engine of destruction. Virtually invincible, very few have faced this awesome creature and lived to tell the tale.'],
    45231177: ['Flame Swordsman', 'fire', 'warrior', 5, 1800, 1600, '"Flame Manipulator" + "Masaki the Legendary Swordsman"'],
    37721209: ['Levia-Dragon - Daedalus', 'water', 'sea serpent', 7, 2600, 1500, 'You can send 1 face-up "Umi" you control to the GY; destroy all other cards on the field.'],
    41462083: ['Thousand Dragon', 'wind', 'dragon', 7, 2400, 2000, '"Time Wizard" + "Baby Dragon"'],
    6368038: ['Gaia The Fierce Knight', 'earth', 'warrior', 7, 2300, 2100, 'A knight whose horse travels faster than the wind. His battle-charge is a force to be reckoned with.'],
    69140098: ['Gemini Elf', 'earth', 'spellcaster', 4, 1900, 900], 91152256: ['Celtic Guardian', 'earth', 'warrior', 4, 1400, 1200],
    11091375: ['Luster Dragon', 'wind', 'dragon', 4, 1900, 1600], 38033121: ['Dark Magician Girl', 'dark', 'spellcaster', 6, 2000, 1700],
    50005633: ['Swordstalker', 'dark', 'warrior', 6, 2000, 1600], 88619463: ['Sorcerer of Dark Magic', 'dark', 'spellcaster', 9, 3200, 2800],
    70781052: ['Summoned Skull', 'dark', 'fiend', 6, 2500, 1200], 78193831: ['Buster Blader', 'earth', 'warrior', 7, 2600, 2300],
    72989439: ['Black Luster Soldier - Envoy of the Beginning', 'light', 'warrior', 8, 3000, 2500], 97590747: ['La Jinn the Mystical Genie of the Lamp', 'dark', 'fiend', 4, 1800, 1000],
    74677422: ['Red-Eyes Black Dragon', 'dark', 'dragon', 7, 2400, 2000], 65240384: ['Big Shield Gardna', 'earth', 'warrior', 4, 100, 2600],
    92377303: ['Dark Sage', 'dark', 'spellcaster', 9, 2800, 3200], 13039848: ['Giant Soldier of Stone', 'earth', 'rock', 3, 1300, 2000],
    68516705: ['Mystic Horseman', 'earth', 'beast', 4, 1300, 1550], 15025844: ['Mystical Elf', 'light', 'spellcaster', 4, 800, 2000],
    63308047: ['Terra the Terrible', 'dark', 'fiend', 4, 1200, 1300],
    17358176: ['Lady of Faith', 'light', 'spellcaster', 3, 1100, 800], 85705804: ['Kurama', 'wind', 'winged', 3, 800, 800],
  };
  // Each attacker, and who it meets for each result.
  const CAST = {
    dark: { id: 46986414, win: 69140098, lose: 89631139, tie: 70781052, def: 13039848, wall: 65240384, flip: 15025844 },
    light: { id: 89631139, win: 46986414, lose: 88619463, tie: 72989439, def: 13039848, wall: 92377303, flip: 15025844 },
    fire: { id: 45231177, win: 91152256, lose: 70781052, tie: 97590747, def: 68516705, wall: 65240384, flip: 63308047 },
    water: { id: 37721209, win: 11091375, lose: 89631139, tie: 78193831, def: 13039848, wall: 92377303, flip: 15025844 },
    wind: { id: 41462083, win: 38033121, lose: 46986414, tie: 74677422, def: 13039848, wall: 65240384, flip: 15025844 },
    earth: { id: 6368038, win: 50005633, lose: 78193831, tie: 6368038, def: 13039848, wall: 65240384, flip: 15025844 },
  };
  // a: main, b: second, c: core, d: dark (seen on a pale field).
  const EL = {
    dark: { a: '#b45cff', b: '#ff2bd6', c: '#f3dcff', d: '#2a0650', piece: 'implode' },
    light: { a: '#ffd34d', b: '#fff3b0', c: '#ffffff', d: '#7a5200', piece: 'rise' },
    fire: { a: '#ff7a1f', b: '#ffcf3b', c: '#fff2c4', d: '#6b1400', piece: 'burn' },
    water: { a: '#2f9bff', b: '#7fe9ff', c: '#e4fbff', d: '#042a66', piece: 'wash' },
    wind: { a: '#4dffa8', b: '#c8ffe2', c: '#f4fffa', d: '#05503a', piece: 'slice' },
    earth: { a: '#e0a04a', b: '#ffd9a0', c: '#fff3dd', d: '#4a2a08', piece: 'shatter' },
  };
  const CY = '#19f0ff', MG = '#ff2bd6', RED = '#ff4567';
  const STYLES = { 0: 'Today', A: 'Card clash', B: 'Showdown', C: 'Elemental strike', D: 'Solid Vision' };

  // ---------------------------------------------------------------- options
  const opt = {
    style: Q.get('style') || 'A', atk: Q.get('atk') || 'dark', res: Q.get('res') || 'win', from: Q.get('from') || 'you',
    bg: Q.get('bg') || 'dark', nums: Q.get('nums') || 'on', reduced: Q.get('reduced') || 'off', sound: Q.get('sound') || 'on',
    speed: '1', loop: 'off', vol: .6,
  };
  const freezeAt = Q.has('freeze') ? +Q.get('freeze') : null;
  for (const key of ['style', 'atk', 'res', 'from', 'bg', 'nums', 'reduced', 'sound', 'speed', 'loop']) {
    const box = $(`opt-${key}`), pills = [...box.querySelectorAll('.pill')];
    pills.forEach(b => {
      b.classList.toggle('on', b.dataset.v === opt[key]);
      b.onclick = () => {
        opt[key] = b.dataset.v;
        pills.forEach(x => x.classList.toggle('on', x === b));
        if (['style', 'atk', 'res', 'from', 'bg', 'reduced', 'nums'].includes(key)) build().then(play);
      };
    });
  }
  $('vol').oninput = e => { opt.vol = e.target.value / 100; };

  // ---------------------------------------------------------------- maths
  const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));
  const lerp = (a, b, t) => a + (b - a) * t;
  // How far `t` is from `a` to `b`, 0..1.
  const seg = (t, a, b) => clamp((t - a) / (b - a));
  const outC = t => 1 - (1 - t) ** 3, inC = t => t ** 3, inOut = t => (t < .5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2);
  const outBack = t => 1 + 2.7 * (t - 1) ** 3 + 1.7 * (t - 1) ** 2;
  // Up from 0 to 1 over a..b, held, then down over c..d.
  const env = (t, a, b, c, d) => Math.min(seg(t, a, b), 1 - seg(t, c, d));
  const spring = t => (t <= 0 ? 0 : Math.exp(-t / 90) * Math.cos(t / 28));
  // pack_fx.rs's idea: a number for (seed, particle, use), always the same.
  const rnd = (s, i = 0, n = 0) => {
    let h = Math.imul(s + 1, 0x9e3779b1) ^ Math.imul(i + 7, 0x85ebca6b) ^ Math.imul(n + 3, 0xc2b2ae35);
    h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d); h = Math.imul(h ^ (h >>> 12), 0x297a2d39);
    return ((h ^ (h >>> 15)) >>> 0) / 4294967296;
  };
  const rgba = (hex, a) => {
    const n = parseInt(hex.slice(1), 16);
    return `rgba(${n >> 16}, ${(n >> 8) & 255}, ${n & 255}, ${clamp(a)})`;
  };
  const fmt = n => Math.round(n).toLocaleString('en-US');

  // The field's camera: base.css's .field (rotateX 36deg, perspective 1000px,
  // centred on 676, 330). x right, y towards you, z up off the mat.
  const COS = Math.cos(Math.PI / 5), SIN = Math.sin(Math.PI / 5), CX = 676, CY0 = 330;
  function P(x, y, z = 0) {
    const s = 1000 / (1000 - (y * SIN + z * COS));
    return [CX + x * s, CY0 + (y * COS - z * SIN) * s, s];
  }
  const CW = 80, CH = 80 * 592 / 406;

  // ---------------------------------------------------------------- canvases
  let W, T, g; // world, top, and whichever is being drawn on
  let dpr = 1;
  const mk = (w, h) => { const c = document.createElement('canvas'); c.width = w; c.height = h; return c; };
  const images = {};
  const load = src => (images[src] ||= new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => no(new Error(`missing ${src}`)); i.src = src; }));

  // A soft dot of each colour, drawn once.
  const dots = {};
  function dot(x, y, r, color, a) {
    if (a <= 0 || r <= 0) return;
    let c = dots[color];
    if (!c) {
      c = dots[color] = mk(64, 64);
      const k = c.getContext('2d'), gr = k.createRadialGradient(32, 32, 0, 32, 32, 32);
      gr.addColorStop(0, rgba(color, 1)); gr.addColorStop(.25, rgba(color, .7)); gr.addColorStop(.6, rgba(color, .18)); gr.addColorStop(1, rgba(color, 0));
      k.fillStyle = gr; k.fillRect(0, 0, 64, 64);
    }
    g.globalAlpha = clamp(a);
    g.drawImage(c, x - r, y - r, r * 2, r * 2);
    g.globalAlpha = 1;
  }
  const add = f => { g.save(); g.globalCompositeOperation = 'lighter'; f(); g.restore(); };
  function poly(pts, fill) {
    g.beginPath();
    pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1])));
    g.closePath(); g.fillStyle = fill; g.fill();
  }
  function line(pts, color, w) {
    g.beginPath();
    pts.forEach((p, i) => (i ? g.lineTo(p[0], p[1]) : g.moveTo(p[0], p[1])));
    g.strokeStyle = color; g.lineWidth = w; g.lineCap = 'round'; g.lineJoin = 'round'; g.stroke();
  }

  // Particles thrown out at once, seen `t` seconds later: pack_fx.rs's Burst.
  function burst(t, o) {
    o = { n: 24, speed: 300, spread: Math.PI * 2, dir: 0, life: .7, size: 3, g: 0, drag: .94, shape: 'dot', a: 1, jx: 0, jy: 0, seed: 1, ...o };
    if (t < 0 || t > o.life) return;
    const k = o.drag < 1 ? -60 * Math.log(o.drag) : 0;
    for (let i = 0; i < o.n; i++) {
      const r = n => rnd(o.seed, i, n), life = o.life * (.6 + r(0) * .4);
      if (t >= life) continue;
      const ang = o.dir + (r(1) - .5) * o.spread, sp = o.speed * (.3 + r(2) * .7);
      const vx = Math.cos(ang) * sp, vy = Math.sin(ang) * sp;
      const x0 = o.x + (r(3) - .5) * o.jx, y0 = o.y + (r(4) - .5) * o.jy;
      let x, y;
      if (k > 0) { const e = (1 - Math.exp(-k * t)) / k, term = o.g / k; x = x0 + vx * e; y = y0 + term * t + (vy - term) * e; } else { x = x0 + vx * t; y = y0 + vy * t + .5 * o.g * t * t; }
      const left = 1 - t / life, s = o.size * (.5 + r(5)) * (.4 + .6 * left), c = o.colors[i % o.colors.length], a = left * o.a;
      if (o.shape === 'dot') dot(x, y, s * 3, c, a);
      else if (o.shape === 'streak') line([[x, y], [x - Math.cos(ang) * s * 7 * left, y - Math.sin(ang) * s * 7 * left]], rgba(c, a), Math.max(.6, s * .5));
      else { // shard or rock
        g.save(); g.translate(x, y); g.rotate(t * 8 + s); g.fillStyle = rgba(c, a);
        g.fillRect(-s, -s * (o.shape === 'rock' ? .8 : .33), s * 2, s * (o.shape === 'rock' ? 1.6 : .66)); g.restore();
      }
    }
  }
  // One particle every 60th of a second from `from` to `to` (seconds).
  function stream(t, from, to, life, make) {
    const first = Math.max(0, Math.floor((t - life - from) * 60)), last = Math.floor((Math.min(t, to) - from) * 60);
    for (let k = first; k <= last; k++) burst(t - from - k / 60, { life, ...make(k) });
  }
  // A ring lying on the field.
  function ring(x, y, z, r, color, w, a) {
    if (a <= 0 || r <= 0) return;
    const pts = Array.from({ length: 49 }, (_, i) => P(x + Math.cos(i / 24 * Math.PI) * r, y + Math.sin(i / 24 * Math.PI) * r, z));
    line(pts, rgba(color, a * .35), w * 3); line(pts, rgba(color, a), w);
  }
  function bolt(a, b, seed, color, w, al, amp = 16) {
    const n = 9, dx = b[0] - a[0], dy = b[1] - a[1], len = Math.hypot(dx, dy) || 1;
    const pts = Array.from({ length: n + 1 }, (_, i) => {
      const k = i / n, o = (rnd(seed, i) - .5) * 2 * amp * Math.sin(k * Math.PI);
      return [a[0] + dx * k - dy / len * o, a[1] + dy * k + dx / len * o];
    });
    line(pts, rgba(color, al * .35), w * 4); line(pts, rgba(color, al), w); line(pts, rgba('#ffffff', al), w * .4);
  }
  // The spark a hit makes: a star of thin blades.
  function star(x, y, r, color, a, seed) {
    if (a <= 0) return;
    for (let i = 0; i < 12; i++) {
      const an = i / 12 * Math.PI * 2 + rnd(seed, i) * .5, l = r * (.45 + rnd(seed, i, 1) * .75), w = .035 + rnd(seed, i, 2) * .05;
      poly([[x + Math.cos(an - w * 3) * r * .1, y + Math.sin(an - w * 3) * r * .1], [x + Math.cos(an) * l, y + Math.sin(an) * l], [x + Math.cos(an + w * 3) * r * .1, y + Math.sin(an + w * 3) * r * .1]], rgba(i % 3 ? color : '#ffffff', a));
    }
    dot(x, y, r * .6, color, a); dot(x, y, r * .3, '#ffffff', a);
  }
  // A shield of hexagons, lit from where it was struck.
  function hexShield(x, y, t, color) {
    if (t < 0 || t > 620) return;
    const R = 15, a = 1 - seg(t, 260, 620);
    for (let q = -4; q <= 4; q++) for (let r = -4; r <= 4; r++) {
      const hx = x + R * 1.76 * (q + r / 2), hy = y + R * 1.53 * r, d = Math.hypot(hx - x, hy - y);
      if (d > 92) continue;
      const lit = env(t, d * .9, d * .9 + 40, d * .9 + 90, d * .9 + 420) * a, k = 1 - d / 120;
      const pts = Array.from({ length: 6 }, (_, i) => [hx + Math.sin(i / 3 * Math.PI) * R * .93, hy + Math.cos(i / 3 * Math.PI) * R * .93]);
      poly(pts, rgba(color, lit * .4 * k)); line([...pts, pts[0]], rgba(color, lit * k), 1.6);
    }
  }

  // ---------------------------------------------------------------- cards in 3D
  // A point of a card (u, v: 0..1) at a pose. rz is how it lies; rx > 0 lifts
  // its near edge, ry > 0 its left edge.
  function at(p, u, v, lz = 0) {
    let x = (u - .5) * CW * (p.s ?? 1), y = (v - .5) * CH * (p.s ?? 1), z = lz, a = p.rz || 0;
    [x, y] = [x * Math.cos(a) - y * Math.sin(a), x * Math.sin(a) + y * Math.cos(a)];
    a = p.rx || 0; [y, z] = [y * Math.cos(a) - z * Math.sin(a), y * Math.sin(a) + z * Math.cos(a)];
    a = p.ry || 0; [x, z] = [x * Math.cos(a) + z * Math.sin(a), -x * Math.sin(a) + z * Math.cos(a)];
    return P(p.x + x, p.y + y, (p.z || 0) + z);
  }
  // A triangle of `img`: texture corners t (0..1) to screen corners s.
  function tri(img, t, s, grow) {
    const w = img.width, h = img.height, [x0, y0, x1, y1, x2, y2] = [t[0][0] * w, t[0][1] * h, t[1][0] * w, t[1][1] * h, t[2][0] * w, t[2][1] * h];
    const den = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
    if (Math.abs(den) < 1e-6) return;
    const mx = (s[0][0] + s[1][0] + s[2][0]) / 3, my = (s[0][1] + s[1][1] + s[2][1]) / 3;
    g.save();
    g.beginPath();
    s.forEach((p, i) => { const d = Math.hypot(p[0] - mx, p[1] - my) || 1, k = 1 + grow / d; g[i ? 'lineTo' : 'moveTo'](mx + (p[0] - mx) * k, my + (p[1] - my) * k); });
    g.clip();
    const f = n => { const [a, b, c] = [s[0][n], s[1][n], s[2][n]]; const m = ((b - a) * (y2 - y0) - (c - a) * (y1 - y0)) / den, q = ((c - a) * (x1 - x0) - (b - a) * (x2 - x0)) / den; return [m, q, a - m * x0 - q * y0]; };
    const [a, c, e] = f(0), [b, d, ff] = f(1);
    g.transform(a, b, c, d, e, ff);
    g.drawImage(img, 0, 0);
    g.restore();
  }
  const outline = p => [at(p, 0, 0), at(p, 1, 0), at(p, 1, 1), at(p, 0, 1)];
  function card(img, p, { white = 0, tint, glow = 0, color = CY, dark = 0 } = {}) {
    const z = p.z || 0;
    if (z > 2) { // its shadow on the mat
      const sh = outline({ ...p, z: 0, rx: 0, ry: 0, s: (p.s ?? 1) * (1 + z / 900) });
      g.save(); g.filter = `blur(${2 + z / 14}px)`; poly(sh, `rgba(0, 0, 0, ${.55 - Math.min(.3, z / 400)})`); g.restore();
    }
    const o = outline(p);
    if (glow > 0) { g.save(); g.shadowColor = color; g.shadowBlur = 26 * glow * dpr; poly(o, rgba(color, glow)); g.restore(); }
    const nx = 3, ny = 4;
    for (let i = 0; i < nx; i++) for (let j = 0; j < ny; j++) {
      const [a, b, c, d] = [[i / nx, j / ny], [(i + 1) / nx, j / ny], [(i + 1) / nx, (j + 1) / ny], [i / nx, (j + 1) / ny]];
      const [A, B, C, E] = [a, b, c, d].map(q => at(p, q[0], q[1]));
      tri(img, [a, b, c], [A, B, C], 1); tri(img, [a, c, d], [A, C, E], 1);
    }
    if (dark > 0) poly(o, `rgba(0, 4, 8, ${dark})`);
    if (tint) poly(o, tint);
    if (white > 0) add(() => poly(o, `rgba(255, 255, 255, ${clamp(white)})`));
  }

  // The card cut up: convex pieces, each a list of points (u, v).
  const RECT = [[0, 0], [1, 0], [1, 1], [0, 1]];
  function cut(pts, px, py, an) {
    const nx = Math.cos(an), ny = Math.sin(an), side = p => (p[0] - px) * nx + (p[1] - py) * ny;
    const L = [], R = [];
    pts.forEach((p, i) => {
      const q = pts[(i + 1) % pts.length], a = side(p), b = side(q);
      (a >= 0 ? L : R).push(p);
      if (a * b < 0) { const k = a / (a - b), m = [lerp(p[0], q[0], k), lerp(p[1], q[1], k)]; L.push(m); R.push(m); }
    });
    return [L, R].filter(x => x.length > 2);
  }
  const mid = pts => [pts.reduce((a, p) => a + p[0], 0) / pts.length, pts.reduce((a, p) => a + p[1], 0) / pts.length];
  const glass = (() => { // struck at its middle: every crack runs near it
    let out = [RECT];
    for (let i = 0; i < 9; i++) out = out.flatMap(p => (rnd(5, i, out.length) < .15 ? [p] : cut(p, .5 + (rnd(11, i) - .5) * .5, .5 + (rnd(11, i, 1) - .5) * .5, rnd(11, i, 2) * Math.PI)));
    return out;
  })();
  const strips = [.2, .5, .8].reduce((out, k) => out.flatMap(p => cut(p, .5, k, 1.25)), [RECT]);
  const grid = Array.from({ length: 8 * 12 }, (_, i) => { const x = i % 8, y = (i / 8) | 0; return [[x / 8, y / 12], [(x + 1) / 8, y / 12], [(x + 1) / 8, (y + 1) / 12], [x / 8, (y + 1) / 12]]; });

  // A card breaking up, `t` ms after it began. `dir`: which way it was hit
  // along the field (+1 towards you). Each kind moves its pieces its own way.
  function wreck(kind, img, p, t, dir, el) {
    if (t < 0 || t > 760) return;
    const s = t / 1000, pieces = { slice: strips, burn: grid, rise: grid }[kind] || glass;
    pieces.forEach((pts, i) => {
      const [cu, cv] = mid(pts), r = n => rnd(23, i, n);
      let q = { x: 0, y: 0, z: 0, rx: 0, ry: 0, rz: 0, s: 1 }, a = 1, tint = null;
      const rz = p.rz || 0, ox = (cu - .5) * CW * Math.cos(rz) - (cv - .5) * CH * Math.sin(rz), oy = (cu - .5) * CW * Math.sin(rz) + (cv - .5) * CH * Math.cos(rz);
      const thrown = (out, back, up, fall) => {
        const e = 1 - Math.exp(-3.2 * s);
        q.x = (ox * out + (r(0) - .5) * 90) * e; q.y = (oy * out + dir * back * (.4 + r(1))) * e;
        q.z = up * (.4 + r(2)) * s - fall * s * s; q.rx = (r(3) - .5) * 14 * s; q.ry = (r(4) - .5) * 14 * s; q.rz = (r(5) - .5) * 9 * s;
        a = 1 - seg(t, 380 + r(6) * 160, 620 + r(6) * 140);
      };
      if (kind === 'shatter') thrown(3, 190, 330, 520);
      else if (kind === 'wash') { thrown(1.6, 330, 110, 160); tint = rgba(el.a, .45 * seg(t, 0, 200)); }
      else if (kind === 'slice') {
        const e = outC(seg(t, 0, 620)), k = i - (pieces.length - 1) / 2;
        q.x = k * 26 * e + (i % 2 ? 1 : -1) * 34 * e; q.y = dir * 22 * e; q.z = 26 * e; q.rz = k * .16 * e; a = 1 - seg(t, 300, 640);
        tint = rgba(el.c, .8 * (1 - seg(t, 0, 160)));
      } else if (kind === 'implode') {
        const e = inC(seg(t, 40 + r(0) * 120, 430 + r(0) * 120)), an = e * 5 + r(1);
        q.x = -ox * e + Math.sin(an) * 34 * Math.sin(e * Math.PI); q.y = -oy * e + Math.cos(an) * 34 * Math.sin(e * Math.PI); q.z = 50 * e; q.rz = an * e; q.s = 1 - .94 * e; a = e >= 1 ? 0 : 1;
        tint = rgba(el.d, .85 * e);
      } else if (kind === 'burn') {
        const from = (1 - cv) * 330 + r(0) * 90, k = seg(t, from, from + 120);
        a = k >= 1 ? 0 : 1; q.z = 26 * k; q.s = 1 - .5 * k; tint = k > 0 ? rgba(k < .5 ? el.b : el.a, .55 + k * .45) : rgba('#1a0500', .5 * seg(t, 0, from));
      } else if (kind === 'rise') {
        const from = r(0) * 170 + (1 - cv) * 170, k = seg(t, from, from + 330);
        q.z = 170 * k * k; q.s = 1 - .75 * k; a = 1 - k; tint = rgba(k > .1 ? el.b : el.a, clamp(t / 160) * .55 + k * .4);
      }
      if (a <= 0) return;
      // The piece turns about its own middle.
      const base = { x: 0, y: 0, z: 0, rz: p.rz }, sp = pts.map(([u, v]) => {
        let x = (u - cu) * CW * q.s * (p.s ?? 1), y = (v - cv) * CH * q.s * (p.s ?? 1), z = 0, n = (base.rz || 0) + q.rz;
        [x, y] = [x * Math.cos(n) - y * Math.sin(n), x * Math.sin(n) + y * Math.cos(n)];
        [y, z] = [y * Math.cos(q.rx) - z * Math.sin(q.rx), y * Math.sin(q.rx) + z * Math.cos(q.rx)];
        [x, z] = [x * Math.cos(q.ry) + z * Math.sin(q.ry), -x * Math.sin(q.ry) + z * Math.cos(q.ry)];
        return P(p.x + ox + q.x + x, p.y + oy + q.y + y, Math.max(0, (p.z || 0) + q.z) + z);
      });
      g.globalAlpha = a;
      for (let k = 1; k < pts.length - 1; k++) tri(img, [pts[0], pts[k], pts[k + 1]], [sp[0], sp[k], sp[k + 1]], .5);
      if (tint) poly(sp, tint);
      if (pieces === glass || pieces === strips) line([...sp, sp[0]], rgba(el.c, .55 * (1 - seg(t, 100, 500))), 1);
      g.globalAlpha = 1;
    });
    // What it leaves behind.
    const [x, y] = P(p.x, p.y, (p.z || 0) + 6);
    add(() => {
      if (kind === 'burn') stream(s, 0, .4, .6, k => ({ n: 3, x, y: y + 34 - k * 3, jx: 74, speed: 90, spread: 1, dir: -Math.PI / 2, size: 2.4, g: -160, colors: [el.a, el.b], seed: 300 + k }));
      else if (kind === 'rise') stream(s, .05, .4, .6, k => ({ n: 2, x, y, jx: 74, jy: 70, speed: 70, spread: .8, dir: -Math.PI / 2, size: 1.8, g: -120, colors: [el.a, el.b, el.c], seed: 340 + k }));
      else if (kind === 'implode') { ring(p.x, p.y, 0, 90 * (1 - seg(t, 60, 480)), el.a, 3, env(t, 0, 80, 380, 480)); burst(s - .5, { x, y, n: 34, speed: 420, life: .4, size: 2.4, colors: [el.a, el.b, el.c], seed: 9 }); dot(x, y, 70 * env(t, 440, 510, 510, 660), el.a, env(t, 440, 510, 510, 660)); }
      else burst(s, { x, y, n: 26, speed: 330, life: .65, size: 2, shape: 'streak', colors: [el.a, el.c], seed: 12 });
    });
  }
  // The destroyed card's lights running to its owner's Graveyard.
  function toGrave(m, t) {
    if (t < 0 || t > 560) return;
    const gx = m.side > 0 ? 318 : -318, gy = m.side * 80;
    add(() => {
      for (let i = 0; i < 26; i++) {
        const st = rnd(41, i) * 160, k = seg(t, st, st + 340);
        if (k <= 0 || k >= 1) continue;
        const e = inOut(k), j = (rnd(41, i, 1) - .5) * 70 * (1 - e);
        const [x, y, s] = P(lerp(m.x, gx, e) + j, lerp(m.y, gy, e) + (rnd(41, i, 2) - .5) * 80 * (1 - e), 10 + Math.sin(e * Math.PI) * 70);
        dot(x, y, 7 * s, i % 3 ? m.el.a : m.el.c, .9);
      }
      ring(gx, gy, 2, 20 + 40 * seg(t, 380, 560), m.el.a, 2, env(t, 340, 420, 420, 560));
    });
  }

  // ---------------------------------------------------------------- the battle
  let S = null; // the scene: who fights, how it ends, when it hits
  function outcome() {
    const direct = opt.res === 'direct' || opt.res === 'final', c = CAST[opt.atk], side = opt.from === 'you' ? 1 : -1;
    const mon = (id, sd, slot, def) => ({ id, side: sd, def, x: (slot - 2) * 106, y: sd * 80, name: M[id][0], attr: M[id][1], atk: M[id][4], dfn: M[id][5], el: EL[M[id][1]], rz: (sd > 0 ? 0 : Math.PI) + (def ? Math.PI / 2 : 0), img: images[`cards/${id}`], art: images[`art/${id}`] });
    const A = mon(c.id, side, side > 0 ? 1 : 3, false);
    const inDef = ['def', 'wall', 'flip'].includes(opt.res);
    const B = direct ? null : mon(c[opt.res], -side, side > 0 ? 3 : 1, inDef);
    const o = { A, B, direct, inDef, side, final: opt.res === 'final', flip: opt.res === 'flip', killA: false, killB: false, dmg: 0, hurt: 0 };
    if (direct) { o.dmg = A.atk; o.hurt = -side; } else if (inDef) {
      if (A.atk > B.dfn) o.killB = true;
      else if (A.atk < B.dfn) { o.dmg = B.dfn - A.atk; o.hurt = side; }
    } else if (A.atk > B.atk) { o.killB = true; o.dmg = A.atk - B.atk; o.hurt = -side; } else if (A.atk < B.atk) { o.killA = true; o.dmg = B.atk - A.atk; o.hurt = side; } else o.killA = o.killB = true;
    o.wall = inDef && !o.killB;
    // A direct attack goes for the player: over the far edge of the mat.
    o.tx = B ? B.x : 0; o.ty = B ? B.y : -side * 285;
    const d = Math.hypot(o.tx - A.x, o.ty - A.y);
    o.ux = (o.tx - A.x) / d; o.uy = (o.ty - A.y) / d;
    return o;
  }

  // How hard a hit lands: more damage, more shake and a bigger number.
  const weight = () => clamp(S.dmg / 3000, S.killA || S.killB ? .18 : .12, 1);
  const home = (m, o = {}) => ({ x: m.x, y: m.y, z: 0, rz: m.rz, ...o });
  const target = () => { const [x, y] = P(S.tx, S.ty, S.B ? 22 : 40); return [x, y]; };
  // A face-down target turns over before it's struck.
  function flipPose(p, t, a = 0, b = 260) {
    if (!S.flip) return [S.B.img, p];
    const k = seg(t, a, b), e = inOut(k);
    return [k < .5 ? images.back : S.B.img, { ...p, z: (p.z || 0) + Math.sin(e * Math.PI) * 60, ry: (e < .5 ? e : e - 1) * Math.PI }];
  }
  // Its ATK (or DEF) over a monster till the hit settles it.
  function numbers(t, from, hit) {
    if (opt.nums !== 'on' || !S.B) return;
    const a = env(t, from, from + 120, hit + 120, hit + 320);
    if (a <= 0) return;
    for (const m of [S.A, S.B]) {
      const isDef = m === S.B && S.inDef, lost = t > hit && (m === S.A ? S.killA || S.wall : S.killB);
      const [x, y] = P(m.x, m.y + (opt.style === 'D' ? 1 : m.side) * 78, 10), k = outBack(seg(t, from, from + 180)), sz = 21 * k * (t > hit && !lost ? 1 + .25 * env(t, hit, hit + 60, hit + 60, hit + 240) : 1);
      g.save(); g.globalAlpha = a * (lost ? .75 : 1);
      g.font = `900 ${sz}px Orbitron`; g.textAlign = 'center'; g.textBaseline = 'middle';
      const s = String(isDef ? m.dfn : m.atk), w = g.measureText(s).width + 50;
      g.fillStyle = 'rgba(2, 10, 16, .88)'; g.beginPath(); g.moveTo(x - w / 2 + 8, y - 16); g.lineTo(x + w / 2, y - 16); g.lineTo(x + w / 2 - 8, y + 16); g.lineTo(x - w / 2, y + 16); g.closePath(); g.fill();
      g.strokeStyle = lost ? RED : m.side > 0 ? CY : MG; g.lineWidth = 1.5; g.stroke();
      g.fillStyle = lost ? RED : '#fff'; g.fillText(s, x + 13, y + 1);
      g.font = '700 9px Orbitron'; g.fillStyle = m.side > 0 ? CY : MG; g.fillText(isDef ? 'DEF' : 'ATK', x - w / 2 + 21, y + 1);
      g.restore();
    }
  }
  // Light, ring, sparks: what every hit has.
  function impact(t, x, y, el, fx, fy, k = 1) {
    if (t < 0 || t > 700) return;
    const s = t / 1000, dir = Math.atan2(S.uy, S.ux), w = .7 + weight() * .8;
    add(() => {
      star(x, y, (90 + 90 * w) * k * outC(seg(t, 0, 90)), el.b, 1 - seg(t, 40, 210), 3);
      dot(x, y, 150 * w * k, el.a, .8 * (1 - seg(t, 0, 320)));
      burst(s, { x, y, n: Math.round(26 * w), speed: 560 * w, spread: 2.4, dir, life: .5, size: 3, shape: 'streak', colors: [el.c, el.b, el.a], seed: 21 });
      burst(s, { x, y, n: Math.round(22 * w), speed: 300 * w, life: .6, size: 2, g: 260, colors: [el.a, el.b], seed: 22 });
      ring(fx, fy, 3, 150 * w * k * outC(seg(t, 0, 420)), el.a, 4 * (1 - seg(t, 0, 420)) + .5, 1 - seg(t, 120, 420));
      ring(fx, fy, 3, 100 * w * k * outC(seg(t, 60, 420)), el.c, 2, .7 * (1 - seg(t, 120, 420)));
    });
  }

  // ---------------------------------------------------------------- 0 · Today
  // ui/src/fx.rs: ATTACK 700 ms, TO_GRAVE 350, LP 800, one after another.
  function today() {
    const lp = 700 + (S.killA || S.killB ? 350 : 0);
    return {
      hit: 410, lpAt: lp, lpDur: 800, end: lp + (S.dmg ? 800 : 0), plain: true, kill: 700,
      sounds: [[0, S.direct ? 'directattack.wav' : 'attack.wav'], ...(S.killA || S.killB ? [[700, 'destroyed.wav']] : []), ...(S.dmg ? [[lp, 'damage.wav']] : [])],
      world(t) {
        const k = t / 700, r = k < .5 || k >= .87 ? 0 : k < .585 ? ((k - .5) / .085) ** 2 : (1 - (k - .585) / .285) ** 2;
        const fly = (m, dies) => {
          if (!dies || t < 700) return [m.x, m.y, 0];
          const e = inOut(seg(t, 700, 1050));
          return [lerp(m.x, m.side > 0 ? 318 : -318, e), m.y, Math.sin(e * Math.PI) * 50];
        };
        if (S.B) { const [x, y, z] = fly(S.B, S.killB); if (!(S.killB && t > 1050)) card(S.flip && t < 200 ? images.back : S.B.img, home(S.B, { x, y, z, rz: z ? 0 : S.B.rz })); }
        const [x, y, z] = fly(S.A, S.killA);
        if (!(S.killA && t > 1050)) card(S.A.img, home(S.A, { x: x + S.ux * 70 * r, y: y + S.uy * 70 * r, z: z + 8 * r }));
        if (t < 700) {
          const pt = s => P(lerp(S.A.x, S.tx, s), lerp(S.A.y, S.ty, s), 90 * (1 - (2 * s - 1) ** 2));
          const run = (a, b) => Array.from({ length: 17 }, (_, i) => pt(clamp(lerp(a, b, i / 16))));
          add(() => { line(run(0, 1), 'rgba(255, 80, 60, .28)', 12); const q = k % .6 / .6; line(run(q - .2, q), 'rgba(255, 120, 80, .9)', 12); });
        }
      },
    };
  }

  // ---------------------------------------------------------------- A · Card clash
  // The card itself is the weapon: up, back, slam.
  function clash() {
    const pre = S.flip ? 200 : 0, H = 480 + pre, el = S.A.el;
    const reach = S.B ? 62 : 0; // stop short: edge to edge
    const hx = S.tx - S.ux * reach, hy = S.ty - S.uy * reach;
    const kill = H + 70;
    const attacker = t => {
      const u = t - pre, up = outC(seg(u, 0, 190)), bk = inOut(seg(u, 170, 350)), da = inC(seg(u, 350, 480)), dy = S.uy < 0 ? 1 : -1;
      if (t < H) return home(S.A, { x: lerp(S.A.x - S.ux * 34 * bk, hx, da), y: lerp(S.A.y - S.uy * 34 * bk, hy, da), z: 64 * up + 16 * bk - 46 * da, rx: dy * (-.5 * bk + .95 * da), rz: S.A.rz + (S.ux * .9 * dy) * da * (1 - da * .2), s: 1 + .1 * up });
      const back = S.wall ? outC(seg(t, H, H + 420)) : inOut(seg(t, H + 130, H + 500)), hop = Math.sin(back * Math.PI) * (S.wall ? 90 : 46);
      return home(S.A, { x: lerp(hx, S.A.x, back), y: lerp(hy, S.A.y, back), z: lerp(34, 0, back) + hop, rx: dy * .45 * (1 - back) + (S.wall ? back * Math.PI * 2 * dy * (back < 1 ? 1 : 0) : 0), rz: S.A.rz + S.ux * .72 * dy * (1 - back), s: lerp(1.1, 1, back) });
    };
    return {
      hit: H, kill, lpAt: H + 560, lpDur: 500, end: H + (S.dmg ? 1080 : 780), dmgAt: H + 60, stop: 70,
      sounds: [...(S.flip ? [[0, 'flip.wav']] : []), [pre + 330, 'cyber_whoosh.mp3', .8], [H - 40, S.direct ? 'directattack.wav' : 'attack.wav'], [H, 'pack_boom.wav', .5 + weight() * .5, 1.25 - weight() * .4], ...(S.killA || S.killB ? [[kill, 'destroyed.wav']] : []), ...(S.wall ? [[H, 'pack_clank.wav']] : [])],
      dim: t => .34 * env(t, pre, pre + 200, H + 420, H + 700),
      world(t) {
        const u = t - pre, a = attacker(t), s = t / 1000;
        if (S.B) {
          const brace = env(t, H - 160, H - 20, H + 260, H + 420), kick = S.killB ? 26 * seg(t, H, kill) : 20 * spring(t - H) * (t > H);
          const p = home(S.B, { z: 16 * brace, x: S.B.x + S.ux * kick, y: S.B.y + S.uy * kick });
          const [img, q] = flipPose(p, t);
          if (!S.killB || t < kill) card(img, q, { white: t > H ? .9 * (1 - seg(t, H, H + 160)) : 0 });
          else wreck('shatter', S.B.img, p, t - kill, S.uy < 0 ? -1 : 1, el);
        }
        // Wind-up: light gathers under the card.
        add(() => {
          const c = env(u, 60, 300, 350, 420);
          ring(S.A.x, S.A.y, 2, lerp(100, 46, seg(u, 60, 350)), el.a, 2.5, c);
          const [x, y] = P(a.x, a.y, a.z); dot(x, y, 100 * c, el.a, .5 * c);
        });
        // The dash: where the card just was.
        if (t > pre + 350 && t < H + 130) for (let i = 5; i > 0; i--) {
          const q = attacker(Math.min(t, H) - i * 13); add(() => poly(outline(q), rgba(i % 2 ? el.a : el.b, .22 * (1 - i / 6) * (1 - seg(t, H, H + 130)))));
        }
        if (!S.killA || t < kill) card(S.A.img, a, { glow: .8 * env(u, 80, 300, 480, 700), color: el.a, white: t > H ? .7 * (1 - seg(t, H, H + 140)) : 0 });
        else wreck('shatter', S.A.img, attacker(H), t - kill, S.uy < 0 ? 1 : -1, S.B.el);
        const [x, y] = P(S.tx - S.ux * reach * .5, S.ty - S.uy * reach * .5, 26);
        impact(t - H, x, y, el, S.tx, S.ty);
        if (S.wall) add(() => hexShield(x, y, t - H, CY));
        numbers(t, pre + 60, H);
      },
    };
  }

  // ---------------------------------------------------------------- C · Elemental strike
  // The attacker stays put and fires its attribute; the loser goes the way
  // that element would take it.
  function elemental() {
    const pre = S.flip ? 160 : 0, H = 620 + pre, el = S.A.el, at0 = S.A.attr;
    const back = S.B && (S.killA || opt.res === 'tie'), H2 = opt.res === 'tie' ? H : H + 280; // the answering shot
    const from = P(S.A.x + S.ux * 30, S.A.y + S.uy * 30, 60), to = target();
    const path = (k, arc = 0) => P(lerp(S.A.x + S.ux * 30, S.tx, k), lerp(S.A.y + S.uy * 30, S.ty, k), lerp(60, 22, k) + Math.sin(k * Math.PI) * arc);
    const an = Math.atan2(to[1] - from[1], to[0] - from[0]), last = back ? H2 : H;
    const shots = {
      dark(t) {
        const gr = seg(t, pre + 120, H - 170), k = inC(seg(t, H - 170, H)), [x, y] = path(k, 26);
        if (t > H || gr <= 0) return;
        const r = 11 + 21 * gr;
        for (let i = 5; i > 0 && k > 0; i--) { const [a, b] = path(clamp(k - i * .06), 26); dot(a, b, r * 1.4 * (1 - i / 7), el.a, .4); }
        dot(x, y, r * 2.6, el.a, .8); dot(x, y, r * 1.6, el.b, .5);
        g.globalCompositeOperation = 'source-over'; g.fillStyle = '#12001f'; g.beginPath(); g.arc(x, y, r * .72, 0, 7); g.fill(); g.globalCompositeOperation = 'lighter';
        for (let i = 0; i < 4; i++) { const q = rnd(t / 45 | 0, i) * 7, l = r * (1.5 + rnd(t / 45 | 0, i, 1)); bolt([x, y], [x + Math.cos(q) * l, y + Math.sin(q) * l], (t / 45 | 0) * 9 + i, el.a, 1.4, .9, 7); }
      },
      light(t) {
        const gr = seg(t, pre + 100, H - 90); if (t < H - 70 && gr > 0) { dot(from[0], from[1], 26 + 44 * gr, el.a, gr); star(from[0], from[1], 80 * gr, el.b, gr * .8, t / 60 | 0); }
        const k = seg(t, H - 90, H), a = env(t, H - 90, H - 50, H + 170, H + 300); if (a <= 0) return;
        const [x, y] = path(k), w = (17 + 6 * Math.sin(t / 14)) * a, nx = -Math.sin(an), ny = Math.cos(an);
        const beam = (m, c, al) => poly([[from[0] + nx * w * m * .45, from[1] + ny * w * m * .45], [x + nx * w * m, y + ny * w * m], [x + Math.cos(an) * w * m, y + Math.sin(an) * w * m], [x - nx * w * m, y - ny * w * m], [from[0] - nx * w * m * .45, from[1] - ny * w * m * .45]], rgba(c, al * a));
        beam(2.3, el.a, .3); beam(1.4, el.a, .6); beam(.7, '#ffffff', 1);
        dot(from[0], from[1], 50 * a, el.b, a); dot(x, y, 80 * a, el.b, a);
      },
      fire(t) {
        const s = t / 1000, gr = env(t, pre + 80, H - 220, H - 60, H + 60); dot(from[0], from[1], 58 * gr, el.a, gr);
        const dist = Math.hypot(to[0] - from[0], to[1] - from[1]);
        stream(s, (H - 220) / 1000, (H + 90) / 1000, .3, k => ({ n: 5, x: from[0], y: from[1], jx: 12, jy: 12, dir: an, spread: .34, speed: dist / .2, drag: 1, size: 7, colors: [el.a, el.b, '#ff3b14'], a: .75, seed: 500 + k }));
        burst(s - H / 1000, { x: to[0], y: to[1], n: 46, speed: 260, life: .7, size: 6, g: -340, colors: [el.a, el.b, '#ff3b14'], a: .8, seed: 31 });
      },
      water(t) {
        const gr = env(t, pre + 80, H - 200, H - 60, H + 60); dot(from[0], from[1], 54 * gr, el.a, gr);
        const h = seg(t, H - 190, H), tail = seg(t, H + 70, H + 230); if (h > 0 && tail < 1) for (const ph of [0, Math.PI]) {
          const pts = []; for (let i = 0; i <= 30; i++) { const k = lerp(tail, h, i / 30), [x, y] = path(k, 34), o = Math.sin(k * 11 + ph - t / 55) * 15 * Math.sin(clamp(k * 1.4) * Math.PI * .7); pts.push([x - Math.sin(an) * o, y + Math.cos(an) * o]); }
          line(pts, rgba(el.a, .35), 22); line(pts, rgba(el.b, .65), 9); line(pts, rgba('#ffffff', .85), 3);
        }
        burst((t - H) / 1000, { x: to[0], y: to[1], n: 60, speed: 460, spread: 2.6, dir: -Math.PI / 2, life: .8, size: 3.4, g: 900, drag: .985, colors: [el.a, el.b, el.c], seed: 32 });
        for (const d of [0, 90, 180]) ring(S.tx, S.ty, 2, 135 * outC(seg(t, H + d, H + d + 420)), el.b, 3, .8 * (1 - seg(t, H + d + 60, H + d + 420)));
      },
      wind(t) {
        const gr = env(t, pre + 80, H - 240, H - 60, H + 60); if (gr > 0) for (let i = 0; i < 3; i++) ring(S.A.x, S.A.y, 20 + i * 24, (62 - i * 9) * (1 + .1 * Math.sin(t / 40 + i)), el.a, 2, gr * .7);
        [-90, -20, 50].forEach((d, i) => {
          const k = seg(t, H + d - 180, H + d + 40), a = env(t, H + d - 180, H + d - 130, H + d, H + d + 60); if (a <= 0) return;
          const [x, y] = path(k), q = an + (i - 1) * .42, out = [], inn = [];
          for (let j = -10; j <= 10; j++) { const w = j / 10 * 1.15, r = 54; out.push([x + Math.cos(q + w) * r - Math.cos(q) * 34, y + Math.sin(q + w) * r - Math.sin(q) * 34]); inn.unshift([x + Math.cos(q + w) * (r - 15 * (1 - (j / 10) ** 2)) - Math.cos(q) * 34, y + Math.sin(q + w) * (r - 15 * (1 - (j / 10) ** 2)) - Math.sin(q) * 34]); }
          poly([...out, ...inn], rgba(el.a, a)); line(out, rgba('#ffffff', a), 2.4);
        });
        [0, 50, 100].forEach((d, i) => { const a = env(t, H + d - 30, H + d, H + d + 30, H + d + 150), q = an + 1.2 + i * .5; if (a > 0) line([[to[0] - Math.cos(q) * 90, to[1] - Math.sin(q) * 90], [to[0] + Math.cos(q) * 90, to[1] + Math.sin(q) * 90]], rgba('#ffffff', a), 3 * a); });
      },
      earth(t) {
        const k = seg(t, H - 230, H), a = 1 - seg(t, H + 320, H + 620); if (k <= 0) return;
        const pts = []; for (let i = 0; i <= 16; i++) { const q = i / 16; if (q > k) break; const o = i % 16 ? (rnd(61, i) - .5) * 26 : 0; pts.push(P(lerp(S.A.x + S.ux * 40, S.tx, q) - S.uy * o, lerp(S.A.y + S.uy * 40, S.ty, q) + S.ux * o, 1)); }
        g.globalCompositeOperation = 'source-over'; if (pts.length > 1) line(pts, `rgba(20, 8, 0, ${a})`, 11); g.globalCompositeOperation = 'lighter'; if (pts.length > 1) line(pts, rgba(el.a, a), 4);
        g.globalCompositeOperation = 'source-over';
        for (let i = 2; i < 17; i++) { // rock teeth, taller towards the target
          const q = i / 16, born = H - 230 + 230 * q, e = outBack(seg(t, born, born + 110)) * (1 - inC(seg(t, H + 280, H + 560))); if (e <= 0) continue;
          for (const m of [-1, 1]) {
            const o = m * (9 + rnd(62, i, m + 1) * 16), hgt = (20 + 60 * q * q + rnd(63, i, m + 1) * 20) * e, wx = lerp(S.A.x + S.ux * 40, S.tx, q) - S.uy * o, wy = lerp(S.A.y + S.uy * 40, S.ty, q) + S.ux * o;
            const [x, y, s] = P(wx, wy, 0), [tx, ty] = P(wx + m * 9 * S.uy, wy, hgt), w = (7 + 5 * q) * s;
            poly([[x - w, y], [tx, ty], [x + w * .2, y + 3]], '#a8743c'); poly([[x + w * .2, y + 3], [tx, ty], [x + w, y]], '#5d3b1a');
          }
        }
        burst((t - H) / 1000, { x: to[0], y: to[1], n: 30, speed: 480, spread: 2.2, dir: -Math.PI / 2, life: .8, size: 6, g: 1100, drag: .99, shape: 'rock', colors: ['#a8743c', '#5d3b1a', '#d9a25e'], seed: 33 });
        g.globalCompositeOperation = 'lighter';
      },
    };
    const kill = H + (at0 === 'wind' ? 110 : at0 === 'light' ? 90 : 60);
    return {
      hit: H, kill: S.killB ? kill : H2 + 60, lpAt: last + 560, lpDur: 500, end: last + (S.dmg ? 1080 : 820), dmgAt: last + 60, stop: 60,
      sounds: [...(S.flip ? [[0, 'flip.wav']] : []), [pre + 90, 'pack_rise.wav', .55, 1.5], [H - 170, { fire: 'pack_fire.wav', dark: 'pack_arcane.wav', earth: 'pack_roar.wav' }[at0] || 'cyber_whoosh.mp3', .9], [H, S.direct ? 'directattack.wav' : 'attack.wav'], [H, 'pack_boom.wav', .4 + weight() * .5, 1.2 - weight() * .3], ...(S.killA || S.killB ? [[S.killB ? kill : H2 + 60, 'destroyed.wav']] : []), ...(S.wall ? [[H, 'pack_clank.wav']] : [])],
      dim: t => .42 * env(t, pre, pre + 240, last + 380, last + 700),
      world(t) {
        const s = t / 1000, ch = env(t, pre, pre + 240, H + 60, H + 380), rec = t > H ? spring(t - H) : 0, dy = S.uy < 0 ? 1 : -1;
        const flinch = (S.wall ? 26 : 10) * seg(t, H, H + 60) * (1 - seg(t, H + 60, H + 380));
        const a = home(S.A, { z: 44 * ch, rx: dy * -.22 * ch, x: S.A.x - S.ux * flinch, y: S.A.y - S.uy * flinch });
        if (S.B) {
          const p = home(S.B, { x: S.B.x + S.ux * 16 * rec, y: S.B.y + S.uy * 16 * rec, z: back ? 40 * env(t, H2 - 260, H2 - 120, H2, H2 + 260) : 0 }), [img, q] = flipPose(p, t);
          if (!S.killB || t < kill) card(img, q, { white: t > H ? .9 * (1 - seg(t, H, H + 200)) : 0, glow: back ? env(t, H2 - 280, H2 - 120, H2, H2 + 200) : 0, color: S.B.el.a });
          else wreck(el.piece, S.B.img, home(S.B), t - kill, S.uy < 0 ? -1 : 1, el);
        }
        add(() => { // the seal under the attacker, light drawn in
          const c = env(t, pre + 40, pre + 220, H, H + 240), r = 82;
          ring(S.A.x, S.A.y, 2, r * outBack(seg(t, pre + 40, pre + 280)), el.a, 2.4, c); ring(S.A.x, S.A.y, 2, r * .8, el.b, 1.2, c * .7);
          for (const o of [0, Math.PI]) line(Array.from({ length: 4 }, (_, i) => { const q = o + t / 500 + i * Math.PI * 2 / 3; return P(S.A.x + Math.cos(q) * r * .8, S.A.y + Math.sin(q) * r * .8, 2); }), rgba(el.a, c * .8), 1.6);
          for (let i = 0; i < 34; i++) { const st = pre + 60 + rnd(71, i) * (H - pre - 400), k = seg(t, st, st + 230); if (k <= 0 || k >= 1) continue; const q = rnd(71, i, 1) * 7, l = (1 - inC(k)) * (70 + rnd(71, i, 2) * 60); dot(from[0] + Math.cos(q) * l, from[1] + Math.sin(q) * l, 8, i % 3 ? el.a : el.c, k); }
        });
        if (!S.killA || t < H2 + 60) card(S.A.img, a, { glow: ch, color: el.a, white: back && t > H2 ? .9 : 0 });
        else wreck(S.B.el.piece, S.A.img, home(S.A), t - H2 - 60, S.uy < 0 ? 1 : -1, S.B.el);
        add(() => shots[at0](t));
        impact(t - H, to[0], to[1], el, S.tx, S.ty, at0 === 'fire' || at0 === 'water' ? .8 : 1);
        if (S.wall) add(() => hexShield(to[0] - S.ux * 20, to[1] - S.uy * 26, t - H, CY));
        if (back) add(() => { // the stronger (or equal) monster answers
          const e = S.B.el, k = inC(seg(t, H2 - 170, H2)), aa = P(S.B.x, S.B.y, 50), bb = P(S.A.x, S.A.y, 40);
          const c = env(t, H2 - 300, H2 - 170, H2 - 1, H2); dot(lerp(aa[0], bb[0], k), lerp(aa[1], bb[1], k), 62 * c, e.a, c); dot(lerp(aa[0], bb[0], k), lerp(aa[1], bb[1], k), 28 * c, e.c, c);
          for (let i = 1; i < 6; i++) { const q = clamp(k - i * .05); if (k > 0) dot(lerp(aa[0], bb[0], q), lerp(aa[1], bb[1], q), 46 * c * (1 - i / 7), e.a, c * .5); }
          impact(t - H2, bb[0], bb[1], e, S.A.x, S.A.y);
        });
        numbers(t, pre + 60, S.killA && !S.killB ? H2 : H);
      },
    };
  }

  // ---------------------------------------------------------------- D · Solid Vision
  // The artwork stands up out of the card as a hologram and does the fighting.
  function hologram(art, color, grey) {
    const n = 220, c = mk(n, n), k = c.getContext('2d');
    k.drawImage(art, 0, 0, n, n);
    k.globalCompositeOperation = 'color'; k.globalAlpha = grey ? .9 : .42; k.fillStyle = grey ? '#7a1626' : color; k.fillRect(0, 0, n, n);
    k.globalAlpha = 1; k.globalCompositeOperation = 'source-over'; k.fillStyle = 'rgba(0, 12, 22, .3)'; for (let y = 0; y < n; y += 4) k.fillRect(0, y, n, 1.6);
    k.globalCompositeOperation = 'destination-in'; // no hard picture edge
    for (const [x0, y0, x1, y1] of [[0, 0, n, 0], [0, 0, 0, n]]) { const gr = k.createLinearGradient(x0, y0, x1, y1); gr.addColorStop(0, 'transparent'); gr.addColorStop(.2, '#000'); gr.addColorStop(x1 ? .8 : .94, '#000'); gr.addColorStop(1, x1 ? 'transparent' : 'rgba(0, 0, 0, .5)'); k.fillStyle = gr; k.fillRect(0, 0, n, n); }
    return c;
  }
  function vision() {
    const pre = S.flip ? 200 : 0, H = 700 + pre, el = S.A.el, kill = H + 90;
    const hue = m => (m.side > 0 ? CY : MG), holoA = hologram(S.A.art, hue(S.A)), holoB = S.B && hologram(S.B.art, hue(S.B)), SZ = 158;
    // Standing at field point (x, y): r, how much has been drawn, from the feet up.
    const stand = (h, x, y, z, { r = 1, a = 1, s = 1, lean = 0, glitch = 0, m, t }) => {
      const [px, py, ps] = P(x, y, z), w = SZ * s * ps, vis = h.height * r;
      if (a <= 0 || r <= 0) return;
      g.save(); g.translate(px, py); g.transform(1, 0, lean, 1, 0, 0); g.globalAlpha = a;
      for (let i = 0; i < 20; i++) {
        const y0 = i / 20; if (y0 + .05 < 1 - r) continue;
        const o = glitch && rnd(t / 40 | 0, i) < glitch ? (rnd(t / 40 | 0, i, 1) - .5) * 70 * glitch : 0;
        g.drawImage(h, 0, y0 * h.height, h.width, h.height / 20 + .5, -w / 2 + o, -w + y0 * w, w, w / 20 + .6);
      }
      g.restore();
      if (r < 1) add(() => { const yy = py - w * r; line([[px - w * .46, yy], [px + w * .46, yy]], rgba('#ffffff', .9), 2.5); dot(px, yy, w * .5, hue(m), .4); });
    };
    const cone = (m, a) => { if (a > 0) add(() => { const [px, py, ps] = P(m.x, m.y, 6), w = SZ * ps / 2, o = outline(home(m)), xs = o.map(p => p[0]), gr = g.createLinearGradient(0, py + 20, 0, py - w * 2); gr.addColorStop(0, rgba(hue(m), .5 * a)); gr.addColorStop(1, rgba(hue(m), 0)); poly([[Math.min(...xs), py], [px - w, py - w * 2], [px + w, py - w * 2], [Math.max(...xs), py]], gr); }); };
    const dissolve = (h, x, y, t) => { // columns of pixels lifting away
      if (t < 0 || t > 620) return;
      const [px, py, ps] = P(x, y, 8), w = SZ * ps, n = 14, c = h.width / n;
      for (let i = 0; i < n; i++) for (let j = 0; j < n; j++) {
        const st = rnd(81, i) * 200 + j * 9, k = seg(t, st, st + 300); if (k >= 1) continue;
        g.globalAlpha = 1 - k; const z = w / n * (1 - k * .6);
        g.drawImage(h, i * c, j * c, c, c, px - w / 2 + i * w / n + (rnd(81, i, 1) - .5) * 26 * k, py - w + j * w / n - 120 * k * k, z + .5, z + .5);
      }
      g.globalAlpha = 1;
    };
    const pos = t => { // the attacker's hologram
      const bk = inOut(seg(t, H - 260, H - 110)), da = inC(seg(t, H - 110, H)), ret = inOut(seg(t, H + 180, H + 460)), stop = S.B ? 34 : 0, k = da * (1 - ret);
      return { x: lerp(S.A.x - S.ux * 26 * bk * (1 - ret), S.tx - S.ux * stop, k), y: lerp(S.A.y - S.uy * 26 * bk * (1 - ret), S.ty - S.uy * stop, k), z: 8 + 26 * k, s: 1 + .16 * bk * (1 - ret) + (S.B ? 0 : .35 * k), lean: -S.ux * (.5 * k - .22 * bk * (1 - k)) };
    };
    return {
      hit: H, kill, lpAt: H + 600, lpDur: 500, end: H + (S.dmg ? 1120 : 860), dmgAt: H + 60, stop: 80,
      sounds: [...(S.flip ? [[0, 'flip.wav']] : []), [pre + 20, 'cyber_popin.mp3', .9], [H - 130, 'cyber_whoosh.mp3', .9], [H, S.direct ? 'directattack.wav' : 'attack.wav'], [H, 'pack_boom.wav', .4 + weight() * .5, 1.2 - weight() * .3], ...(S.killA || S.killB ? [[kill, 'destroyed.wav']] : []), ...(S.wall ? [[H, 'pack_clank.wav']] : [])],
      dim: t => .5 * env(t, pre, pre + 240, H + 420, H + 740),
      world(t) {
        const r = outC(seg(t, pre + 40, pre + 340)), gone = 1 - seg(t, H + 440, H + 660), p = pos(t);
        const drawA = () => {
          const dead = S.killA && t >= kill;
          if (S.killA && t >= kill + 120) wreck('shatter', S.A.img, home(S.A), t - kill - 120, S.side, S.B.el); else card(S.A.img, home(S.A), { glow: .7 * r * gone, color: hue(S.A), dark: S.killA ? .6 * seg(t, H, kill) : 0 });
          if (!dead) cone(S.A, r * gone * (1 - .7 * env(t, H - 110, H, H + 180, H + 460)));
        };
        const drawB = () => {
          const [img, q] = flipPose(home(S.B), t);
          if (S.killB && t >= kill + 120) wreck('shatter', S.B.img, home(S.B), t - kill - 120, -S.side, el); else card(img, q, { glow: .7 * r * gone, color: hue(S.B), dark: S.killB ? .6 * seg(t, H, kill) : 0 });
          if (!S.killB || t < kill) cone(S.B, r * gone);
        };
        const holA = () => {
          if (t > H - 110 && t < H + 140) for (let i = 4; i > 0; i--) { const q = pos(Math.min(t, H) - i * 16); stand(holoA, q.x, q.y, q.z, { ...q, a: .2 * (1 - i / 5) * (1 - seg(t, H, H + 140)), m: S.A, t }); }
          if (S.killA && t >= kill) dissolve(holoA, pos(H).x, pos(H).y, t - kill); else stand(holoA, p.x, p.y, p.z, { ...p, r, a: gone * .96, glitch: (S.killA || S.wall) && t > H ? .8 * (1 - seg(t, H, H + 300)) : 0, m: S.A, t });
        };
        const holB = () => {
          const kn = S.killB ? 0 : 22 * spring(t - H) * (t > H);
          if (S.killB && t >= kill) dissolve(holoB, S.B.x, S.B.y, t - kill); else stand(holoB, S.B.x + S.ux * kn, S.B.y + S.uy * kn, 8, { r, a: gone * .96, glitch: t > H ? (S.killB ? 1 : .3 * (1 - seg(t, H, H + 160))) : 0, m: S.B, t });
        };
        // Far side first.
        if (S.B && S.B.side < 0) { drawB(); drawA(); holB(); holA(); } else if (S.B) { drawA(); drawB(); holA(); holB(); } else { drawA(); holA(); }
        const [x, y] = P(S.tx, S.ty, S.B ? 70 : 60);
        add(() => { // one clean slash through it
          const a = env(t, H - 20, H + 20, H + 70, H + 240), e = outC(seg(t, H - 20, H + 70)), q = S.ux > 0 ? -.75 : -2.4, L = 135; if (a <= 0) return;
          const x0 = x - Math.cos(q) * L, y0 = y - Math.sin(q) * L, x1 = lerp(x0, x + Math.cos(q) * L, e), y1 = lerp(y0, y + Math.sin(q) * L, e), mx = (x0 + x1) / 2, my = (y0 + y1) / 2, w = 9 * a;
          for (const [c, k] of [[el.a, 2.2], ['#ffffff', 1]]) poly([[x0, y0], [mx - Math.sin(q) * w * k, my + Math.cos(q) * w * k], [x1, y1], [mx + Math.sin(q) * w * k, my - Math.cos(q) * w * k]], rgba(c, a * (k > 1 ? .7 : 1)));
        });
        impact(t - H, x, y, el, S.tx, S.ty);
        if (S.wall) add(() => hexShield(x - S.ux * 22, y - S.uy * 26, t - H, CY));
        numbers(t, pre + 220, H);
      },
    };
  }

  // ---------------------------------------------------------------- B · Showdown
  // A cut-in over the field: both artworks, both numbers, one winner.
  const TOP = 200, BOT = 606, LEAN = 120;
  let buf;
  function showdown() {
    const pre = S.flip ? 200 : 0, H = 860 + pre, close = H + 640, kill = close + 60;
    const L = S.side > 0 ? S.A : S.B, R = S.side > 0 ? S.B : S.A; // you are always on the left
    const lose = m => (m ? (m === S.A ? S.killA : S.killB) : false), atkLeft = S.side > 0;
    buf ||= mk(1280, 800);
    const face = m => (m ? m.art : images[S.hurt > 0 ? 'you' : 'opp']);
    function panel(left, div, dx, t) { // one half, drawn on the whole band
      const m = left ? L : R, el = m ? m.el : EL[S.A.attr], me = left ? CY : MG, k = buf.getContext('2d');
      k.setTransform(1, 0, 0, 1, 0, 0); k.clearRect(0, 0, 1280, 800);
      const e = LEAN / 2, shape = left ? [[-60, TOP], [div + e - 7, TOP], [div - e - 7, BOT], [-60, BOT]] : [[div + e + 7, TOP], [1340, TOP], [1340, BOT], [div - e + 7, BOT]];
      k.save(); k.translate(dx, 0);
      k.beginPath(); shape.forEach((p, i) => k[i ? 'lineTo' : 'moveTo'](...p)); k.closePath(); k.save(); k.clip();
      const gr = k.createLinearGradient(0, TOP, 0, BOT); gr.addColorStop(0, el.d); gr.addColorStop(1, '#02070d'); k.fillStyle = gr; k.fillRect(-60, TOP, 1400, BOT - TOP);
      const im = face(m), w = left ? div + e + 60 : 1340 - div + e, sc = Math.max(w / im.width, (BOT - TOP) / im.height) * (1.04 + t / 26000), iw = im.width * sc, ih = im.height * sc;
      // Its duelist's portrait has an empty background: shown whole, not cropped.
      const isMan = !m, ps = (BOT - TOP + 60) / im.height;
      if (isMan) k.drawImage(im, (left ? div / 2 : (div + 1280) / 2) - im.width * ps / 2, TOP + 6, im.width * ps, im.height * ps);
      else k.drawImage(im, (left ? -60 : div - e) + (w - iw) / 2, TOP - (ih - (BOT - TOP)) * .18, iw, ih);
      k.globalCompositeOperation = 'lighter'; // streaks towards the other side
      for (let i = 0; i < 26; i++) { const y = lerp(TOP, BOT, rnd(91, i)), l = 90 + rnd(91, i, 1) * 260, sp = 900 + rnd(91, i, 2) * 1200, x = ((rnd(91, i, 3) * 1600 + (left ? 1 : -1) * sp * t / 1000) % 1600 + 1600) % 1600 - 200; k.fillStyle = rgba(i % 2 ? el.a : '#ffffff', .16); k.fillRect(x, y, l, 1 + rnd(91, i, 4) * 2.5); }
      k.globalCompositeOperation = 'source-over';
      const sh = k.createLinearGradient(0, BOT - 190, 0, BOT); sh.addColorStop(0, 'rgba(1, 6, 12, 0)'); sh.addColorStop(1, 'rgba(1, 6, 12, .94)'); k.fillStyle = sh; k.fillRect(-60, BOT - 190, 1400, 190);
      // Name and number.
      const def = m && m === S.B && S.inDef, val = m ? (def ? m.dfn : m.atk) : S.lp0[S.hurt > 0 ? 'you' : 'opp'], n = seg(t, pre + 240, pre + 600), shown = m ? Math.round(val * outC(n) / 50) * 50 : val;
      const lost = t > H && (lose(m) || (m === S.A && S.wall) || !m), x = left ? 40 : 1240;
      k.textAlign = left ? 'left' : 'right'; k.textBaseline = 'alphabetic';
      const nm = m ? m.name : D.battle[S.hurt > 0 ? 'you' : 'opp'].name; let fs = 21; k.font = `800 ${fs}px Orbitron`; while (k.measureText(nm.toUpperCase()).width > 440) k.font = `800 ${--fs}px Orbitron`;
      k.fillStyle = '#fff'; k.fillText(nm.toUpperCase(), x, BOT - 92);
      k.font = `900 ${n >= 1 ? 66 : 60}px Orbitron`; k.lineWidth = 7; k.lineJoin = 'round'; k.strokeStyle = 'rgba(1, 6, 12, .9)'; const s = n >= 1 || !m ? String(val) : String(Math.min(shown, val));
      k.strokeText(s, x, BOT - 24); k.fillStyle = lost ? RED : '#fff'; k.shadowColor = me; k.shadowBlur = 18; k.fillText(s, x, BOT - 24); k.shadowBlur = 0;
      const nw = k.measureText(s).width; k.font = '700 17px Orbitron'; k.fillStyle = me; k.fillText(m ? (def ? 'DEF' : 'ATK') : 'LP', left ? x + nw + 14 : x - nw - 14, BOT - 26);
      if (lost) { k.fillStyle = `rgba(40, 0, 8, ${.5 * seg(t, H, H + 260)})`; k.fillRect(-60, TOP, 1400, BOT - TOP); }
      k.restore();
      k.beginPath(); shape.forEach((p, i) => k[i ? 'lineTo' : 'moveTo'](...p)); k.closePath(); k.strokeStyle = me; k.lineWidth = 3; k.stroke(); k.restore();
    }
    const pieces2 = (() => { let out = [[[0, 0], [1, 0], [1, 1], [0, 1]]]; for (let i = 0; i < 7; i++) out = out.flatMap(p => cut(p, .5 + (rnd(51, i) - .5) * .6, .5 + (rnd(51, i, 1) - .5) * .6, rnd(51, i, 2) * Math.PI)); return out; })();
    return {
      hit: H, kill, lpAt: H + 640, lpDur: 500, end: Math.max(kill + (S.killA || S.killB ? 640 : 160), H + (S.dmg ? 1160 : 700)), dmgAt: H + 90, stop: 100,
      sounds: [...(S.flip ? [[0, 'flip.wav']] : []), [pre, 'cyber_whoosh.mp3'], [pre + 250, 'cyber_select.mp3', .7], [pre + 600, 'cyber_click.mp3', .8], [H - 60, S.direct ? 'directattack.wav' : 'attack.wav'], [H, 'pack_boom.wav', .6 + weight() * .4, 1.1 - weight() * .3], ...(S.wall ? [[H, 'pack_clank.wav']] : []), ...(S.killA || S.killB ? [[H + 90, 'pack_sp.wav', .6], [kill, 'destroyed.wav']] : [])],
      dim: t => .62 * env(t, pre, pre + 200, close, close + 240),
      world(t) {
        for (const m of [S.B, S.A]) if (m) {
          const dead = m === S.A ? S.killA : S.killB, el = m === S.A ? (S.B || S.A).el : S.A.el;
          if (dead && t >= kill) wreck('shatter', m.img, home(m), t - kill, -m.side, el);
          else { const [img, p] = m === S.B ? flipPose(home(m), t) : [m.img, home(m)]; card(img, p, { glow: .9 * env(t, pre, pre + 160, close, close + 200), color: m.side > 0 ? CY : MG }); }
        }
      },
      top(t) {
        if (t < pre || t > close + 200) return;
        const i = outC(seg(t, pre, pre + 240)), o = inC(seg(t, close, close + 180)), bk = inOut(seg(t, H - 200, H - 80)), da = inC(seg(t, H - 80, H)), sgn = atkLeft ? 1 : -1;
        const push = t < H ? -44 * bk + 124 * da : 0; // the attacker's half draws back, then rams
        const won = S.killA === S.killB ? 0 : (S.killB ? sgn : -sgn), held = S.wall ? -sgn : 0, af = outC(seg(t, H, H + 200));
        const div = 640 + sgn * (t < H ? 80 * da : 80 * (1 - af)) + (won * 190 + held * 120 + (S.direct ? sgn * 170 : 0)) * af;
        // The gap between the halves.
        const lx = v => div + LEAN / 2 - LEAN * v, draw = left => {
          const slide = (left ? -1 : 1) * 760 * ((1 - i) + o), dx = slide + (left === atkLeft ? (t < H - 80 ? sgn * push : 0) : 0), m = left ? L : R;
          panel(left, div, dx, t);
          const broken = lose(m) && t > H + 90, smashed = !m && S.final && t > H + 60;
          if (!broken && !smashed) return g.drawImage(buf, 0, 0);
          if (broken) { // cut in two, corner to corner
            const e = outC(seg(t, H + 90, H + 620)), cx = left ? div / 2 : (div + 1280) / 2, a = 1 - seg(t, H + 460, H + 640);
            for (const [k, pts] of [[-1, [[cx + 330, -400], [cx - 330, 1200], [-900, 1200], [-900, -400]]], [1, [[cx + 330, -400], [cx - 330, 1200], [2200, 1200], [2200, -400]]]]) { g.save(); g.globalAlpha = a; g.translate(k * 26 * e, k * 70 * e); g.beginPath(); pts.forEach((p, n) => g[n ? 'lineTo' : 'moveTo'](...p)); g.clip(); g.drawImage(buf, 0, 0); g.restore(); }
            add(() => { const c = env(t, H + 60, H + 95, H + 130, H + 340); line([[cx + 100, 200 - 40], [cx - 82, BOT + 34]], rgba('#ffffff', c), 9 * c); });
          } else for (const [n, p] of pieces2.entries()) {
            const s = (t - H - 60) / 1000, x0 = left ? 0 : div - 60, w = left ? div + 60 : 1340 - div, pts = p.map(([u, v]) => [x0 + u * w, TOP - 4 + v * (BOT - TOP + 8)]), [mx, my] = mid(pts), e = 1 - Math.exp(-3 * s);
            g.save(); g.globalAlpha = 1 - seg(t, H + 380, H + 640); g.translate(mx + (mx - x0 - w / 2) * .8 * e, my + (my - 400) * .9 * e + 420 * s * s); g.rotate((rnd(53, n) - .5) * 2.4 * s); g.translate(-mx, -my); g.beginPath(); pts.forEach((q, j) => g[j ? 'lineTo' : 'moveTo'](...q)); g.clip(); g.drawImage(buf, 0, 0); g.restore();
          }
        };
        draw(!atkLeft); draw(atkLeft);
        add(() => {
          const c = S.A.el, a = i * (1 - o), flare = t > H ? 1 - seg(t, H, H + 300) : .3 + .7 * da;
          if (a > .98) for (let n = 0; n < 2; n++) bolt([lx(0), TOP], [lx(1), BOT], (t / 45 | 0) * 3 + n, n ? '#ffffff' : c.a, 2 + 5 * flare, a * (.6 + .4 * flare), 20);
          impact((t - H) * .9, div, 403, c, 0, 9e3, 2.1);
          if (S.wall) hexShield(div - sgn * 10, 403, t - H, CY);
          if (t > H && !S.wall) burst((t - H) / 1000, { x: div, y: 403, jy: 380, jx: 60, n: 60, speed: 900, spread: 1.6, dir: atkLeft ? 0 : Math.PI, life: .6, size: 4, shape: 'streak', colors: [c.a, c.b, c.c], seed: 55 });
        });
      },
    };
  }

  // ---------------------------------------------------------------- what follows every hit
  // The damage: struck out of the impact, flown to the LP it comes off.
  const LPXY = { you: [220, 676], opp: [1030, 78] };
  function damage(t) {
    const d = S.fx; if (!S.dmg || d.plain) return;
    const u = t - d.dmgAt, fly = d.lpAt - d.dmgAt; if (u < 0 || u > fly + 80) return;
    const [hx, hy] = opt.style === 'B' ? [640, 400] : S.hurt === -S.side ? target() : P(S.A.x, S.A.y, 40), [lx, ly] = LPXY[S.hurt > 0 ? 'you' : 'opp'];
    const k = inC(seg(u, fly - 190, fly)), pop = outBack(seg(u, 0, 150)), w = weight();
    const x = lerp(hx, lx, k), y = lerp(hy - 34 * outC(seg(u, 0, 200)), ly, k), size = lerp(40, 82, w) * pop * (1 - .55 * k);
    g.save(); g.translate(x, y); g.transform(1, 0, -.12, 1, 0, 0); g.font = `900 ${size}px Orbitron`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.lineJoin = 'round'; g.globalAlpha = 1 - seg(u, fly, fly + 80);
    const s = `-${S.dmg}`; g.strokeStyle = 'rgba(20, 0, 8, .92)'; g.lineWidth = size * .2; g.strokeText(s, 0, 0); g.fillStyle = CY; g.fillText(s, -2.5, 0); g.fillStyle = MG; g.fillText(s, 2.5, 0); g.fillStyle = u < 90 ? '#fff' : '#ff5c78'; g.fillText(s, 0, 0); g.restore();
    add(() => { if (k > 0) dot(x, y, 90 * k, RED, .5); });
  }
  function cam(t) { // shake, and a push in on the last blow
    if (opt.reduced === 'on') return { x: 0, y: 0, z: 1 };
    const d = S.fx, w = weight();
    if (d.plain) { if (!S.direct) return { x: 0, y: 0, z: 1 }; const s = t - d.lpAt, a = s > 0 && s < 450 ? 14 * (1 - s / 450) : 0; return { x: Math.sin(s / 11) * a, y: Math.cos(s / 14) * a * .7, z: 1 }; }
    const s = t - d.hit, dur = 220 + 300 * w, a = s >= 0 && s < dur ? (4 + 17 * w) * (1 - s / dur) ** 1.6 : 0;
    const z = 1 + (S.final ? .1 : .035) * env(t, d.hit - 220, d.hit, d.hit + 60, d.hit + 420);
    return { x: (S.ux * .8 + Math.sin(s / 9) * .7) * a * Math.cos(s / 17), y: (S.uy * .8 + Math.cos(s / 12) * .7) * a * Math.cos(s / 15), z };
  }

  // ---------------------------------------------------------------- one frame
  let els = {};
  // Hit-stop: at the hit the motion holds for `stop` ms, then goes on.
  const motion = real => { const h = S.fx.hit, s = S.stop; return real < h ? real : real < h + s ? h : real - s; };
  const total = () => S.fx.end + S.stop;
  const real = t => (t >= S.fx.hit ? t + S.stop : t); // when motion time `t` is seen
  function clear(c) { c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, c.canvas.width, c.canvas.height); c.setTransform(dpr, 0, 0, dpr, 0, 0); c.globalAlpha = 1; c.globalCompositeOperation = 'source-over'; }
  function draw(ms) {
    const t = motion(ms), f = S.fx, c = cam(ms > f.hit && !f.plain ? ms - S.stop * .4 : t), t2 = t;
    const tr = `translate(${c.x}px, ${c.y}px) scale(${c.z})`;
    els.wrap.style.transform = tr; els.bg.style.transform = `translate(${c.x}px, ${c.y}px) scale(${c.z + .04})`;
    g = W; clear(W);
    W.translate(CX + c.x, CY0 + c.y); W.scale(c.z, c.z); W.translate(-CX, -CY0);
    if (f.dim) { W.fillStyle = `rgba(0, 5, 12, ${f.dim(t)})`; W.fillRect(-200, -200, 1700, 1200); }
    f.world(t);
    if (!f.plain) { if (S.killB) toGrave(S.B, t - f.kill - 230); if (S.killA) toGrave(S.A, t - f.kill - 230); }
    g = T; clear(T);
    f.top?.(t);
    if (!f.plain) {
      const s = ms - f.hit, w = weight(), soft = opt.reduced === 'on' ? .15 : 1;
      if (s >= 0) add(() => { T.fillStyle = `rgba(255, 255, 255, ${soft * (S.final ? .55 : .1 + .4 * w) * (1 - seg(s, 0, S.final ? 320 : 130))})`; T.fillRect(0, 0, 1280, 800); });
      // Your own LP hit: the edges of the screen go red.
      if (S.hurt > 0) { const a = env(t2, f.hit, f.hit + 60, f.hit + 160, f.hit + 700) * (.35 + .5 * w), gr = T.createRadialGradient(640, 400, 420, 640, 400, 800); gr.addColorStop(0, 'rgba(255, 30, 60, 0)'); gr.addColorStop(1, `rgba(255, 30, 60, ${a})`); T.fillStyle = gr; T.fillRect(0, 0, 1280, 800); }
      damage(t);
      if (S.final) { // the last blow: the picture tears
        const a = opt.reduced === 'on' ? 0 : env(t, f.lpAt - 60, f.lpAt, f.lpAt + 200, f.lpAt + 420);
        if (a > 0) for (let i = 0; i < 9; i++) { T.fillStyle = rgba(i % 2 ? CY : RED, a * .3 * rnd(t / 40 | 0, i)); T.fillRect(0, rnd(t / 40 | 0, i, 1) * 800, 1280, 2 + rnd(t / 40 | 0, i, 2) * 16); }
      }
    }
    // The HUD: LP counting down, the box knocked as the number lands.
    for (const who of ['you', 'opp']) {
      const hit = S.hurt && (S.hurt > 0) === (who === 'you'), from = S.lp0[who], k = hit ? seg(t, f.lpAt, f.lpAt + f.lpDur) : 0, now = Math.max(0, from - S.dmg * (hit ? k : 0)), e = els[who];
      e.lp.textContent = fmt(now); e.bar.style.setProperty('--pct', `${now / D.battle[who].max * 100}%`);
      const j = hit && !f.plain && opt.reduced !== 'on' ? env(t, f.lpAt - 10, f.lpAt, f.lpAt, f.lpAt + 280) * (6 + 12 * weight()) : 0;
      e.box.style.transform = j ? `translate(${Math.sin(t / 10) * j}px, ${Math.cos(t / 13) * j * .5}px)` : '';
      e.lp.style.color = hit && k > 0 && (k < 1 || now === 0) ? RED : '';
    }
    for (const [m, dead] of [[S.A, S.killA], [S.B, S.killB]]) if (m?.plate) m.plate.style.opacity = dead ? (t >= f.kill ? 0 : 1 - seg(t, 0, 80)) : (t < 80 ? 1 - t / 80 : seg(t, f.end - 200, f.end)) * (m === S.B && S.flip && t < 300 ? 0 : 1);
  }

  // ---------------------------------------------------------------- building the scene
  let building = 0;
  async function build() {
    const mine = ++building; stop();
    const c = CAST[opt.atk], ids = [c.id, c[opt.res]].filter(Boolean);
    const want = [...ids.flatMap(id => [[`cards/${id}`, `${window.CARDS}/${id}.png`], [`art/${id}`, `${window.IMG}/cards_cropped/${id}.jpg`]]),
      ['back', `${window.TEX}/cover.png`], ['you', `${window.IMG}/duelists/${D.battle.you.portrait}`], ['opp', `${window.IMG}/duelists/${D.battle.opp.portrait}`]];
    const got = await Promise.all(want.map(async ([k, s]) => [k, typeof images[k] === 'object' && images[k].width ? images[k] : await load(s)]));
    if (mine !== building) return;
    for (const [k, i] of got) images[k] = i;
    S = outcome();
    S.lp0 = { you: D.battle.you.lp, opp: D.battle.opp.lp };
    if (S.final) S.lp0[S.hurt > 0 ? 'you' : 'opp'] = Math.min(1500, S.dmg - 100);

    // The duel, as the battle mockup draws it, with these monsters on it.
    const keep = D.battle, row = (sd, m, n) => { const r = [null, null, null, null, null]; if (m) r[(m.x / 106) + 2] = [m === S.B && S.flip ? 'back' : m.id, m.def ? 'def' : 'atk', 'fx-mon']; if (!S.direct) r[n] = sd > 0 ? [38033121, 'atk'] : [17358176, 'atk']; else if (sd === S.side) r[n] = [38033121, 'atk']; return r; };
    for (const id in M) D.fieldStats[id] = [M[id][1], M[id][2], M[id][4], M[id][5]];
    const info = M[S.A.id], my = S.side > 0 ? S.A : S.B, his = S.side > 0 ? S.B : S.A;
    D.battle = { ...keep, phase: 'BP', handFocus: -1, actions: [], damage: 0, oppMon: row(-1, his, 0), youMon: row(1, my, 4),
      detail: { id: S.A.id, name: info[0], attr: info[1], race: info[2], level: info[3], atk: info[4], def: info[5], text: info[6] }, ribbon: [['a', 'Select'], ['y', 'Log']] };
    const run = D.runNormal, sigils = run.sigils; run.sigils = []; // no boosts: the plates match the battle
    const host = $('host');
    host.innerHTML = SCREENS.battle(); D.battle = keep; run.sigils = sigils;
    host.classList.toggle('bright', opt.bg === 'bright');
    const scr = host.querySelector('.scr');
    dpr = Math.min(2, Math.max(1, (window.devicePixelRatio || 1) * $('stage').clientWidth / 1280));
    [W, T] = ['fx-world', 'fx-top'].map(id => { const e = mk(1280 * dpr, 800 * dpr); e.id = id; e.className = 'fxc'; scr.append(e); return e.getContext('2d'); });
    els = { wrap: scr.querySelector('.field-wrap'), bg: scr.querySelector('.arena-bg') };
    for (const who of ['you', 'opp']) { const box = scr.querySelector(`.hud-${who}`); els[who] = { box, lp: box.querySelector('.lp'), bar: box.querySelector('.lpbar i') }; }
    // The fighting cards are drawn on the canvas, so theirs here are hidden.
    for (const m of [S.A, S.B]) if (m) { const z = scr.querySelector(`.r-${m.side > 0 ? 'you' : 'opp'}-mon`).querySelectorAll('.z-mon')[m.x / 106 + 2]; z.querySelector('.card').style.visibility = 'hidden'; m.plate = z.querySelector('.stat-plate'); }

    S.fx = { 0: today, A: clash, B: showdown, C: elemental, D: vision }[opt.style]();
    S.stop = opt.reduced === 'on' ? 0 : S.final && !S.fx.plain ? 240 : S.fx.stop || 0;
    $('seek').max = Math.ceil(total());
    $('hit').style.left = `${S.fx.hit / total() * 100}%`; $('hit').textContent = `hit ${Math.round(S.fx.hit)}`;
    const now = 700 + (S.killA || S.killB ? 350 : 0) + (S.dmg ? 800 : 0);
    $('log').innerHTML = `${STYLES[opt.style]} <b>·</b> ${S.A.name} (${S.A.atk}) → ${S.B ? `${S.B.name} (${S.inDef ? `DEF ${S.B.dfn}` : S.B.atk})` : 'direct attack'} <b>·</b> ${Math.round(total())} ms in all, today ${now} ms <b>·</b> ${[S.killA && 'attacker destroyed', S.killB && 'target destroyed', S.dmg && `${S.dmg} damage`].filter(Boolean).join(', ')}`;
    seek(0);
  }

  // ---------------------------------------------------------------- playing
  let pos = 0, playing = false, last = 0, due = [], raf = 0, playingSounds = [];
  function seek(ms) { pos = ms; $('seek').value = ms; $('time').textContent = `${Math.round(ms)} / ${Math.round(total())} ms`; draw(ms); }
  function stop() { playing = false; cancelAnimationFrame(raf); $('pause').textContent = 'Resume'; playingSounds.forEach(a => a.pause()); playingSounds = []; }
  const queueSounds = from => { due = [...S.fx.sounds, ...(S.dmg && !S.fx.plain ? [[S.fx.lpAt, 'damage.wav']] : [])].map(([t, ...r]) => [real(t), ...r]).filter(s => s[0] >= from).sort((a, b) => a[0] - b[0]); };
  function sound([, name, gain = 1, rate = 1]) {
    if (opt.sound !== 'on') return;
    const a = new Audio(SND + name); a.preservesPitch = false; a.playbackRate = clamp(rate * Math.max(.5, +opt.speed), .25, 4); a.volume = clamp(opt.vol * gain);
    playingSounds.push(a); a.play().catch(() => {});
  }
  function resume() {
    if (!S) return; if (pos >= total()) pos = 0;
    cancelAnimationFrame(raf); playing = true; last = performance.now(); queueSounds(pos); $('pause').textContent = 'Pause'; raf = requestAnimationFrame(tick);
  }
  function play() { if (freezeAt !== null || !S) return; stop(); pos = 0; resume(); }
  function tick(now) {
    if (!playing) return;
    pos += Math.min(60, now - last) * +opt.speed; last = now;
    while (due.length && due[0][0] <= pos) sound(due.shift());
    if (pos >= total() + (opt.loop === 'on' ? 500 : 0)) { seek(total()); if (opt.loop === 'on') return play(); playing = false; $('pause').textContent = 'Resume'; return; }
    seek(Math.min(pos, total())); if (pos > total()) $('seek').value = total();
    raf = requestAnimationFrame(tick);
  }
  $('play').onclick = play;
  $('pause').onclick = () => (playing ? stop() : resume());
  $('seek').oninput = e => { stop(); seek(+e.target.value); };
  addEventListener('keydown', e => {
    if (e.target.tagName === 'INPUT' && e.key.startsWith('Arrow')) return;
    if (e.key === 'r') play();
    else if (e.key === ' ') { e.preventDefault(); $('pause').click(); } else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') { if (!S) return; stop(); seek(clamp(pos + (e.key === 'ArrowLeft' ? -16 : 16), 0, total())); }
  });
  function fit() { $('host').style.transform = `scale(${$('stage').clientWidth / 1280})`; }
  addEventListener('resize', fit); fit();

  // For battle_fx_shoot.py.
  window.LAB = { set: async o => { Object.assign(opt, o); await build(); }, seek: ms => seek(Math.min(ms, total())), info: () => ({ hit: S.fx.hit, stop: S.stop, end: total(), kill: S.killA || S.killB ? real(S.fx.kill) : null, lpAt: S.dmg ? real(S.fx.lpAt) : null }) };
  Promise.all(['900 20px Orbitron', '700 20px Orbitron', '800 20px Orbitron'].map(f => document.fonts.load(f))).then(build).then(() => {
    if (freezeAt !== null) seek(Math.min(freezeAt, total())); else play();
    document.documentElement.dataset.ready = '1';
  }).catch(e => { $('log').textContent = `Can't show the lab: ${e.message}. It needs the art (see the README) and make_cards.py's cards.`; });
}());
