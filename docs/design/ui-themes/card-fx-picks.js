// What was chosen in the card effects lab (card-fx.html), and the ideas made
// from those choices: the ace entrance, discard, ATK / DEF and equip scenes.
// Each is effect: { key: [name, note, make(case), cases] }.
window.CARD_FX_PICKS = kit => {
  const { EL, CY, RED, clamp, lerp, seg, outC, inC, inOut, outBack, env, rnd, rgba, P, images, dot, add, poly, line, burst, ring, star, card, wreck } = window.FXC;
  const { G, K, ID, BOARD, FACE, at, lie, hand, lerpPose, img, turned, mid3, zoneGlow, gate, land, tag, frame, plate, onPile, cutin, ST } = kit, { cracks, wave } = window.CARD_FX_IDEAS.shared;
  const PI = Math.PI, TAU = PI * 2, W = '#ffffff';

  // ---------------------------------------------------------------- ATK / DEF
  // The plate, with a colour for each number.
  function plate2(s, atk, def, ca, cd) {
    const q = at(s), [x, y] = P(q.x, q.y + 64, 1), g = G(), n = v => String(Math.round(v)), idle = '#e6fbff';
    g.save(); g.fillStyle = 'rgba(2, 14, 20, .92)'; g.fillRect(x - 41, y - 8, 82, 16); g.strokeStyle = ca || cd || (q.side > 0 ? 'rgba(25, 240, 255, .45)' : 'rgba(255, 43, 214, .5)'); g.lineWidth = 1; g.strokeRect(x - 41, y - 8, 82, 16);
    g.font = "12px 'Share Tech Mono'"; g.textBaseline = 'middle'; const L = n(atk), w = g.measureText(`${L}/${n(def)}`).width, x0 = x - w / 2, wl = g.measureText(L).width, ws = g.measureText('/').width;
    g.textAlign = 'left'; g.fillStyle = ca || idle; g.fillText(L, x0, y + 1); g.fillStyle = idle; g.fillText('/', x0 + wl, y + 1); g.fillStyle = cd || idle; g.fillText(n(def), x0 + wl + ws, y + 1); g.restore();
  }
  // One large number with its name to the left and which way it went.
  function big(name, v, x, y, size, dir, a) {
    if (a <= .02) return; const g = G(), col = dir ? (dir > 0 ? K.life.a : RED) : W; g.save(); g.globalAlpha = clamp(a); g.textBaseline = 'middle'; g.textAlign = 'center'; g.lineJoin = 'round'; g.strokeStyle = 'rgba(2, 8, 12, .94)';
    g.font = `900 ${size}px Orbitron`; const w = g.measureText('0000').width / 2; g.lineWidth = size * .24; g.strokeText(v, x, y); g.fillStyle = col; g.fillText(v, x, y);
    g.textAlign = 'right'; g.font = `800 ${size * .38}px Orbitron`; g.lineWidth = size * .16; g.strokeText(name, x - w - size * .14, y); g.fillStyle = W; g.fillText(name, x - w - size * .14, y);
    if (dir) { const X = x + w + size * .36, h = size * .24 * dir, b = size * .22; poly([[X - b, y + h], [X + b, y + h], [X, y - h]], col); } g.restore();
  }
  // Numbers off one monster, from [atk, def] to [atk, def]: only what changed.
  function change(t, s, id, was, now, { size = 36, mid, white, el } = {}) {
    const d = [Math.sign(now[0] - was[0]), Math.sign(now[1] - was[1])], swap = was[0] === now[1] && was[1] === now[0] && d[0], two = d[0] && d[1], q = at(s), [x, y] = P(q.x - (mid ? 34 : 0), q.y + 64, 1), k = outBack(seg(t, 0, 180)) * (1 - inOut(seg(t, 860, 1020)));
    const e = [inOut(seg(t, 240, 600)), inOut(seg(t, two && !swap ? 380 : 240, two && !swap ? 740 : 600))], val = i => Math.round(lerp(was[i], now[i], e[i]) / 10) * 10, up = d[0] + d[1], col = up > 0 ? K.life.a : up < 0 ? RED : CY, beat = .05 * Math.abs(Math.sin(seg(t, 0, 760) * PI * 3)) * Math.sign(up);
    card(img(id), lie(s, 0, { s: 1 + beat }), { glow: k, color: el || col, white });
    // While it counts, which way it goes; at rest, how it compares with the printed value.
    const c = i => { const n = e[i] > 0 && t < 1020 ? d[i] : Math.sign((e[i] > 0 ? now : was)[i] - ST[id][i]); return n ? (n > 0 ? K.life.a : RED) : undefined; }; if (swap) plate2(s, e[0] < .5 ? was[0] : now[0], e[0] < .5 ? was[1] : now[1], e[0] < .5 ? undefined : c(0), e[0] < .5 ? undefined : c(1)); else plate2(s, val(0), val(1), c(0), c(1)); mid?.();
    if (k <= .02) return; const row = [-1, 0].map(i => y - (two ? size * (.95 + (i === -1 ? 1.18 : 0)) : size * 1.7) * k), sz = size * k, a = k * 1.4;
    if (swap) { const m = e[0], X = size * 2.1 * Math.sin(m * PI); for (const i of [0, 1]) big(m < .08 || m > .92 ? (['ATK', 'DEF'][m > .5 ? 1 - i : i]) : '', was[i], x + (i ? -X : X), lerp(row[i], row[1 - i], m), sz, m > .5 ? d[1 - i] : 0, a); } else [0, 1].forEach(i => { if (d[i]) big(['ATK', 'DEF'][i], val(i), x, row[i], sz, e[i] > 0 ? d[i] : 0, a); });
  }
  const DM = [2500, 2100], TO = { up: [3200, 2100], down: [1800, 2100], def: [2500, 2600], both: [3000, 2600], less: [2000, 1600], split: [2900, 1900], swap: [2100, 2500] };
  const stats = c => {
    if (c === 'many') { const all = [['ym1', ID.dm], ['ym3', ID.skull], ['om1', ID.jinn], ['om3', ID.elf]]; return { board: { ym1: ID.dm, ym2: ID.celtic, ym3: ID.skull, om1: ID.jinn, om3: ID.elf, os1: 'back', yf: ID.yami }, own: all.map(q => q[0]), show: ID.yami, end: 1350, hit: 300, sounds: [[60, 'pack_rise.wav', .6, 1.6], [900, 'cyber_click.mp3', .6]], under: t => zoneGlow('yf', K.spell, env(t, 0, 120, 700, 1100)), world: t => all.forEach(([s, id], i) => change(t - i * 45, s, id, ST[id], ST[id].map(v => v + 200), { size: 23 })) }; }
    const now = TO[c] || TO.up, up = now[0] + now[1] >= DM[0] + DM[1]; return { own: ['ym1'], show: c === 'split' ? ID.dark : ID.dm, end: 1250, hit: 300, sounds: [[60, c === 'swap' ? 'cyber_whoosh.mp3' : up ? 'pack_rise.wav' : 'pack_sp.wav', .6, up ? 1.6 : .8], [900, 'cyber_click.mp3', .6]], world: t => change(t, 'ym1', ID.dm, DM, now) };
  };

  // ---------------------------------------------------------------- equip
  // The equip mark: a ring with a cross. `open`: the cross draws back into the
  // ring and the Equip Card's artwork shows in it.
  function mark(p, r, open, id, el, a = 1, turn = 0) {
    if (a <= 0 || r <= 1) return; const [x, y] = p, g = G(); g.save(); g.globalAlpha = clamp(a); g.beginPath(); g.arc(x, y, r + 3, 0, TAU); g.fillStyle = 'rgba(1, 8, 12, .95)'; g.fill();
    if (open > 0) { g.save(); g.globalAlpha = clamp(a * open); g.beginPath(); g.arc(x, y, r, 0, TAU); g.clip(); g.drawImage(images[`a${id}`], x - r * 1.1, y - r * 1.1, r * 2.2, r * 2.2); g.restore(); }
    g.lineCap = 'butt'; for (let i = 0; i < 4; i++) { const q = turn + i * PI / 2, l = lerp(0, r * .78, open); g.beginPath(); g.moveTo(x + Math.cos(q) * l, y + Math.sin(q) * l); g.lineTo(x + Math.cos(q) * r, y + Math.sin(q) * r); g.lineWidth = r * .24; g.strokeStyle = el.b; g.stroke(); }
    g.beginPath(); g.arc(x, y, r, 0, TAU); g.lineWidth = Math.max(2, r * .15); g.strokeStyle = el.b; g.stroke(); g.restore(); add(() => { G().beginPath(); G().arc(x, y, r + 1, 0, TAU); G().lineWidth = r * .4; G().strokeStyle = rgba(el.a, a * .35); G().stroke(); });
  }
  // Marks sit down the monster's right edge; the Equip Card wears its own.
  const slot = i => { const b = at('ym1'); return [b.x + 47, b.y - 44 + i * 42, 6]; }, own = s => { const a = at(s); return [a.x + 38 * a.side, a.y - 50 * a.side, 4]; };
  const cord = (A, B, k0, k1, wob = 0) => Array.from({ length: 26 }, (_, i) => { const k = lerp(k0, k1, i / 25); return P(lerp(A[0], B[0], k) + wob * Math.sin(k * 14), lerp(A[1], B[1], k), lerp(A[2], B[2], k) + Math.sin(k * PI) * 54); });
  const wire = (pts, el, a) => { if (a > 0) add(() => { line(pts, rgba(el.a, .35 * a), 9); line(pts, rgba(el.b, .9 * a), 2.2); }); };
  // An Equip Card already on the monster.
  const worn = (s, i, id, o) => { card(img(id), lie(s), o); mark(P(...own(s)), 11, 0, id, K.spell); return () => mark(P(...slot(i)), 17, 1, id, K.spell); };
  const equip = c => {
    const b = at('ym1'), ART = [ID.axe, ID.dark, ID.drak], base = { om1: ID.jinn, om3: ID.elf, os3: 'back', ym1: ID.dm };
    if (c === 'look') return { board: { ...base, ys3: ID.axe, ys0: ID.dark }, own: ['ym1', 'ys3', 'ys0'], art: ART, show: ID.dm, end: 1900, hit: 300, sounds: [[260, 'cyber_select.mp3', .5]],
      world(t) { const a = env(t, 260, 460, 1500, 1750); const gs = [worn('ys3', 0, ID.axe, { glow: a, color: K.spell.a }), worn('ys0', 1, ID.dark, { glow: a, color: K.spell.a })]; card(img(ID.dm), lie('ym1'), { glow: a * .6, color: CY }); frame(lie('ym1'), K.you, a, 1.06); plate2('ym1', 3900, 1900, K.life.a, RED); [['ys3', 0], ['ys0', 1]].forEach(([s, i]) => { const A = own(s), B = slot(i), k = inOut(seg(t, 260, 560)); wire(cord(A, B, 1 - k, 1), K.spell, a); if (a > 0) { const h = cord(A, B, 0, 1)[Math.floor((t / 26 + i * 9) % 26)]; add(() => dot(h[0], h[1], 14, W, a)); } }); gs.forEach(f => f()); for (const [s, n] of [['ys3', '+1000 ATK'], ['ys0', '+400 ATK / -200 DEF']]) { const [x, y] = P(at(s).x, at(s).y + 78, 2); tag(n, x, y, K.spell, a, 13); } } };
    if (c === 'lost') return { board: { ...base, ys3: ID.axe }, own: ['ym1', 'ys3'], art: ART, show: ID.axe, end: 1700, hit: 160, shake: [[160, 5]], sounds: [[150, 'destroyed.wav', .8], [420, 'cyber_popin.mp3', .6, .7]],
      world(t) { const A = own('ys3'), B = slot(0), k = inC(seg(t, 200, 460)); if (t < 160) worn('ys3', 0, ID.axe, { white: .9 * seg(t, 70, 160) }); else wreck('shatter', img(ID.axe), lie('ys3'), t - 160, 1, K.spell); const parts = () => { if (t > 60 && t < 470) wire(cord(A, B, k, 1, 10 * k), K.red, env(t, 60, 150, 440, 470));
        const m = P(...B); if (t < 460) mark(m, 17, 1 - seg(t, 300, 440), ID.axe, t > 160 ? K.red : K.spell); else { const f = seg(t, 460, 900), g = G(); for (const o of [-1, 1]) { g.save(); g.translate(m[0] + o * 26 * f, m[1] + 80 * f * f - 14 * f); g.rotate(o * 1.3 * f); g.beginPath(); g.rect(o < 0 ? -30 : 0, -30, 30, 60); g.clip(); mark([0, 0], 17, 0, ID.axe, K.red, 1 - f); g.restore(); } } burst((t - 460) / 1000, { x: m[0], y: m[1], n: 18, speed: 240, life: .4, size: 2.4, g: 500, colors: [RED, W, '#8a98a5'], seed: 12 }); };
        if (t >= 480) change(t - 480, 'ym1', ID.dm, [3500, 2100], DM, { mid: parts }); else { card(img(ID.dm), lie('ym1')); plate2('ym1', 3500, 2100, K.life.a); parts(); } } };
    const S = { more: ['ys0', ID.dark, 1, K.spell, [3500, 2100], [3900, 1900]], bad: ['os1', ID.drak, 0, K.red, DM, DM] }[c] || ['ys3', ID.axe, 0, K.spell, DM, [3500, 2100]], [s, id, i, el, was, now] = S, more = c === 'more';
    return { board: { ...base, [s]: id, ...(more ? { ys3: ID.axe } : {}) }, own: ['ym1', s, ...(more ? ['ys3'] : [])], art: ART, show: id, end: c === 'bad' ? 1650 : 1850, hit: 520, shake: [[520, 4]], sounds: [[0, 'activate.wav', .7], [510, 'equip.wav'], [720, 'cyber_click.mp3', .5]],
      world(t) {
        const A = own(s), B = slot(i), e = inOut(seg(t, 160, 520)), had = more && worn('ys3', 0, ID.axe), glow = env(t, 0, 140, 600, 900); card(img(id), lie(s, 0, { z: 20 * env(t, 0, 140, 600, 800) }), { glow, color: el.a });
        const lift = 30 * env(t, 460, 600, 640, 760), white = .7 * env(t, 510, 540, 550, 760), NUM = 640, marks = () => {
        wire(cord(A, B, 0, e), el, t > 160 ? 1 - seg(t, 760, 1150) : 0);
        add(() => { for (let n = 0; n < 2; n++) { const w = env(t, 500, 620, 860, 1100), q0 = t / 170 + n * PI; if (w > 0) line(Array.from({ length: 14 }, (_, j) => P(b.x + Math.cos(q0 + j * .16) * 58, b.y + Math.sin(q0 + j * .16) * 72, 20 + j * 4)), rgba(el.b, w * .9), 3.5); } });
        if (had) had(); mark(P(...A), 11 * outBack(seg(t, 0, 160)), 0, id, el);
        const h = cord(A, B, 0, e)[25], fly = seg(t, 160, 520); if (t > 160) { const pop = 1 + .9 * (1 - seg(t, 520, 640)) * (t > 520 ? 1 : 0), r = t < 520 ? lerp(11, 27, Math.sin(fly * PI * .5)) : lerp(17, 17 * pop, 1), m = t < 520 ? h : P(B[0], B[1], B[2] + lift); if (t < 520) add(() => dot(m[0], m[1], 60, el.b, .8)); mark(m, r, inOut(seg(t, 700, 900)), id, el, 1, (1 - e) * 7); add(() => starAt(m, 110 * outC(seg(t, 515, 590)), el.b, env(t, 512, 525, 550, 740))); }
        };
        // Then what it does: the numbers, or words if they don't change.
        if (t >= NUM && c !== 'bad') change(t - NUM, 'ym1', ID.dm, was, now, { mid: marks, white });
        else { card(img(ID.dm), lie('ym1', 0, { z: lift }), { glow: env(t, 480, 560, 900, 1300), color: el.a, white, tint: c === 'bad' ? `rgba(60, 0, 14, ${.35 * seg(t, 560, 760)})` : undefined }); plate2('ym1', ...was, more ? K.life.a : undefined); marks(); }
        if (c === 'bad') { const [x, y] = P(b.x, b.y - 74, 40); tag('CAN’T ATTACK', x, y - 14 * outC(seg(t, 760, 1100)), el, env(t, 760, 840, 1350, 1550), 14); }
      } };
  };
  const starAt = (p, r, c, a) => { if (a > 0) star(p[0], p[1], r, c, a, 3); };

  // ---------------------------------------------------------------- ace entrance
  // It leaves where it was as a meteor, the cut-in plays while it's out of
  // sight, and it comes down in its zone from that side.
  const FROM = { hand: K.you, deck: EL.light, grave: K.grave, extra: K.fusion };
  const ace = c0 => {
    const c = FROM[c0] ? c0 : 'hand', el = FROM[c], ex = c === 'extra', id = ex ? ID.champion : ID.bewd, src = { hand: hand(3), deck: lie('yd', 0, { z: 14 }), grave: lie('yg', 0, { z: 6 }), extra: lie('ye', 0, { z: 14 }) }[c], HIT = 1960, up = { ...src, x: src.x + (ex ? 90 : 0), z: 150, y: src.y - (c === 'hand' ? 60 : 10), rx: FACE, s: 1.15 };
    const S = mid3(up), sx = S[0], out = [lerp(sx, 640, .2), -190], [zx, zy] = P(0, 80, 10), inn = [lerp(sx, 640, c === 'hand' ? -2.2 : -.1), -190];
    const trail = (e, A, B, big) => add(() => { for (let i = 18; i >= 0; i--) { const q = clamp(e - i * .03 * (.6 + e)), x = lerp(A[0], B[0], q), y = lerp(A[1], B[1], q); dot(x + (rnd(e * 40 | 0, i) - .5) * 8, y, big * (i < 2 ? .5 : 1 - i / 21), i < 2 ? W : i % 3 === 0 ? EL.fire.a : i % 3 === 1 ? el.a : el.b, (i < 2 ? 1 : .55) * (1 - i / 20)); } });
    return { board: BOARD, own: ['ym2'], hand: c === 'hand' ? 3 : [], handSet: c === 'hand' ? { 3: id } : {}, art: [id], show: id, end: 3000, hit: HIT, marks: [[330, 'leaves'], [HIT, 'lands']], shake: [[330, 6], [HIT, 22]], flash: [[HIT, .55]], sounds: [[0, 'pack_rise.wav', .6, 1.3], [310, 'cyber_whoosh.mp3', 1, .8], [620, 'pack_roar.wav', .9], [1640, 'cyber_whoosh.mp3', 1, .7], [HIT, 'pack_boom.wav', 1, .75], [HIT + 20, 'summon.wav']], dim: t => .6 * env(t, 0, 200, HIT, HIT + 600),
      under(t) { if (c === 'grave') gate(318, 80, 64 * outC(seg(t, 0, 200)) * (1 - inC(seg(t, 420, 640))), el, 1, t, 9); else if (c !== 'hand') add(() => ring(src.x, src.y, 14, 110 * outC(seg(t, 260, 620)), el.a, 4, t > 260 ? 1 - seg(t, 300, 620) : 0)); add(() => ring(0, 80, 1, lerp(210, 46, inC(seg(t, 1500, HIT))), el.a, 3, env(t, 1500, 1640, HIT - 30, HIT))); cracks(0, 80, 330 * outC(seg(t, HIT, HIT + 110)), EL.fire, env(t, HIT - 5, HIT + 10, HIT + 250, HIT + 900), 7, 15); },
      world(t) {
        if (t < 330) { const e = outC(seg(t, 0, 230)), p = lerpPose(src, up, e); let im = img(id); if (c === 'deck' || ex) { const q = turned(id, p, inOut(seg(t, 60, 260))); im = q[0]; card(im, q[1], { glow: e, color: el.a, white: inC(seg(t, 200, 330)) }); } else card(im, p, { glow: e, color: el.a, white: inC(seg(t, 200, 330)), tint: c === 'grave' ? rgba(K.grave.d, .8 * (1 - e)) : undefined }); }
        if (t >= HIT - 20) card(img(id), lie('ym2'), { white: 1 - seg(t, HIT + 20, HIT + 350), glow: 1 - seg(t, HIT + 300, HIT + 850), color: EL.fire.a });
        burst((t - HIT) / 1000, { x: zx, y: zy, n: 46, speed: 760, dir: -PI / 2, spread: 2.4, life: .9, size: 4, shape: 'rock', g: 1300, colors: ['#5d6b78', '#8a98a5', EL.fire.a], seed: 6 }); if (t > HIT - 5) starAt([zx, zy], 330 * outC(seg(t, HIT - 5, HIT + 80)), el.a, env(t, HIT - 10, HIT + 5, HIT + 60, HIT + 280)); wave(t - HIT, 0, 80, 460, EL.fire, 1, 7); wave(t - HIT - 90, 0, 80, 380, el, .8, 4); land(t - HIT, 'ym2', el, 2); plate('ym2', id, seg(t, HIT + 420, HIT + 560));
      },
      top(t) {
        const u = (t - 540) * 1.25; if (t > 310 && t < 620) trail(seg(t, 310, 600) ** 1.6, S, out, 66);
        if (u > 0) cutin(u, id, ex ? ['GAIA THE', 'DRAGON CHAMPION'] : ['BLUE-EYES', 'WHITE DRAGON'], ex ? 7 : 8, ST[id], el.a);
        if (t > 1600 && t < HIT) trail(seg(t, 1600, HIT) ** 1.7, inn, [zx, zy], 90);
      } };
  };

  // ---------------------------------------------------------------- discard
  const discard = c => {
    const L = c === 'three' ? [[1, ID.sangan], [2, ID.kuriboh], [3, ID.celtic]] : [[2, ID.kuriboh]], last = (L.length - 1) * 130, g0 = lie('yg', 0, { z: 52, rz: .5 });
    return { hand: L.map(q => q[0]), handUntil: L.map((_, i) => i * 130 || -1), handSet: Object.fromEntries(L), show: ID.kuriboh, end: 1150 + last, hit: 400, sounds: L.flatMap((_, i) => [[i * 130, 'cyber_whoosh.mp3', .6, 1.3 + i * .06], [i * 130 + 640, 'carddrop.wav', .8]]),
      under: t => gate(318, 80, 64 * outC(seg(t, 160, 380)) * (1 - inC(seg(t, 780 + last, 980 + last))), K.grave, 1, t, 9),
      world(t) { L.forEach(([k, id], i) => { const u = t - i * 130; if (u < 0 || u >= 760) return; let p; if (u < 400) { const e = inOut(seg(u, 0, 400)); p = lerpPose(hand(k), g0, e, 140); p.rz += (1 - e) * e * 5 - TAU * e; p.ry = Math.sin(e * PI) * .9; } else { const e = inC(seg(u, 410, 760)); p = { ...g0, z: lerp(52, 6, e), rz: .5 - 2.4 * e, s: 1 - .9 * e }; } card(img(id), p, { tint: rgba(K.grave.d, .75 * seg(u, 80, 720)) }); });
        add(() => { for (let i = 0; i < 20; i++) { const st = 300 + rnd(24, i) * (420 + last), k = seg(t, st, st + 420); if (k > 0 && k < 1) { const [x, y, s] = P(318 + (rnd(24, i, 1) - .5) * 90, 80 + (rnd(24, i, 2) - .5) * 90, k * 100); dot(x + Math.sin(k * 6 + i) * 8, y, 17 * s, K.grave.a, .5 * Math.sin(k * PI)); } } }); if (t > 880 + last) onPile('yg', L[L.length - 1][1], .01 + seg(t, 880 + last, 1090 + last)); } };
  };

  return {
    boss: { ace: ['Cut-in and meteor', 'The card lights up where it is and shoots off the top of the screen. The cut-in plays while it’s gone, then it comes down from the same side and cracks the field. The trail’s colour says where it came from.', ace, { hand: 'From the hand', deck: 'From the Deck', grave: 'From the Graveyard', extra: 'From the Extra Deck' }] },
    discard: { flicksink: ['Flick and sink', 'It’s flicked out of the hand and tumbles over, then the Graveyard opens and pulls it down like any other card sent there. Several share one opening.', discard, { one: 'One card', three: 'Three cards' }] },
    stats: { both: ['Big numbers', 'Only what changed jumps off the card: ATK, DEF or both, each in its own colour. With both, ATK counts first and DEF just after. Swapped values trade places. A change to many monsters uses smaller numbers.', stats, { both: 'Both raised', less: 'Both lowered', split: 'ATK up, DEF down', swap: 'Swapped', up: 'ATK raised', down: 'ATK lowered', def: 'DEF raised', many: 'Yami: many at once' }] },
    equip: { mark: ['Cord and mark', 'The equip mark rides the cord to the monster, stamps on, and opens to show the Equip Card’s artwork. The mark stays on as a badge, one for each Equip Card, and the cord fades. Point at the monster and the cords come back.', equip, { first: 'Equipped', more: 'A second one', bad: 'By the opponent', look: 'Pointing at it', lost: 'Equip Card lost' }] },
  };
};
// The chosen idea for each effect; any after it are kept for single cards.
window.CARD_FX_CHOSEN = {
  normal: ['drop'], tribute: ['crush'], special: ['gate'], flip: ['snap'], set: ['lock'], fusion: ['vortex'], ritual: ['stars'], token: ['pop'], boss: ['ace'],
  spell: ['stand'], trap: ['snap'], effect: ['bolt'], chain: ['links'], negate: ['stamp'], target: ['reticle'], equip: ['mark'], field: ['wave'], stats: ['both'], position: ['shield'], control: ['strings'],
  destroy: ['shatter'], hole: ['swallow'], raigeki: ['fork'], mirror: ['burst'], st: ['twister', 'cut'], tokenbreak: ['pop'],
  togy: ['sink'], discard: ['flicksink'], revive: ['ankh'], tohand: ['spring'], banish: ['erase'], todeck: ['shuffle'], draw: ['arc'], burn: ['fireballs'], heal: ['stream'],
};
