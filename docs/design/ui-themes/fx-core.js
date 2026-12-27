// What the effects labs draw with (battle-fx.js, card-fx.js): the field's
// camera, particles, and cards in 3D that bend, shatter and burn. Everything is
// worked out from the time alone, as ui/src/screens/pack_fx.rs does it.
window.FXC = (function () {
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
  let g, dpr = 1; // the canvas being drawn on, and its pixels to one of the stage's
  const use = (canvas, ratio = dpr) => { g = canvas; dpr = ratio; return g; };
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

  return { EL, CY, MG, RED, clamp, lerp, seg, outC, inC, inOut, outBack, env, spring, rnd, rgba, fmt, P, CX, CY0, CW, CH, mk, images, load, dot, add, poly, line, burst, stream, ring, bolt, star, hexShield, at, tri, outline, card, cut, mid, glass, strips, grid, wreck, use };
}());
