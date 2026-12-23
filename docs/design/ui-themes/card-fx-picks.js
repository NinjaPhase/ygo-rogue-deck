// What was chosen in the card effects lab (card-fx.html), and the ideas made
// from those choices: the ace entrance, discard, ATK / DEF and equip scenes.
// Each is effect: { key: [name, note, make(case), cases] }.
window.CARD_FX_PICKS = kit => {
  const { EL, CY, RED, clamp, lerp, seg, outC, inC, inOut, outBack, env, rnd, rgba, P, images, dot, add, poly, line, burst, ring, bolt, star, card, wreck } = window.FXC;
  const { G, K, ID, BOARD, FACE, at, lie, hand, lerpPose, img, turned, mid3, zoneGlow, gate, land, tag, frame, plate, onPile, cutin, ST } = kit, SH = window.CARD_FX_IDEAS.shared, { cracks, wave } = SH;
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
  // A monster wears one badge however many Equip Cards it has. One: its
  // artwork. More: how many, in a ring with a piece for each, yours (green)
  // down the left and the opponent's (red) down the right.
  const M = 'ym2', B = (() => { const b = at(M); return [b.x + 47, b.y - 44, 6]; })(), RIM = s => { const a = at(s); return [a.x, a.y - 30 * a.side, 4]; };
  const side = q => (q[0][0] === 'y' ? K.spell : K.red);
  // `on`: [zone, card, ..., how much of it is there (1)].
  function badge(on, o = {}) {
    const parts = on.map(q => [side(q), q[4] ?? 1]).filter(q => q[1] > .01), sum = parts.reduce((a, q) => a + q[1], 0), [x, y] = o.p || P(...B), r = (o.r || (parts.length > 1 ? 20 : 17)) * (o.pop || 1), g = G(), a = o.a ?? 1; if (!parts.length || a <= 0) return;
    if (parts.length === 1) return mark([x, y], r, o.open ?? 1, on.find(q => (q[4] ?? 1) > .01)[1], parts[0][0], a);
    g.save(); g.globalAlpha = a; g.beginPath(); g.arc(x, y, r + 3, 0, TAU); g.fillStyle = 'rgba(1, 8, 12, .95)'; g.fill();
    if (o.art && o.show > 0) { g.save(); g.globalAlpha = a * o.show; g.beginPath(); g.arc(x, y, r * .8, 0, TAU); g.clip(); g.drawImage(images[`a${o.art}`], x - r * .85, y - r * .85, r * 1.7, r * 1.7); g.restore(); }
    g.globalAlpha = a * (1 - (o.show || 0)); g.font = `900 ${r * (parts.length > 9 ? .8 : .98)}px Orbitron`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillStyle = W; g.fillText(o.n ?? parts.length, x, y + 1); g.globalAlpha = a;
    let l = 0, m = 0; for (const [el, k] of parts) { const w = TAU * k / sum, mine = el === K.spell, q0 = mine ? -PI / 2 - l - w : -PI / 2 + m, gap = Math.min(.09, w * .2); if (mine) l += w; else m += w; g.beginPath(); g.arc(x, y, r, q0 + gap, q0 + w - gap); g.lineWidth = r * .24; g.strokeStyle = el.a; g.stroke(); g.lineWidth = r * .09; g.strokeStyle = el.b; g.stroke(); }
    g.restore();
  }
  const cord = (A, k0, k1, wob = 0) => Array.from({ length: 26 }, (_, i) => { const k = lerp(k0, k1, i / 25); return P(lerp(A[0], B[0], k) + wob * Math.sin(k * 14), lerp(A[1], B[1], k), lerp(A[2], B[2], k) + Math.sin(k * PI) * 54); });
  const wire = (pts, el, a, w = 1) => { if (a > 0) add(() => { line(pts, rgba(el.a, .35 * a), 9 * w); line(pts, rgba(el.b, .9 * a), 2.2 * w); }); };
  // Ten real Equip Cards on one Dark Magician: [zone, card, what it does,
  // [ATK, DEF]].
  const TEN = [['ys3', ID.axe, '+1000', [1000, 0]], ['ys0', ID.dark, '+400 / -200', [400, -200]], ['ys1', ID.nuzzler, '+700', [700, 0]], ['ys2', ID.pendant, '+500', [500, 0]], ['ys4', ID.unicorn, '+700 / +700', [700, 700]],
    ['os1', ID.drak, 'NO ATTACK', [0, 0]], ['os0', ID.potion, 'NO ATTACK', [0, 0]], ['os2', ID.brutal, '+1000 / -1000', [1000, -1000]], ['os3', ID.accursed, 'NO ATTACK', [0, 0]], ['os4', ID.bow, '-1000', [-1000, 0]]];
  const total = on => on.reduce((v, q) => [v[0] + q[3][0], v[1] + q[3][1]], DM), locked = on => on.some(q => q[2] === 'NO ATTACK');
  const board = on => ({ om1: ID.jinn, om3: ID.elf, [M]: ID.dm, ...Object.fromEntries(on.map(q => [q[0], q[1]])) });
  const tone = (v, i) => (v[i] === DM[i] ? undefined : v[i] > DM[i] ? K.life.a : RED), rest = (v, o, m) => { card(img(ID.dm), lie(M, 0, m), o); plate2(M, ...v, tone(v, 0), tone(v, 1)); };
  // The wiring while you point: a line down the gap beside the monster, one
  // along each Spell & Trap row, and a short stub to every Equip Card.
  function wiring(on, k, a, t) {
    for (const s of [1, -1]) {
      const L = on.filter(q => at(q[0]).side === s), el = s > 0 ? K.spell : K.red; if (!L.length) continue;
      const xs = L.map(q => at(q[0]).x), y = 147 * s, x0 = B[0] + 6, up = seg(k, 0, .4), along = seg(k, .35, .8), stub = seg(k, .75, 1);
      wire([P(x0, B[1] + 20 * s, 3), P(x0, lerp(B[1] + 20 * s, y, up), 3)], el, a); for (const x of [Math.min(...xs, x0), Math.max(...xs, x0)]) if (Math.abs(x - x0) > 1 && along > 0) wire([P(x0, y, 3), P(lerp(x0, x, along), y, 3)], el, a); if (stub > 0) for (const x of xs) wire([P(x, y, 3), P(x, lerp(y, 168 * s, stub), 3)], el, a);
      if (k >= 1) add(() => xs.forEach((x, i) => { const len = [21, Math.abs(x - x0), Math.abs(y - B[1])], d = ((t / 620 + i * .31) % 1) * (len[0] + len[1] + len[2]), q = d < len[0] ? [x, lerp(168 * s, y, d / len[0])] : d < len[0] + len[1] ? [lerp(x, x0, (d - len[0]) / len[1]), y] : [x0, lerp(y, B[1], (d - len[0] - len[1]) / len[2])]; const [X, Y] = P(...q, 3); dot(X, Y, 10, W, a * .9); }));
    }
  }
  const equip = c => {
    const b = at(M), ART = TEN.map(q => q[1]);
    if (c === 'look') { const v = total(TEN); return { board: board(TEN), own: [M, ...TEN.map(q => q[0])], art: ART, show: ID.dm, end: 2300, hit: 300, sounds: [[260, 'cyber_select.mp3', .5]],
      world(t) { const a = env(t, 260, 420, 1900, 2150), k = seg(t, 260, 620); TEN.forEach(q => card(img(q[1]), lie(q[0]), { glow: a * seg(k, .7, 1), color: side(q).a })); wiring(TEN, k, a, t); rest(v, { glow: a * .6, color: CY }); frame(lie(M), K.you, a, 1.06); badge(TEN, { pop: 1 + .15 * a }); const la = a * seg(k, .75, 1); TEN.forEach(q => { const p = at(q[0]), [x, y] = P(p.x, p.y + 22, 2); tag(q[2], x, y, side(q), la, q[2].length > 8 ? (p.side < 0 ? 8 : 9) : 11); }); const [x, y] = P(b.x - 6, b.y + 34, 2); tag('+3300 / -500', x, y, K.you, la, 11); } }; }
    if (c === 'gone') { const v = total(TEN); return { board: board(TEN), own: [M, ...TEN.map(q => q[0])], art: ART, show: ID.dm, end: 1700, hit: 160, shake: [[160, 8], [560, 5]], sounds: [[150, 'destroyed.wav'], [540, 'destroyed.wav', .7, 1.25], [1100, 'carddrop.wav', .7]],
      world(t) {
        if (t < 160) rest(v, { white: .9 * seg(t, 70, 160) }); else wreck('shatter', img(ID.dm), lie(M), t - 160, -1, K.red);
        const p = P(...B), g = G(), f = seg(t, 160, 620); if (t < 160) badge(TEN); else { for (const o of [-1, 1]) { g.save(); g.translate(p[0] + o * 34 * f, p[1] + 90 * f * f - 26 * f); g.rotate(o * 1.4 * f); g.beginPath(); g.rect(o < 0 ? -40 : 0, -40, 40, 80); g.clip(); badge(TEN, { p: [0, 0], a: 1 - f }); g.restore(); } burst((t - 160) / 1000, { x: p[0], y: p[1], n: 26, speed: 330, life: .5, size: 2.6, g: 400, colors: [K.spell.a, RED, W], seed: 12 }); }
        TEN.forEach(q => { const u = t - 480 - Math.abs(at(q[0]).x) * .5; if (u < 0) card(img(q[1]), lie(q[0]), { white: .8 * seg(u, -110, 0), tint: `rgba(60, 60, 70, ${.4 * seg(t, 160, 380)})` }); else wreck('rise', img(q[1]), lie(q[0]), u, 1, K.grave); kit.lights(u - 260, at(q[0]), at(`${q[0][0]}g`), K.grave, { n: 9, dur: 420, gap: 140, seed: 41 + at(q[0]).x }); });
      } }; }
    if (c === 'lost') { const axe = TEN[0], after = TEN.slice(1), v = total(TEN), w = total(after); return { board: board(TEN), own: [M, 'ys3'], art: ART, show: ID.axe, end: 1700, hit: 160, shake: [[160, 5]], sounds: [[150, 'destroyed.wav', .8], [430, 'cyber_popin.mp3', .6, .7]],
      world(t) {
        if (t < 160) card(img(ID.axe), lie('ys3'), { white: .9 * seg(t, 70, 160) }); else wreck('shatter', img(ID.axe), lie('ys3'), t - 160, 1, K.spell);
        const k = inC(seg(t, 200, 440)), parts = () => { if (t > 60 && t < 450) wire(cord(RIM('ys3'), k, 1, 10 * k), K.red, env(t, 60, 150, 420, 450)); badge([[...axe.slice(0, 4), 1 - inOut(seg(t, 440, 620))], ...after], { n: t < 440 ? 10 : 9, pop: 1 + .35 * env(t, 420, 450, 460, 640) }); const [x, y] = P(...B); burst((t - 440) / 1000, { x: x - 14, y: y - 12, n: 14, speed: 230, dir: PI, spread: 1.8, life: .45, size: 2.6, g: 500, colors: [K.spell.a, W], seed: 12 }); };
        if (t >= 480) change(t - 480, M, ID.dm, v, w, { mid: parts }); else { rest(v); parts(); }
      } }; }
    // One more Equip Card on what's already there.
    const on = { more: TEN.slice(0, 1), bad: TEN.slice(0, 1), ten: TEN.filter(q => q[0] !== 'ys4') }[c] || [], add1 = { more: TEN[1], bad: TEN[5], ten: TEN[4] }[c] || TEN[0], [s, id] = add1, el = side(add1), was = total(on), all = s[0] === 'y' ? [add1, ...on] : [...on, add1], now = total(all), still = was[0] === now[0] && was[1] === now[1], first = !on.length, NUM = first ? 640 : 560;
    return { board: board(all), own: [M, s], art: ART, show: id, end: still ? 1650 : NUM + 1180, hit: 520, shake: [[520, 4]], sounds: [[0, 'activate.wav', .7], [510, 'equip.wav'], [720, 'cyber_click.mp3', .5]],
      world(t) {
        const A = RIM(s), e = inOut(seg(t, 160, 520)), lift = 30 * env(t, 460, 540, 545, NUM), white = .7 * env(t, 510, 530, 540, 760); card(img(id), lie(s, 0, { z: 20 * env(t, 0, 140, 600, 800) }), { glow: env(t, 0, 140, 600, 900), color: el.a });
        const marks = () => {
          wire(cord(A, 0, e), el, t > 160 ? 1 - seg(t, 700, 1050) : 0);
          add(() => { for (let n = 0; n < 2; n++) { const w = env(t, 500, 620, 760, 980), q0 = t / 170 + n * PI; if (w > 0) line(Array.from({ length: 14 }, (_, j) => P(b.x + Math.cos(q0 + j * .16) * 58, b.y + Math.sin(q0 + j * .16) * 72, 20 + j * 4)), rgba(el.b, w * .9), 3.5); } });
          const pop = 1 + .8 * (t > 520 ? 1 - outC(seg(t, 520, 700)) : 0), k = inOut(seg(t, 520, 700));
          if (t < 520) badge(on); else badge(all.map(q => (q === add1 ? [...q, first ? 1 : k] : q)), { n: all.length, pop, open: first ? inOut(seg(t, 700, 900)) : 1, r: first ? 17 : 20, art: id, show: 1 - seg(t, 800, 960) });
          if (t < 520) { const h = t > 160 ? cord(A, 0, e)[25] : P(...A), z = lerp(0, 1, outBack(seg(t, 0, 160))) * lerp(15, 27, Math.sin(seg(t, 160, 520) * PI * .5)); add(() => dot(h[0], h[1], 60, el.b, .6 * seg(t, 100, 200))); mark(h, z, 0, id, el, 1, (1 - e) * 7); }
          if (t > 510) starAt(P(...B), 110 * outC(seg(t, 515, 590)), el.b, env(t, 512, 525, 550, 740));
        };
        // Then what it does: the numbers, or words if they don't change.
        if (t >= NUM && !still) change(t - NUM, M, ID.dm, was, now, { mid: marks, white }); else { rest(was, { glow: env(t, 480, 560, 900, 1300), color: el.a, white, tint: still ? `rgba(60, 0, 14, ${.35 * seg(t, 560, 760)})` : locked(on) ? 'rgba(60, 0, 14, .2)' : undefined }, { z: lift }); marks(); }
        if (still) { const [x, y] = P(b.x, b.y - 74, 40); tag('CAN’T ATTACK', x, y - 14 * outC(seg(t, 700, 1000)), el, env(t, 700, 780, 1350, 1550), 14); }
      } };
  };
  const starAt = (p, r, c, a) => { if (a > 0) star(p[0], p[1], r, c, a, 3); };

  // ---------------------------------------------------------------- ace entrance
  // The cut-in first, then the monster's own kind of Summon, and out of that a
  // meteor that comes down in its zone. The trail's colour is the Summon's; the
  // landing is the monster's attribute. A Flip Summon has no meteor.
  const HOW = { tribute: K.tribute, hand: K.fusion, deck: K.fusion, grave: K.grave, fusion: K.fusion, ritual: K.ritual, flip: K.mon }, GOD = { a: '#ffcf3b', b: '#fff3b0', c: W, d: '#7a5200' };
  const ACES = Object.fromEntries(window.CARD_FX_ACES.flatMap(([who, l]) => l.map(([id, name, level, atk, def, attr, how, extra = []]) => [id, { id, name, level, atk, def, attr, extra, only: how !== 'tribute', opp: how === 'opponent', from: how === 'opponent' || how === 'tribute!' ? 'tribute' : how }]))); for (const m of Object.values(ACES)) ST[m.id] ||= [m.atk, m.def];
  // A name on two lines, broken where they come out most even.
  function two(name) { const w = name.toUpperCase().replace(' - ', ' ').split(' '), all = w.map((_, i) => [w.slice(0, i).join(' '), w.slice(i).join(' ')]), long = l => Math.max(l[0].length, l[1].length); return w.length < 2 ? ['', w[0]] : all.slice(1).sort((a, b) => long(a) - long(b))[0]; }
  function landing(t, attr, el, x, y, Y0) {
    if (t < 0) return; const s = t / 1000, out = k => outC(seg(t, 0, k)), sq = (n, o) => burst(s, { x, y, n, speed: 620, life: .9, size: 3, dir: -PI / 2, spread: 2.2, g: 1100, seed: 9, ...o });
    sq(30, { speed: 720, size: 4, shape: 'rock', colors: ['#5d6b78', '#8a98a5', el.a], seed: 6 });
    if (attr === 'earth') { sq(46, { speed: 900, size: 6.5, shape: 'rock', colors: ['#6b5a45', '#a5865c', '#3f3a35'], seed: 16 }); for (let i = 0; i < 9; i++) { const q = i / 9 * TAU, h = 74 * out(120) * (1 - inC(seg(t, 420, 800))), X = Math.cos(q) * 92, Y = Y0 + Math.sin(q) * 92, a = P(X - 13, Y, 0), b = P(X + 13, Y, 0), c = P(X * 1.12, Y0 + (Y - Y0) * 1.12, h); if (h > 1) { poly([a, b, c], '#4b4238'); line([a, c, b], rgba(el.b, .8), 1.6); } } }
    if (attr === 'fire') add(() => { for (let i = 0; i < 16; i++) { const q = i / 16 * TAU, h = 130 * env(t, 0, 120, 300, 800) * (.6 + rnd(i, t / 45 | 0) * .5), X = Math.cos(q) * 88, Y = Y0 + Math.sin(q) * 88; for (let j = 0; j < 5; j++) { const p = P(X, Y, h * j / 4); dot(p[0], p[1], 34 * (1 - j / 6), j < 1 ? el.b : j < 3 ? el.a : '#ff3b14', env(t, 0, 60, 350, 800) * .8); } } });
    if (attr === 'water') { sq(70, { speed: 760, size: 3.4, spread: 1.5, colors: [el.a, el.b, W], seed: 21 }); for (let i = 0; i < 3; i++) wave(t - i * 110, 0, Y0, 330 - i * 60, el, 1, 9); }
    if (attr === 'wind') add(() => { for (let i = 0; i < 6; i++) { const k = env(t, 0, 140, 300, 820), q0 = t / 110 + i * TAU / 6; line(Array.from({ length: 16 }, (_, j) => { const r = (46 + j * 6) * (1 + t / 620); return P(Math.cos(q0 + j * .13) * r, Y0 + Math.sin(q0 + j * .13) * r, 12 + j * 9 * k); }), rgba(i % 2 ? el.a : el.c, k * .9), 4); } });
    if (attr === 'light') { kit.pillar(0, Y0, 58, 700, el, env(t, 0, 50, 110, 420)); for (let i = 0; i < 10; i++) starAt([x, y], 330 * out(140) * (.5 + rnd(3, i) * .5), el.b, i ? 0 : env(t, 0, 20, 200, 500)); }
    if (attr === 'dark') add(() => { for (let i = 0; i < 34; i++) { const k = seg(t, rnd(51, i) * 300, rnd(51, i) * 300 + 640); if (k <= 0 || k >= 1) continue; const q = rnd(51, i, 1) * TAU, r = 60 + 90 * k, p = P(Math.cos(q + k * 1.4) * r, Y0 + Math.sin(q + k * 1.4) * r, 150 * k); dot(p[0], p[1], 46 * (1 - k * .4), i % 3 ? el.a : el.b, .55 * Math.sin(k * PI)); } });
    if (attr === 'divine') { kit.pillar(0, Y0, 90, 800, el, env(t, 0, 40, 400, 900)); add(() => { for (let i = 0; i < 6; i++) { const u = t - i * 70; if (u > 0 && u < 240) bolt([x + (rnd(7, i) - .5) * 700, -40], [x + (rnd(7, i, 1) - .5) * 260, y + (rnd(7, i, 2) - .5) * 90], i + (u / 60 | 0), i % 2 ? el.a : '#ff6a3b', 5, 1 - u / 240, 46); } }); }
  }
  // `again`: a second time in the same Duel, without the cut-in.
  const DEFAULT = { tribute: ID.bewd, hand: 72989439, deck: 37267041, grave: 53839837, fusion: 11901678, ritual: ID.bls, flip: 54652250, again: ID.bewd };
  const can = (m, c) => c === 'again' || m.from === c || (!m.only && ['hand', 'deck', 'grave'].includes(c));
  // Each Summon up to where the meteor leaves: `at0` when, `src` from which
  // pose, `scene` what the board needs, and what's drawn, from its own time.
  const summon = {
    // One Tribute for Levels 5 and 6, two above, three for a god. They stack in
    // the zone as a pedestal, and the monster lands on them.
    tribute(m, Z) {
      const o = m.opp, L = (o ? [['om1', ID.jinn], ['om3', ID.elf]] : [['ym1', ID.sangan], ['ym3', ID.kuriboh], ['ym0', ID.celtic]].slice(0, m.attr === 'divine' ? 3 : m.level > 6 ? 2 : 1)), top = lie(Z, 0, { z: 16 + L.length * 9 }), pile = (i, w) => lerpPose(lie(L[i][0]), lie(Z, 0, { z: 8 + i * 9, rz: lie(Z).rz + [-.1, .12, -.04][i] }), inOut(seg(w, i * 80, 340 + i * 80)), 60), end = 760;
      return { at0: end, src: top, board: Object.fromEntries(L), own: L.map(q => q[0]), hand: 3,
        world(w, hit) { L.forEach(([s, id], i) => { if (w < hit) { if (w <= 0) plate(s, id); card(img(id), pile(i, w), { glow: seg(w, 300, end), color: K.tribute.a, white: .7 * env(w, 420, end, end + 40, end + 300) }); } else wreck('shatter', img(id), pile(i, 9e3), w - hit, i % 2 ? 1 : -1, K.tribute); kit.lights(w - hit - 240, at(Z), at(`${Z[0]}g`), K.grave, { seed: 41 + i }); });
          const e = inOut(seg(w, 260, 620)); if (w > 0 && w < end) card(img(m.id), lerpPose(hand(3), { ...top, s: .9 }, e, 120), { white: inC(e), glow: 1, color: K.tribute.a }); if (w < hit) kit.pillar(at(Z).x, at(Z).y, 50, 420, K.tribute, env(w, 520, end, end + 40, end + 260)); } };
    },
    // The gate opens where the monster comes from.
    special(m, Z, c) {
      const g0 = { hand: { x: 69, y: 296 }, deck: at('yd'), grave: at('yg') }[c], el = HOW[c], up = { ...g0, z: 104, rx: FACE * 1.3, ry: 0, rz: 0, s: 1.2 }, end = 640;
      return { at0: end, src: up, board: {}, own: [], hand: c === 'hand' ? 3 : [],
        under: w => gate(g0.x, g0.y, 74 * outBack(seg(w, 0, 260)) * (1 - inC(seg(w, end + 60, end + 260))), el, 1, w, 15),
        world(w) { kit.motes(w, g0.x, g0.y, el, env(w, 100, 260, end, end + 160)); if (w <= 0 || w >= end) return; if (c === 'hand') { const dip = inC(seg(w, 60, 280)); if (w < 280) return void card(img(m.id), lerpPose(hand(3), { ...g0, z: -8, rx: 0, s: .5 }, dip, 60), { tint: rgba(el.d, .6 * dip) }); } const k = outC(seg(w, c === 'hand' ? 290 : 200, 520)); if (w > (c === 'hand' ? 290 : 200)) card(img(m.id), { ...up, z: lerp(-6, 104, k), s: lerp(.25, 1.2, k) }, { white: Math.max(1 - seg(w, 220, 480), inC(seg(w, 500, end))), glow: 1, color: el.a }); } };
    },
    // Its own materials, from the field and the hand, into the vortex.
    fusion(m) {
      const S0 = ['ym1', 'h3', 'ym3', 'h1', 'h4'].slice(0, m.extra.length), L = S0.map((s, i) => [s, m.extra[i]]), hands = L.filter(q => q[0][0] === 'h'), end = 900, src = { x: 0, y: -20, z: 100, rx: FACE, s: 1 };
      return { at0: end, src, board: { ys2: ID.poly, ...Object.fromEntries(L.filter(q => q[0][0] === 'y')) }, own: ['ys2', ...S0.filter(s => s[0] === 'y')], hand: hands.map(q => +q[0][1]), handSet: Object.fromEntries(hands.map(([s, id]) => [s[1], id])), sounds: [[0, 'activate.wav', .7], [160, 'fusion.wav'], [end, 'pack_boom.wav', .6]],
        under: w => zoneGlow('ys2', K.spell, env(w, 0, 100, 500, 800)),
        world(w, hit) { SH.fuseSpell(Math.max(0, w), hit); gate(0, -20, 120 * outC(seg(w, 80, 420)) * (1 - inC(seg(w, end + 120, end + 380))), K.fusion, env(w, 80, 240, end + 120, end + 380), w * 1.8, 90);
          L.forEach(([s, id], i) => { if (w <= 0) { if (s[0] === 'y') card(img(id), lie(s)); return; } if (w >= end) return; const e = seg(w, 40, end - 20), r = 150 * (1 - inC(e)), an = PI + i * TAU / L.length + inC(e) * 9 + e * 2; card(img(id), lerpPose(s[0] === 'h' ? hand(+s[1]) : lie(s), { x: Math.cos(an) * r, y: -20 + Math.sin(an) * r * .8, z: 110, rx: FACE * .7, rz: inC(e) * 5, s: 1.15 * (1 - .8 * inC(e)) }, outC(seg(w, 40, 320))), { white: seg(w, 560, end) * .9, glow: 1, color: K.fusion.a }); });
          const [x, y] = P(0, -20, 95); add(() => { dot(x, y, 170 * env(w, 400, end, end + 20, end + 340), K.fusion.a, env(w, 400, end, end + 20, end + 340)); burst((w - end) / 1000, { x, y, n: 50, speed: 560, life: .7, size: 3, colors: [K.fusion.a, K.fusion.b, W], seed: 8 }); for (let i = 0; i < 4 && w > 260 && w < end; i++) { const q = rnd(w / 50 | 0, i) * 7; bolt([x, y], [x + Math.cos(q) * 120, y + Math.sin(q) * 80], (w / 50 | 0) + i * 9, K.fusion.b, 1.4, .8, 12); } }); starAt([x, y], 330 * outC(seg(w, end - 10, end + 90)), K.fusion.b, env(w, end - 20, end + 10, end + 60, end + 300)); } };
    },
    // Level stars: the Tributes' stars fill the places over the monster's card,
    // it becomes real, and leaves from there.
    ritual(m, Z) {
      const n = m.level, T0 = n > 3 ? [['ym0', ID.skull, 6], ['h3', ID.sangan, 3]] : [['h3', ID.kuriboh, 1]], up = { x: 0, y: 40, z: 150, rx: FACE, ry: 0, rz: 0, s: 1.75 }, [cx, cy, sc] = mid3(up), gap = 70, full = 480 + n * gap + 200, end = full + 200, spots = T0.map((_, i) => ({ x: i ? 250 : -250, y: 60, z: 60, rx: FACE * .8, ry: 0, rz: 0, s: 1.15 })), stars = T0.flatMap(([, , l], i) => Array.from({ length: l }, (_, j) => [i, j, l]));
      return { at0: end, src: up, board: { ys2: m.extra[0], ...Object.fromEntries(T0.filter(q => q[0][0] === 'y')) }, own: ['ys2', 'ym0'], hand: [1, 3], handSet: { 1: m.id, 3: T0.find(q => q[0] === 'h3')[1] }, sounds: [[0, 'activate.wav', .7], ...Array.from({ length: n }, (_, i) => [680 + i * gap, 'cyber_select.mp3', .5, 1 + i * .07]), [full, 'pack_ultra.wav', .7]],
        under: w => kit.seal(0, 80, 80 * outC(seg(w, 100, 360)), K.ritual, env(w, 100, 300, end, end + 260), w, 4),
        world(w, hit) {
          if (w < hit) card(img(m.extra[0]), lie('ys2'), { glow: env(w, 0, 120, end, hit), color: K.ritual.a }); else wreck('rise', img(m.extra[0]), lie('ys2'), w - hit, 1, K.grave);
          if (w > 0 && w < end) card(img(m.id), lerpPose(hand(1), up, inOut(seg(w, 120, 420)), 60), { tint: `rgba(4, 18, 50, ${.86 * seg(w, 240, 420) * (1 - seg(w, full, full + 80))})`, white: Math.max(env(w, full - 10, full + 10, full + 20, full + 120), inC(seg(w, end - 90, end))), glow: .6, color: K.ritual.a });
          T0.forEach(([s, id], i) => { const p = lerpPose(s[0] === 'h' ? hand(+s[1]) : lie(s), spots[i], inOut(seg(w, 20, 320)), 60); if (w <= 0) { if (s[0] === 'y') { card(img(id), lie(s)); plate(s, id); } } else if (w < full) card(img(id), p, { glow: seg(w, 220, 480), color: K.ritual.a, white: .75 * seg(w, 480, full) }); else wreck('rise', img(id), spots[i], w - full, 1, K.ritual); kit.lights(w - full - 240, spots[i], at('yg'), K.grave, { seed: 41 + i }); });
          stars.forEach(([i, j, l], k0) => { const st = 440 + k0 * gap, k = inOut(seg(w, st, st + 220)), slot = k0 < n ? [cx + (k0 - (n - 1) / 2) * 25, cy - 128 * sc] : [cx, cy - 170 * sc], q = mid3(spots[i]), a = [q[0] + (j - (l - 1) / 2) * 13, q[1] - 44], x = lerp(a[0], slot[0], k), y = lerp(a[1], slot[1], k) - Math.sin(k * PI) * 60, vis = seg(w, 300, 420) * (k0 < n ? 1 - seg(w, end - 60, end + 60) : 1 - seg(w, st + 160, st + 360)); if (k0 < n) SH.star5(slot[0], slot[1], 11, 'rgba(60, 100, 190, .55)', env(w, 320, 440, end - 60, end + 60)); SH.star5(x, y, lerp(7, 12, k), '#ffd34d', vis); add(() => dot(x, y, 20 + 24 * env(w, st + 180, st + 220, st + 230, st + 380), '#ffd34d', .7 * vis)); });
        } };
    },
  };
  const ace = (c0, pick) => {
    const again = c0 === 'again', m = ACES[pick] && can(ACES[pick], c0) ? ACES[pick] : ACES[DEFAULT[c0] || ID.bewd], id = m.id, c = again ? m.from : c0, el = HOW[c], at1 = m.attr === 'divine' ? GOD : EL[m.attr], Z = m.opp ? 'om2' : 'ym2', Y0 = at(Z).y, T0 = again ? 0 : 1000, big = m.level > 9 ? 1.35 : 1;
    const intro = t => { if (!again) cutin(t * 1.25, id, two(m.name), m.level, [m.atk, m.def], at1.a, window.CARD_FX_FACE[id]); }, base = { art: [id], show: id };
    if (c === 'flip') return { ...base, board: { ...BOARD, ym2: 'back' }, own: ['ym2'], end: T0 + 1150, hit: T0 + 420, shake: [[T0 + 560, 6]], sounds: [...(again ? [] : [[0, 'cyber_whoosh.mp3'], [160, 'pack_roar.wav', .7]]), [T0 + 300, 'flip.wav'], [T0 + 540, 'summon.wav', .7]], dim: t => (again ? 0 : .6 * env(t, 0, 160, 900, 1100)), top: intro,
      world(t) { const w = Math.max(0, t - T0), j = env(w, 0, 200, 260, 320) * 2.4, hop = Math.sin(seg(w, 280, 560) * PI), e = inOut(seg(w, 300, 540)), [im, p] = turned(id, { ...lie('ym2'), rz: PI / 2 * (1 - e), x: Math.sin(w / 13) * j, z: 120 * hop }, e); zoneGlow('ym2', K.mon, env(w, 0, 240, 560, 760)); add(() => dot(...P(0, 80, 4).slice(0, 2), 120 * env(w, 0, 280, 560, 700), K.mon.a, .8)); card(im, p, { glow: env(w, 0, 260, 600, 950), color: K.mon.a, white: env(w, 400, 430, 440, 640) }); starAt(P(0, 80, 60), 170 * outC(seg(w, 410, 500)), K.mon.a, env(w, 400, 420, 460, 660)); land(w - 560, 'ym2', K.mon); wave(w - 560, 0, 80, 240, at1, .8, 4); plate('ym2', id, seg(w, 700, 840)); } };
    const s = (summon[c] || summon.special)(m, Z, c), GO = T0 + s.at0, FALL = GO + 300, HIT = FALL + 330, S = mid3(s.src), out = [lerp(S[0], 640, .3), -190], [zx, zy] = P(at(Z).x, Y0, 10), inn = [S[0] < 600 ? 420 : S[0] > 700 ? 900 : 800, -190], base0 = { om1: ID.jinn, om3: ID.elf, os1: 'back', os3: 'back', ...(c === 'tribute' && !m.opp ? {} : c === 'fusion' || c === 'ritual' ? {} : { ym1: ID.dm }) };
    const trail = (e, A, B1, w) => add(() => { for (let i = 18; i >= 0; i--) { const q = clamp(e - i * .03 * (.6 + e)), x = lerp(A[0], B1[0], q), y = lerp(A[1], B1[1], q); dot(x + (rnd(e * 40 | 0, i) - .5) * 8, y, w * (i < 2 ? .5 : 1 - i / 21), i < 2 ? W : i % 3 === 0 ? at1.a : i % 3 === 1 ? el.a : el.b, (i < 2 ? 1 : .55) * (1 - i / 20)); } });
    const hands = [].concat(s.hand);
    return { ...base, board: { ...base0, ...s.board }, own: [Z, ...s.own], hand: s.hand, handSet: s.handSet || (hands.length ? { [hands[0]]: id } : {}), handUntil: hands.map(() => T0 + 1), end: HIT + 1040, hit: HIT, marks: [...(again ? [] : [[T0, 'Summon']]), [GO, 'meteor'], [HIT, 'lands']], shake: [[GO, 6], [HIT, 22 * big]], flash: [[HIT, .5]],
      sounds: [...(again ? [] : [[0, 'cyber_whoosh.mp3'], [160, 'pack_roar.wav', .9]]), ...(s.sounds || [[0, 'pack_rise.wav', .6, 1.3]]).map(q => [T0 + q[0], ...q.slice(1)]), [GO - 20, 'cyber_whoosh.mp3', 1, .8], [FALL + 40, 'cyber_whoosh.mp3', 1, .7], [HIT, 'pack_boom.wav', 1, .75 / big], [HIT + 20, { fire: 'pack_fire.wav', water: 'pack_swell.wav', divine: 'pack_thunder_loud.mp3', light: 'pack_super.wav', dark: 'pack_arcane.wav' }[m.attr] || 'pack_clank.wav', .7], [HIT + 20, 'summon.wav']], dim: t => .55 * env(t, 0, 200, HIT, HIT + 600),
      under(t) { s.under?.(t - T0); add(() => ring(at(Z).x, Y0, 1, lerp(210, 46, inC(seg(t, FALL - 100, HIT))), at1.a, 3, env(t, FALL - 100, FALL + 40, HIT - 30, HIT))); if (m.attr === 'dark') gate(0, Y0, 120 * outC(seg(t, HIT, HIT + 160)) * (1 - inC(seg(t, HIT + 420, HIT + 800))), at1, 1, t, 0); cracks(0, Y0, 330 * big * outC(seg(t, HIT, HIT + 110)), at1, env(t, HIT - 5, HIT + 10, HIT + 250, HIT + 900), 7, m.attr === 'earth' ? 21 : 15); },
      world(t) {
        s.world(t - T0, HIT - T0);
        if (t >= HIT - 20) card(img(id), lie(Z), { white: 1 - seg(t, HIT + 20, HIT + 350), glow: 1 - seg(t, HIT + 300, HIT + 850), color: at1.a });
        landing(t - HIT, m.attr, at1, zx, zy, Y0); if (t > HIT - 5) starAt([zx, zy], 330 * big * outC(seg(t, HIT - 5, HIT + 80)), at1.a, env(t, HIT - 10, HIT + 5, HIT + 60, HIT + 280)); wave(t - HIT, 0, Y0, 460 * big, at1, 1, 7); wave(t - HIT - 90, 0, Y0, 380, el, .8, 4); land(t - HIT, Z, at1, 2); plate(Z, id, seg(t, HIT + 420, HIT + 560));
      },
      top(t) { intro(t); if (t > GO - 10 && t < GO + 300) trail(seg(t, GO - 10, GO + 280) ** 1.5, S, out, 66); if (t > FALL && t < HIT) trail(seg(t, FALL, HIT) ** 1.7, inn, [zx, zy], 90 * big); } };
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
    boss: { ace: ['Cut-in and meteor', 'The cut-in plays first. Then the monster’s own kind of Summon starts, and a meteor bursts out of it: from the stacked Tributes, the gate, the vortex or the Ritual Monster’s card. It lands by its attribute. A Flip Summon is just the cut-in and the flip. The same monster again in that Duel skips the cut-in.', ace, { tribute: 'Tribute', hand: 'Special: hand', deck: 'Special: Deck', grave: 'Special: Graveyard', fusion: 'Fusion', ritual: 'Ritual', flip: 'Flip', again: 'Again this Duel' }, ACES, can] },
    discard: { flicksink: ['Flick and sink', 'It’s flicked out of the hand and tumbles over, then the Graveyard opens and pulls it down like any other card sent there. Several share one opening.', discard, { one: 'One card', three: 'Three cards' }] },
    stats: { both: ['Big numbers', 'Only what changed jumps off the card: ATK, DEF or both, each in its own colour. With both, ATK counts first and DEF just after. Swapped values trade places. A change to many monsters uses smaller numbers.', stats, { both: 'Both raised', less: 'Both lowered', split: 'ATK up, DEF down', swap: 'Swapped', up: 'ATK raised', down: 'ATK lowered', def: 'DEF raised', many: 'Yami: many at once' }] },
    equip: { mark: ['Cord and badge', 'The equip mark rides the cord to the monster and stamps on. A monster wears one badge however many Equip Cards it has: the artwork for one, then a count in a ring with a piece for each, green for yours and red for the opponent’s. Point at the monster to see every Equip Card and what it does.', equip, { first: 'Equipped', more: 'A second one', bad: 'The opponent’s too', ten: 'The tenth', look: 'Pointing at ten', lost: 'One of ten lost', gone: 'Monster destroyed' }] },
  };
};
// Where to centre the cut-in on an artwork, from its top (0) to its bottom (1),
// if not .42.
window.CARD_FX_FACE = {
  97642679: .2, 54652250: .2, 54752875: .2, 22056710: .2, 98745000: .2, 25833572: .2, 18378582: .2, 68007326: .2, 39674352: .2, 30778711: .2, 47150851: .2, 26205777: .2, 4929256: .2, 27134689: .2,
  52040216: .24, 10000010: .24, 10000000: .24, 18891691: .24, 75745607: .24, 48229808: .24, 73879377: .24, 21175632: .24, 92377303: .24, 53982768: .24, 87997872: .24,
  98502113: .29, 91998119: .29, 37267041: .29, 62473983: .29, 86327225: .29, 15013468: .29, 51945556: .29, 46986414: .29, 40737112: .29, 12206212: .29, 31560081: .29, 53839837: .29, 77585513: .29, 72989439: .29,
  78193831: .34, 88619463: .34, 5405694: .34, 31829185: .34, 3643300: .34, 48948935: .34, 29155212: .34, 72443568: .34,
  102380: .6,
};
// The chosen idea for each effect; any after it are kept for single cards.
window.CARD_FX_CHOSEN = {
  normal: ['drop'], tribute: ['crush'], special: ['gate'], flip: ['snap'], set: ['lock'], fusion: ['vortex'], ritual: ['stars'], token: ['pop'], boss: ['ace'],
  spell: ['stand'], trap: ['snap'], effect: ['bolt'], solo: ['roar'], chain: ['links'], negate: ['stamp'], target: ['reticle'], equip: ['mark'], field: ['wave'], stats: ['both'], position: ['shield'], control: ['strings'],
  destroy: ['shatter'], hole: ['swallow'], raigeki: ['fork'], mirror: ['burst'], st: ['twister', 'cut'], tokenbreak: ['pop'],
  togy: ['sink'], discard: ['flicksink'], revive: ['ankh'], tohand: ['spring'], banish: ['erase'], todeck: ['shuffle'], draw: ['arc'], burn: ['fireballs'], heal: ['stream'],
};
