// Card effects lab: summons, activations, breakages, the Graveyard and LP, one
// short scene each on the battle mockup. Drawn with fx-core.js, so (like the
// battle lab) a frame depends only on its time.
//
// URL: ?fx=<key> &v=<idea> &c=<case> &bg=dark|bright &reduced=on &sound=off
//      &freeze=MS (hold that frame)
(function () {
  const { EL, CY, MG, RED, clamp, lerp, seg, outC, inC, inOut, outBack, env, rnd, rgba, fmt, P, CX, CY0, mk, images, load, dot, add, poly, line, burst, stream, ring, bolt, star, hexShield, outline, card, wreck, use } = window.FXC;
  const $ = id => document.getElementById(id), Q = new URLSearchParams(location.search), D = window.DATA, SND = '../../../assets/sound/';
  let W, T, g, dpr = 1;

  // ---------------------------------------------------------------- colours
  // Each kind of event has one colour everywhere, so it's known at a glance.
  const mix = (a, b, c, d) => ({ a, b, c, d });
  const K = {
    spell: mix('#1fd6a0', '#8dffdc', '#eafff8', '#023d2c'), trap: mix('#ff3fa8', '#ff9bd2', '#fff0f8', '#4a0630'), mon: mix('#ffa63b', '#ffd79a', '#fff6e6', '#4a2600'),
    fusion: mix('#b45cff', '#ff7ae6', '#f6e6ff', '#2a0650'), ritual: mix('#3f8bff', '#9cc8ff', '#eef6ff', '#04205a'), tribute: EL.light,
    grave: mix('#8b5cff', '#c9b0ff', '#f0e8ff', '#160a33'), banish: mix('#9fd8ff', '#ffffff', '#ffffff', '#03060f'), life: mix('#8dff3b', '#d6ffb0', '#f8ffee', '#1d4a00'), burn: EL.fire, you: mix(CY, '#a9fbff', '#ffffff', '#04303a'), red: mix(RED, '#ff9aab', '#fff0f2', '#4a0010'),
  };

  // ---------------------------------------------------------------- the board
  const ID = { dm: 46986414, bewd: 89631139, skull: 70781052, jinn: 97590747, elf: 69140098, sangan: 26202165, kuriboh: 40640057, bug: 54652250, breaker: 71413901, gaia: 6368038, curse: 28279543, haunted: 97077563, champion: 66889139, bls: 5405694, lady: 7572887, faith: 31560081, sheep: 73915052, celtic: 91152256,
    reborn: 83764718, pot: 55144522, hole: 53129443, raigeki: 12580477, mst: 5318639, mirror: 44095762, jammer: 77414722, tools: 3819470, poly: 24094653, blackRitual: 55761792, scapegoat: 73915051, axe: 40619825, umi: 22702055, yami: 59197169, heart: 4031928, compulsory: 94192409, rush: 70046172, hinotama: 46130346, keto: 84257639, fissure: 66788016, gemini: 69140098, dark: 37120512, drak: 69954399, nuzzler: 99597615, pendant: 65169794, unicorn: 64047146, potion: 50152549, brutal: 82432018, accursed: 56948373, bow: 95638658, captain: 2460565, library: 70791313 };
  // Monsters: ATK, DEF.
  const ST = { [ID.dm]: [2500, 2100], [ID.bewd]: [3000, 2500], [ID.skull]: [2500, 1200], [ID.jinn]: [1800, 1000], [ID.elf]: [1900, 900], [ID.sangan]: [1000, 600], [ID.kuriboh]: [300, 200], [ID.bug]: [450, 600], [ID.breaker]: [1600, 1000], [ID.gaia]: [2300, 2100], [ID.curse]: [2000, 1500], [ID.champion]: [2600, 2100], [ID.bls]: [3000, 2500], [ID.lady]: [1500, 1600], [ID.faith]: [300, 400], [ID.sheep]: [0, 0], [ID.celtic]: [1400, 1200], [ID.captain]: [1200, 400], [ID.library]: [0, 2000] };
  // 'ym2': your third Monster Zone. y / o: whose; m / s: Monster, Spell & Trap;
  // g, d, f: Graveyard, Deck, Field Zone.
  const SIDE = { yg: [318, 80], og: [-318, -80], yd: [318, 214], od: [-318, -214], yf: [-318, 80], ye: [-318, 214], of: [318, -80] };
  function at(s) {
    const side = s[0] === 'y' ? 1 : -1, [x, y] = SIDE[s] || [(+s[2] - 2) * 106, side * (s[1] === 'm' ? 80 : 214)];
    return { x, y, side };
  }
  const FACE = -Math.PI / 5; // tipped up to face the camera
  const lie = (s, def, o) => { const q = at(s); return { x: q.x, y: q.y, z: 0, rx: 0, ry: 0, rz: (q.side > 0 ? 0 : Math.PI) + (def ? Math.PI / 2 : 0), s: 1, ...o }; };
  const hand = k => ({ x: 69 * (k - 2), y: 398, z: 62, rx: FACE, ry: 0, rz: (k - 2) * .07, s: 1.02 });
  const lerpPose = (p, q, e, arc = 0) => { const o = {}; for (const k of ['x', 'y', 'z', 'rx', 'ry', 'rz', 's']) o[k] = lerp(p[k] ?? (k === 's' ? 1 : 0), q[k] ?? (k === 's' ? 1 : 0), e); o.z += Math.sin(e * Math.PI) * arc; return o; };
  const img = id => images[id === 'back' ? 'back' : `c${id}`];
  // Turning over: e 0 is face down, 1 face up.
  const turned = (id, p, e) => [e < .5 ? img('back') : img(id), { ...p, ry: (p.ry || 0) + (e < .5 ? e : e - 1) * Math.PI }];
  // Off the mat, facing you whoever owns it, `k` of the way there.
  const stand = (s, k, o = {}) => lerpPose(lie(s), { x: at(s).x, y: at(s).y, z: 74, rx: FACE, rz: 0, s: 1.55, ...o }, k);
  const starAt = (p, ...rest) => star(p[0], p[1], ...rest);
  const mid3 = p => P(p.x, p.y, p.z || 0);

  // ---------------------------------------------------------------- shapes the scenes share
  const flat = (x, y, z = 1) => P(x, y, z);
  function zoneGlow(s, el, a, grow = 0) {
    if (a <= 0) return;
    const { x, y } = at(s), w = 48 + grow, h = 62 + grow, pts = [[x - w, y - h], [x + w, y - h], [x + w, y + h], [x - w, y + h]].map(p => flat(...p));
    add(() => { poly(pts, rgba(el.a, a * .3)); line([...pts, pts[0]], rgba(el.a, a * .4), 7); line([...pts, pts[0]], rgba(el.b, a), 2); });
  }
  function pillar(x, y, w, h, el, a) {
    if (a <= 0) return;
    const [px, py, s] = P(x, y), r = w * s;
    add(() => {
      for (const [k, c, al] of [[1, el.a, .55], [.45, el.c, .8]]) { const gr = g.createLinearGradient(0, py, 0, py - h); gr.addColorStop(0, rgba(c, a * al)); gr.addColorStop(1, rgba(c, 0)); poly([[px - r * k, py], [px - r * k * .8, py - h], [px + r * k * .8, py - h], [px + r * k, py]], gr); }
      dot(px, py, r * 1.6, el.a, a * .6);
    });
  }
  // A seal lying on the field: two rings, a turning polygon, ticks.
  function seal(x, y, r, el, a, t, sides = 3, z = 2) {
    if (a <= 0 || r <= 0) return;
    add(() => {
      ring(x, y, z, r, el.a, 2.4, a); ring(x, y, z, r * .82, el.b, 1.1, a * .7);
      const turns = sides === 3 ? [0, Math.PI] : [0];
      for (const o of turns) line(Array.from({ length: sides + 1 }, (_, i) => { const q = o + t / 600 + i * 2 * Math.PI / sides; return P(x + Math.cos(q) * r * .82, y + Math.sin(q) * r * .82, z); }), rgba(el.a, a * .85), 1.6);
      for (let i = 0; i < 24; i++) { const q = i / 12 * Math.PI - t / 1400, k = i % 3 ? .93 : .87; line([P(x + Math.cos(q) * r * k, y + Math.sin(q) * r * k, z), P(x + Math.cos(q) * r, y + Math.sin(q) * r, z)], rgba(el.b, a * .7), 1.2); }
    });
  }
  // A hole in the field: dark, with arms turning into it.
  function gate(x, y, r, el, a, t, z = 1) {
    if (a <= 0 || r <= 1) return;
    const rim = Array.from({ length: 40 }, (_, i) => P(x + Math.cos(i / 20 * Math.PI) * r, y + Math.sin(i / 20 * Math.PI) * r, z));
    poly(rim, rgba(el.d, a * .6)); poly(rim.map(p => [lerp(P(x, y, z)[0], p[0], .8), lerp(P(x, y, z)[1], p[1], .8)]), `rgba(0, 0, 0, ${a * .85})`);
    add(() => {
      for (let i = 0; i < 5; i++) line(Array.from({ length: 14 }, (_, j) => { const k = j / 13, q = i * 1.257 + k * 2.6 - t / 260; return P(x + Math.cos(q) * r * k, y + Math.sin(q) * r * k, z); }), rgba(i % 2 ? el.a : el.b, a * .55), 2);
      ring(x, y, z, r, el.a, 4, a); ring(x, y, z, r * 1.08, el.b, 1.2, a * .6);
    });
  }
  // A card landing: ring, dust, its zone lit.
  function land(t, s, el, w = 1) {
    if (t < 0 || t > 600) return;
    const { x, y } = at(s), [px, py] = P(x, y, 4);
    zoneGlow(s, el, 1 - seg(t, 60, 420), 10 * w * seg(t, 0, 300));
    add(() => {
      ring(x, y, 2, (60 + 90 * w) * outC(seg(t, 0, 420)), el.a, 3.5 * w * (1 - seg(t, 0, 420)) + .4, 1 - seg(t, 80, 420));
      burst(t / 1000, { x: px, y: py + 8, jx: 70, jy: 20, n: Math.round(20 * w), speed: 330 * w, spread: Math.PI * 2, life: .5, size: 2.2, g: 160, colors: [el.a, el.b, el.c], seed: 5 });
    });
  }
  // A card coming to pose `to` between `a` and `b` ms, from a slot or from the
  // hand ('h3': the fourth card). Nothing while it's still in the hand.
  function bring(t, id, from, to, a, b, arc = 60) {
    if (from[0] === 'h' && t < a) return null;
    if (from[0] !== 'h') plate(from, id, 1 - seg(t, a, a + 80));
    return [img(id), lerpPose(from[0] === 'h' ? hand(+from[1]) : lie(from), to, inOut(seg(t, a, b)), arc)];
  }
  // A Ritual's two Tributes and where they come from.
  const offers = c => [[ID.skull, c === 'hand' ? 'h4' : 'ym0'], [ID.sangan, c === 'field' ? 'ym4' : 'h3']];
  // Lights travelling from one field point to another.
  function lights(t, from, to, el, o = {}) {
    const { n = 26, dur = 360, gap = 160, arc = 80, wide = 70, size = 8, seed = 41 } = o;
    if (t < 0 || t > dur + gap) return;
    add(() => { for (let i = 0; i < n; i++) {
      const k = seg(t, rnd(seed, i) * gap, rnd(seed, i) * gap + dur); if (k <= 0 || k >= 1) continue;
      const e = inOut(k), l = 1 - e; for (const [q, al] of [[e, .9], [Math.max(0, e - .05), .45]]) { const [x, y, s] = P(lerp(from.x, to.x, q) + (rnd(seed, i, 1) - .5) * wide * l, lerp(from.y, to.y, q) + (rnd(seed, i, 2) - .5) * wide * l, lerp(from.z || 0, to.z || 0, q) + 8 + Math.sin(q * Math.PI) * arc * (.6 + rnd(seed, i, 3) * .8)); dot(x, y, size * s, i % 3 ? el.a : el.c, al); }
    } });
  }
  const onPile = (s, id, a) => { if (a > 0) card(img(id), lie(s, 0, { x: at(s).x - 4, y: at(s).y - 6 }), { tint: rgba(K.grave.d, .8 * (1 - a)) }); };
  // A small chamfered label on the field.
  function tag(text, x, y, el, a, size = 15) {
    if (a <= 0) return;
    g.save(); g.globalAlpha = clamp(a); g.font = `800 ${size}px Orbitron`; g.textAlign = 'center'; g.textBaseline = 'middle';
    const w = g.measureText(text).width / 2 + 12, h = size * .85, box = [[x - w + 7, y - h], [x + w, y - h], [x + w - 7, y + h], [x - w, y + h]];
    poly(box, 'rgba(2, 10, 16, .92)'); line([...box, box[0]], el.a, 1.6); g.fillStyle = '#fff'; g.fillText(text, x, y + 1); g.restore();
  }
  function frame(p, el, a, grow = 1.12, w = 2) { if (a > 0) { const o = outline({ ...p, s: (p.s ?? 1) * grow }); add(() => { line([...o, o[0]], rgba(el.a, a * .4), w * 3); line([...o, o[0]], rgba(el.b, a), w); }); } }
  // Pulled up light under a card about to do something.
  const motes = (t, x, y, el, a, seed = 71) => { if (a > 0) add(() => { for (let i = 0; i < 22; i++) { const k = ((t / 700 + rnd(seed, i)) % 1), [px, py, s] = P(x + (rnd(seed, i, 1) - .5) * 96, y + (rnd(seed, i, 2) - .5) * 124, k * 110); dot(px, py, 6 * s, i % 3 ? el.a : el.c, a * Math.sin(k * Math.PI)); } }); };
  function plate(s, id, a = 1, atk = ST[id][0], def = ST[id][1], color) {
    if (a <= 0) return;
    const q = at(s), [x, y] = P(q.x, q.y + 64, 1), w = 41;
    g.save(); g.globalAlpha = a; g.fillStyle = 'rgba(2, 14, 20, .92)'; g.fillRect(x - w, y - 8, w * 2, 16); g.strokeStyle = color || (q.side > 0 ? 'rgba(25, 240, 255, .45)' : 'rgba(255, 43, 214, .5)'); g.lineWidth = 1; g.strokeRect(x - w, y - 8, w * 2, 16);
    g.font = "12px 'Share Tech Mono'"; g.textBaseline = 'middle'; g.textAlign = 'center'; g.fillStyle = color || '#e6fbff'; g.fillText([atk, def].map(v => (v < 0 ? '?' : Math.round(v))).join('/'), x, y + 1); g.restore();
  }
  // The card's artwork as a soft-edged hologram.
  const holo = {};
  function hologram(id, color) {
    return holo[id + color] ||= (() => {
      const n = 256, c = mk(n, n), k = c.getContext('2d'); k.drawImage(images[`a${id}`], 0, 0, n, n);
      k.globalCompositeOperation = 'color'; k.globalAlpha = .45; k.fillStyle = color; k.fillRect(0, 0, n, n); k.globalAlpha = 1; k.globalCompositeOperation = 'source-over'; k.fillStyle = 'rgba(0, 12, 22, .3)'; for (let y = 0; y < n; y += 4) k.fillRect(0, y, n, 1.6);
      k.globalCompositeOperation = 'destination-in'; for (const v of [[n, 0], [0, n]]) { const gr = k.createLinearGradient(0, 0, ...v); [[0, 'transparent'], [.16, '#000'], [.84, '#000'], [1, 'transparent']].forEach(q => gr.addColorStop(...q)); k.fillStyle = gr; k.fillRect(0, 0, n, n); }
      return c;
    })();
  }
  // An activation both kinds of card share: up it comes, facing you, then back.
  // `set`: it was face down.
  function activation(t, s, id, el, { set = false, up = 0, hold = 560, down = 800, to } = {}) {
    const k = outBack(seg(t, up, up + 200)) * (1 - inOut(seg(t, hold, down))), p = stand(s, k, to);
    const [im, q] = set ? turned(id, p, inOut(seg(t, up, up + 190))) : [img(id), p];
    card(im, q, { glow: clamp(k), color: el.a, white: .7 * env(t, up + 150, up + 200, up + 210, up + 420) });
    frame(q, el, env(t, up + 190, up + 230, up + 260, up + 560), 1.08 + .5 * outC(seg(t, up + 190, up + 560)));
    return q;
  }

  // ---------------------------------------------------------------- the scenes
  // name; today: what the game shows now; note: what this one does.
  // make(v): board: cards at rest, own: slots the scene draws itself, end,
  // under / world / top(t): what it draws below the cards, with them, over all.
  const BOARD = { ym1: ID.dm, om1: ID.jinn, om3: ID.elf, ys1: 'back', os1: 'back', os3: 'back' };
  const bigCard = 'The card fades in large over the field (0.65 s), then is in its zone.';
  const boom = 'The card fades in large with a white boom (0.9 s) and its zone glows. Spells, Traps and monster effects look the same.';
  const slide = 'It slides to the Graveyard in 0.35 s. Destroyed, Tributed, discarded and used cards all go the same way.';
  // The three board wipes' first ideas.
  const wipe = v => { const base = { ym1: ID.dm, ym3: ID.celtic, om1: ID.jinn, om3: ID.elf, os1: 'back' };
        if (v === 'hole') return { board: { ...base, ys2: ID.hole }, own: ['ym1', 'ym3', 'om1', 'om3'], end: 2100, hit: 1380, shake: [[500, 4], [1380, 16]], flash: [[1380, .5]], sounds: [[0, 'activate.wav', .7], [200, 'pack_swell.wav'], [1360, 'pack_boom.wav', 1, .7], [1380, 'destroyed.wav']], dim: t => .65 * env(t, 0, 400, 1400, 1900),
          under: t => { zoneGlow('ys2', K.spell, env(t, 0, 100, 600, 1000)); gate(0, 0, 200 * outC(seg(t, 160, 800)) * (1 - inC(seg(t, 1250, 1380))), K.fusion, env(t, 160, 400, 1370, 1400), t * 2.2); },
          world(t) { ['ym1', 'ym3', 'om1', 'om3'].forEach((s, i) => { const q = at(s), e = inC(seg(t, 380 + i * 60, 1180 + i * 60)), r = Math.hypot(q.x, q.y) * (1 - e), an = Math.atan2(q.y, q.x) - e * 5.5; plate(s, base[s], 1 - seg(t, 200, 340)); if (e < 1) card(img(base[s]), { ...lie(s), x: Math.cos(an) * r, y: Math.sin(an) * r, z: 26 * Math.sin(Math.min(1, e * 1.4) * Math.PI) + (t > 300 ? 3 : 0), rz: lie(s).rz - e * 9, s: 1 - .93 * e }, { tint: rgba(K.fusion.d, .8 * e) }); }); add(() => { const [x, y] = P(0, 0, 6); for (let i = 0; i < 50; i++) { const k = (t / 700 + rnd(17, i)) % 1, q = rnd(17, i, 1) * 7 + k * 3, r = 330 * (1 - k) ** 1.4, [a, b, s] = P(Math.cos(q) * r, Math.sin(q) * r, 4); dot(a, b, 6 * s, i % 3 ? K.fusion.a : K.fusion.c, k * env(t, 250, 500, 1200, 1380)); } star(x, y, 420 * outC(seg(t, 1380, 1480)), K.fusion.a, env(t, 1370, 1390, 1430, 1720), 4); for (const d of [0, 90]) ring(0, 0, 2, 480 * outC(seg(t, 1380 + d, 1960)), K.fusion.b, 5, t > 1380 + d ? 1 - seg(t, 1440, 1960) : 0); }); } };
        if (v === 'raigeki') return { board: { ...base, om0: ID.sangan, ys2: ID.raigeki }, own: ['om0', 'om1', 'om3'], show: ID.raigeki, end: 1800, hit: 420, shake: [[420, 9], [580, 9], [740, 12]], flash: [[420, .25], [740, .3]], sounds: [[0, 'activate.wav', .7], [400, 'pack_thunder_clap.mp3'], [580, 'pack_thunder_dry.mp3', .8], [740, 'destroyed.wav']], dim: t => .6 * env(t, 0, 300, 1000, 1500),
          under: t => zoneGlow('ys2', K.spell, env(t, 0, 100, 600, 1000)),
          world(t) { [['om0', ID.sangan], ['om1', ID.jinn], ['om3', ID.elf]].forEach(([s, id], i) => { const u = t - 420 - i * 160, p = lie(s), [x, y] = P(p.x, p.y, 6); if (u < 40) { plate(s, id, u < 0 ? 1 : 0); card(img(id), p, { white: u > 0 ? 1 : 0 }); } else wreck('burn', img(id), p, u - 40, -1, EL.light); add(() => { const a = env(u, -30, 0, 70, 280); if (a > 0) { for (let j = 0; j < 3; j++) bolt([x + (rnd(5, i, j) - .5) * 260, -60], [x, y], (t / 45 | 0) * 5 + j + i * 20, j ? '#9fd0ff' : '#e8f4ff', j ? 2.5 : 7, a, 60); dot(x, y, 170 * a, '#9fd0ff', a); ring(p.x, p.y, 2, 130 * outC(seg(u, 0, 280)), '#cfe8ff', 3, a); } burst(u / 1000, { x, y, n: 26, speed: 480, life: .5, size: 2.4, shape: 'streak', g: 500, colors: ['#ffffff', '#9fd0ff', '#ffd34d'], seed: 60 + i }); }); lights(u - 420, at(s), at('og'), K.grave, { seed: 41 + i }); }); } };
        return { board: { ...base, ys1: 'back' }, own: ['om1', 'om3', 'ys1'], show: ID.mirror, end: 2100, hit: 900, shake: [[620, 7], [980, 12]], flash: [[900, .4]], sounds: [[0, 'attack.wav', .7], [300, 'activate.wav', 1, 1.1], [620, 'pack_clank.wav'], [880, 'cyber_whoosh.mp3'], [980, 'pack_boom.wav', .8], [1000, 'destroyed.wav']], dim: t => .5 * env(t, 200, 400, 1200, 1700),
          world(t) {
            const o = at('om1'), rush = inC(seg(t, 420, 620)), rb = outC(seg(t, 620, 900)), pa = lie('om1', 0, { y: lerp(lerp(o.y, -22, rush), o.y, rb), z: 60 * env(t, 0, 200, 560, 900) }); const mir = env(t, 420, 560, 900, 1060);
            activation(t - 260, 'ys1', ID.mirror, K.trap, { set: true, hold: 700, down: 900 }); for (const [s, id, p, d] of [['om1', ID.jinn, pa, 0], ['om3', ID.elf, lie('om3'), 70]]) { const u = t - 980 - d; plate(s, id, 1 - (s === 'om1' ? seg(t, 0, 80) : seg(t, 900, 980))); if (u < 0) card(img(id), p, { white: .9 * seg(u, -80, 0) }); else wreck('shatter', img(id), lie(s), u, -1, K.trap); lights(u - 320, at(s), at('og'), K.grave, { seed: 41 + d }); }
            if (mir > 0) { const A = P(-265, 6, 0), B = P(265, 6, 0), h = 150 * outC(seg(t, 420, 580)); add(() => { const gr = g.createLinearGradient(0, A[1], 0, A[1] - h); gr.addColorStop(0, rgba('#bfe8ff', .5 * mir)); gr.addColorStop(1, rgba(K.trap.a, .12 * mir)); poly([A, B, [B[0], B[1] - h], [A[0], A[1] - h]], gr); line([A, [A[0], A[1] - h], [B[0], B[1] - h], B, A], rgba('#e8f8ff', mir), 2.4); for (let i = 0; i < 7; i++) { const x = lerp(A[0], B[0], (i / 7 + t / 2600) % 1); line([[x, A[1]], [x + 34, A[1] - h]], rgba('#ffffff', .35 * mir), 5); } const [x] = P(o.x, 0); hexShield(x, A[1] - 44, t - 620, '#bfe8ff'); for (const s of ['om1', 'om3']) { const q = at(s), b = P(q.x, q.y, 14), a = env(t, 860, 900, 990, 1160), S = [x, A[1] - 46], k = outC(seg(t, 860, 980)), E = [lerp(S[0], b[0], k), lerp(S[1], b[1], k)]; line([S, E], rgba(K.trap.a, a * .6), 18); line([S, E], rgba('#ffffff', a), 6); dot(b[0], b[1], 110, K.trap.b, env(t, 960, 1000, 1010, 1240)); } }); }
          } }; };
  // A strip across the screen: the artwork, name, Level stars, ATK and DEF.
  function cutin(t, id, name, level, [atk, def], CY, face = .42) {
    const say = v => (v < 0 ? '?' : v), size = Math.min(42, 640 / (.86 * Math.max(...name.map(s => s.length))));
      const o = outC(seg(t, 0, 200)), c = inC(seg(t, 1240, 1400)), a = o * (1 - c); if (a <= 0) return;
      const h = 176 * o * (1 - c), y0 = 390 - h, y1 = 390 + h, im = images[`a${id}`]; g.save(); g.beginPath(); g.moveTo(0, y0 + 34); g.lineTo(1280, y0 - 34); g.lineTo(1280, y1 - 34); g.lineTo(0, y1 + 34); g.closePath(); g.clip();
      g.fillStyle = '#031823'; g.fillRect(0, 0, 1280, 800); const w = 940 + t * .05, x = lerp(620, 380, outC(seg(t, 0, 420))) - (t - 420) * .03; g.drawImage(im, x, clamp(390 - w * face, 566 - w, 214), w, w);
      const gr = g.createLinearGradient(x, 0, x + 300, 0); gr.addColorStop(0, '#031823'); gr.addColorStop(1, 'rgba(3, 24, 35, 0)'); g.fillStyle = gr; g.fillRect(0, 0, x + 300, 800); g.globalCompositeOperation = 'lighter';
      for (let i = 0; i < 40; i++) { const l = 120 + rnd(91, i) * 300, q = ((rnd(91, i, 1) * 1900 - t * (1.4 + rnd(91, i, 2) * 2)) % 1900 + 1900) % 1900 - 300; g.fillStyle = rgba(i % 3 ? CY : '#ffffff', .22); g.fillRect(q, lerp(180, 600, rnd(91, i, 3)), l, 1 + rnd(91, i, 4) * 3); }
      g.restore(); add(() => { for (const y of [y0, y1]) { line([[0, y + 34], [1280, y - 34]], rgba(CY, .4), 10); line([[0, y + 34], [1280, y - 34]], '#ffffff', 2.5); } });
      g.save(); g.globalAlpha = seg(t, 160, 300) * (1 - c); g.translate(lerp(-40, 60, outC(seg(t, 160, 380))), 0); g.transform(1, -.053, -.1, 1, 0, 0); g.textBaseline = 'middle'; g.font = `900 ${size}px Orbitron`; g.lineWidth = 8; g.lineJoin = 'round'; g.strokeStyle = 'rgba(2, 10, 16, .9)'; name.forEach((s, i) => { g.strokeText(s, 40, 372 + i * 48); g.fillStyle = i ? '#fff' : CY; g.fillText(s, 40, 372 + i * 48); });
      g.font = '800 22px Orbitron'; g.strokeText(`ATK ${say(atk)} / DEF ${say(def)}`, 40, 474); g.fillStyle = '#ffd34d'; g.fillText(`ATK ${say(atk)} / DEF ${say(def)}`, 40, 474);
      for (let i = 0; i < level; i++) { const u = t - 380 - i * 50, k = outBack(seg(u, 0, 160)); if (u < 0) continue; const X = 56 + i * 36, R = 15 * k * (1 + 1.6 * (1 - seg(u, 0, 160))), pts = Array.from({ length: 10 }, (_, j) => { const q = -Math.PI / 2 + j * Math.PI / 5, r = j % 2 ? R * .45 : R; return [X + Math.cos(q) * r, 324 + Math.sin(q) * r]; }); poly(pts, '#ffd34d'); add(() => dot(X, 324, 30, '#ffd34d', env(u, 0, 80, 100, 320))); } g.restore();
  }
  const KIT = { G: () => g, K, ID, BOARD, FACE, at, lie, hand, lerpPose, img, turned, stand, mid3, zoneGlow, pillar, seal, gate, land, lights, tag, frame, motes, plate, hologram, activation, onPile, num, starAt, bring, offers, cutin, ST };
  // The sigil effects lab (sigil-fx.html) is this page with its own effects:
  // { make(kit), chosen, word (what a first idea is) }.
  const LAB2 = window.FX_LAB;
  const NEW = window.CARD_FX_IDEAS(KIT), PICKED = window.CARD_FX_PICKS(KIT), CHOSEN = LAB2?.chosen || window.CARD_FX_CHOSEN;
  const SH = window.CARD_FX_IDEAS.shared;
  const FX = {
    // ---- summons
    normal: { group: 'Summons', name: 'Normal Summon', today: bigCard, v: { drop: 'Drop', build: 'Data build' }, cards: [ID.celtic],
      note: { drop: 'Played from the hand, it hangs for a moment, then lands with weight.',  build: 'The card becomes data on its way to the zone, and the zone prints it from the bottom up.' },
      make: v => (v === 'drop' ? { own: ['ym2'], hand: 2, end: 1050, hit: 470, shake: [[470, 5]], sounds: [[0, 'cyber_whoosh.mp3', .6], [440, 'summon.wav']],
        under: t => zoneGlow('ym2', K.you, .8 * env(t, 60, 260, 440, 480)),
        world(t) {
          const up = { ...lie('ym2'), z: 150, rx: FACE * .8, s: 1.45 }, p = t < 300 ? lerpPose(hand(2), up, outC(seg(t, 0, 300)), 30) : lerpPose(up, lie('ym2'), inC(seg(t, 370, 470)));
          card(img(ID.celtic), p, { glow: .5 * env(t, 100, 300, 420, 700), color: CY, white: .8 * env(t, 460, 475, 480, 640) }); land(t - 470, 'ym2', K.you); plate('ym2', ID.celtic, seg(t, 620, 760));
        } } : { own: ['ym2'], hand: 2, end: 1150, hit: 700, sounds: [[0, 'cyber_popin.mp3'], [640, 'summon.wav']],
        under: t => { zoneGlow('ym2', K.you, env(t, 0, 120, 700, 1000)); },
        world(t) {
          const q = t - 90, el = K.you; lights(t, hand(2), at('ym2'), el, { dur: 260, gap: 160 });
          if (q > 0 && q < 610) wreck('rise', img(ID.celtic), lie('ym2'), 610 - q, 1, el); else if (q >= 610) card(img(ID.celtic), lie('ym2'), { white: .9 * (1 - seg(t, 700, 900)), glow: 1 - seg(t, 700, 1000), color: CY });
          const y = lerp(142, 18, seg(t, 160, 700)); if (t > 100 && t < 720) add(() => { const a = P(26 - 80, y, 3), b = P(54, y, 3); line([a, b], rgba(CY, .5), 9); line([a, b], '#fff', 2); });
          plate('ym2', ID.celtic, seg(t, 800, 940));
        } }) },
    tribute: { group: 'Summons', name: 'Tribute Summon', today: 'The Tributes slide to the Graveyard, then the monster is shown like any other Summon.', v: { light: 'Light' }, cards: [ID.bewd, ID.sangan, ID.kuriboh],
      note: 'The Tributes turn to light, the light goes into the zone, and the monster comes down on it from high up. It hits harder than a Normal Summon.',
      make: () => ({ board: { ...BOARD, ym1: ID.sangan, ym3: ID.kuriboh }, own: ['ym1', 'ym2', 'ym3'], hand: 4, end: 1850, hit: 1180, shake: [[1180, 15]], flash: [[1180, .3]], sounds: [[0, 'pack_rise.wav', .7, 1.2], [1120, 'summon.wav'], [1180, 'pack_boom.wav', .9, .9]], dim: t => .35 * env(t, 0, 300, 1300, 1700),
        under(t) { seal(0, 80, 92 * outC(seg(t, 260, 620)), K.tribute, env(t, 260, 500, 1160, 1450), t, 3); },
        world(t) {
          for (const [s, id, d] of [['ym1', ID.sangan, 0], ['ym3', ID.kuriboh, 110]]) {
            const u = t - d, p = lie(s, 0, { z: 40 * outC(seg(u, 0, 220)) }); pillar(p.x, p.y, 40, 330, K.tribute, env(u, 60, 260, 380, 700));
            if (u < 230) card(img(id), p, { white: seg(u, 60, 230), glow: seg(u, 0, 200), color: K.tribute.a }); else wreck('rise', img(id), p, u - 230, 1, K.tribute);
            lights(u - 330, { ...at(s), z: 50 }, at('ym2'), K.tribute, { arc: 150, seed: 41 + d });
          }
          pillar(0, 80, 52, 620, K.tribute, env(t, 800, 1000, 1180, 1500));
          if (t > 820) { const hi = { ...lie('ym2'), z: 330, rx: FACE, s: 1.5 }, p = t < 1080 ? { ...hi, z: 360 - 30 * seg(t, 820, 1080), ry: (1 - outC(seg(t, 820, 1060))) * 1.5 } : lerpPose(hi, lie('ym2'), inC(seg(t, 1080, 1180))); card(img(ID.bewd), p, { white: Math.max(1 - seg(t, 820, 1040), env(t, 1170, 1185, 1200, 1460)), glow: 1 - seg(t, 1300, 1700), color: K.tribute.a }); }
          land(t - 1180, 'ym2', K.tribute, 1.8); if (t > 1180) add(() => starAt(P(0, 80, 8), 230 * outC(seg(t, 1180, 1260)), K.tribute.a, 1 - seg(t, 1200, 1400), 4)); plate('ym2', ID.bewd, seg(t, 1400, 1560));
        } }) },
    special: { group: 'Summons', name: 'Special Summon', today: bigCard + ' Its sound is the only difference from a Normal Summon.', v: { gate: 'Gate', beam: 'Beam' }, cards: [ID.breaker],
      note: { gate: 'A hole opens in the zone and the monster rises out of it. It doesn’t start from the hand, so it can’t be taken for a Normal Summon.',  beam: 'It comes down a column of light, turning as it falls.' },
      make: v => (v === 'gate' ? { own: ['ym2'], end: 1250, hit: 880, shake: [[880, 5]], sounds: [[0, 'cyber_whoosh.mp3', .8, .8], [260, 'specialsummon.wav']], dim: t => .25 * env(t, 0, 200, 850, 1150),
        under: t => gate(0, 80, 76 * outBack(seg(t, 0, 280)) * (1 - inC(seg(t, 780, 960))), K.fusion, 1, t),
        world(t) {
          const k = outC(seg(t, 220, 620)), up = { ...lie('ym2'), z: 92, rx: FACE * 1.5, s: 1.25 }, p = t < 760 ? { ...up, z: lerp(-10, 92, k), s: lerp(.25, 1.25, k) } : lerpPose(up, lie('ym2'), inC(seg(t, 760, 880)));
          motes(t, 0, 80, K.fusion, env(t, 120, 300, 700, 900)); if (t > 220) card(img(ID.breaker), p, { white: 1 - seg(t, 240, 560), glow: 1 - seg(t, 800, 1150), color: K.fusion.a }); land(t - 880, 'ym2', K.fusion); plate('ym2', ID.breaker, seg(t, 1000, 1140));
        } } : { own: ['ym2'], end: 1150, hit: 760, shake: [[760, 5]], sounds: [[0, 'specialsummon.wav']],
        under: t => seal(0, 80, 80 * outC(seg(t, 0, 260)), K.you, env(t, 0, 160, 700, 980), t, 4),
        world(t) { pillar(0, 80, 46 * outC(seg(t, 60, 260)), 640, K.you, env(t, 60, 240, 620, 900)); const e = inOut(seg(t, 160, 760)), p = { ...lie('ym2'), z: 420 * (1 - e), rx: FACE * (1 - e), rz: (1 - e) * 2.6 }; if (t > 160) card(img(ID.breaker), p, { white: 1 - seg(t, 500, 860), glow: 1 - seg(t, 760, 1050), color: CY }); land(t - 760, 'ym2', K.you, 1.1); plate('ym2', ID.breaker, seg(t, 880, 1020)); } }) },
    flip: { group: 'Summons', name: 'Flip Summon', today: 'The card turns over (0.35 s), then is shown large.', v: { snap: 'Snap' }, cards: [ID.bug],
      note: 'Light leaks from under the card, it jumps, and turns over with a snap.',
      make: () => ({ board: { ...BOARD, ym2: 'back' }, own: ['ym2'], end: 1150, hit: 420, shake: [[560, 5]], sounds: [[300, 'flip.wav'], [540, 'summon.wav', .7]],
        world(t) {
          const j = env(t, 0, 200, 260, 320) * 2.4, hop = Math.sin(seg(t, 280, 560) * Math.PI), e = inOut(seg(t, 300, 540)), def = 1 - inOut(seg(t, 300, 540));
          const [im, p] = turned(ID.bug, { ...lie('ym2'), rz: Math.PI / 2 * def, x: Math.sin(t / 13) * j, z: 120 * hop }, e); zoneGlow('ym2', K.mon, env(t, 0, 240, 560, 760)); add(() => dot(...P(0, 80, 4).slice(0, 2), 120 * env(t, 0, 280, 560, 700), K.mon.a, .8));
          card(im, p, { glow: env(t, 0, 260, 600, 950), color: K.mon.a, white: env(t, 400, 430, 440, 640) }); add(() => starAt(P(0, 80, 60), 170 * outC(seg(t, 410, 500)), K.mon.a, env(t, 400, 420, 460, 660), 8)); land(t - 560, 'ym2', K.mon); plate('ym2', ID.bug, seg(t, 700, 840));
        } }) },
    set: { group: 'Summons', name: 'Set', today: 'Only the Set sound; the card moves from the hand to its zone in 0.15 s or so.', v: { lock: 'Lock on' }, cards: [ID.mirror],
      note: 'Quiet on purpose. It lies down face down, brackets close on it, and a scan line locks it.',
      make: () => ({ own: ['ys2'], hand: 2, end: 800, hit: 330, sounds: [[260, 'set.wav']],
        world(t) {
          const p = lerpPose({ ...hand(2) }, lie('ys2'), inOut(seg(t, 0, 330)), 50), [im, q] = turned(ID.mirror, p, 1 - inOut(seg(t, 40, 260))); card(im, q);
          const c = 1.5 - .42 * outC(seg(t, 260, 460)), a = env(t, 260, 340, 500, 760), o = outline({ ...lie('ys2'), s: c }); add(() => { for (let i = 0; i < 4; i++) { const m = o[i], n1 = o[(i + 1) % 4], n0 = o[(i + 3) % 4], q2 = (n, k) => [lerp(m[0], n[0], k), lerp(m[1], n[1], k)]; line([q2(n0, .22), m, q2(n1, .22)], rgba(CY, a), 2.4); } const y = lerp(155, 273, seg(t, 420, 640)); if (t > 420 && t < 640) line([P(-40, y, 2), P(40, y, 2)], rgba(CY, .9), 2); });
        } }) },
    fusion: { group: 'Summons', name: 'Fusion Summon', today: 'The materials spiral into the middle and burst, the Fusion Monster is shown, then fades (2.6 s). It already has its own look.', v: { vortex: 'Vortex' }, cards: [ID.gaia, ID.curse, ID.champion, ID.poly],
      note: 'The same idea, but on the field: the materials leave their zones, a vortex takes them in, and the Fusion Monster flies out of it to its own zone. Here one comes from the field and one from the hand.',
      make: () => ({ ...SH.FUSE, handUntil: 180, end: 2350, hit: 1080, shake: [[1080, 9], [1800, 9]], flash: [[1080, .55]], sounds: [[0, 'activate.wav', .7], [260, 'fusion.wav'], [1080, 'pack_boom.wav', .8], [1760, 'specialsummon.wav', .8]], dim: t => .55 * env(t, 100, 400, 1500, 1950),
        under(t) { zoneGlow('ys2', K.spell, env(t, 0, 100, 500, 800)); },
        world(t) {
          SH.fuseSpell(t, 1900);
          gate(0, -20, 120 * outC(seg(t, 220, 620)) * (1 - inC(seg(t, 1200, 1480))), K.fusion, env(t, 220, 420, 1200, 1480), t * 1.8, 90);
          for (const [s, id, o] of [['ym1', ID.gaia, Math.PI], ['h3', ID.curse, 0]]) { const e = seg(t, 180, 1060), r = 150 * (1 - inC(e)), an = o + inC(e) * 9 + e * 2, k = outC(seg(t, 180, 460)); if (s === 'ym1') plate(s, id, 1 - seg(t, 180, 260)); if (t < 1070 && (t > 180 || s === 'ym1')) card(img(id), lerpPose(s === 'h3' ? hand(3) : lie(s), { x: Math.cos(an) * r, y: -20 + Math.sin(an) * r * .8, z: 110, rx: FACE * .7, rz: inC(e) * 5, s: 1.15 * (1 - .8 * inC(e)) }, k), { white: seg(t, 700, 1050) * .9, glow: k, color: K.fusion.a }); }
          const [cx, cy] = P(0, -20, 95); add(() => { dot(cx, cy, 170 * env(t, 500, 1080, 1100, 1500), K.fusion.a, env(t, 500, 1080, 1100, 1500)); star(cx, cy, 330 * outC(seg(t, 1070, 1180)), K.fusion.b, env(t, 1060, 1090, 1140, 1420), 6); burst((t - 1080) / 1000, { x: cx, y: cy, n: 60, speed: 620, life: .8, size: 3, colors: [K.fusion.a, K.fusion.b, K.fusion.c], seed: 8 }); for (let i = 0; i < 4 && t > 400 && t < 1080; i++) { const q = rnd(t / 50 | 0, i) * 7; bolt([cx, cy], [cx + Math.cos(q) * 120, cy + Math.sin(q) * 80], (t / 50 | 0) + i * 9, K.fusion.b, 1.4, .8, 12); } });
          if (t > 1090) { const show = { x: 0, y: -10, z: 150, rx: FACE, s: 2.1 }, p = t < 1690 ? { ...show, s: 2.1 * outBack(seg(t, 1090, 1330)), ry: (1 - outC(seg(t, 1090, 1400))) * -2.4 } : lerpPose(show, lie('ym2'), inC(seg(t, 1690, 1800))); if (p.s > .05) card(img(ID.champion), p, { white: Math.max(1 - seg(t, 1100, 1400), env(t, 1790, 1805, 1810, 2000)), glow: 1 - seg(t, 1850, 2200), color: K.fusion.a }); }
          land(t - 1800, 'ym2', K.fusion, 1.5); plate('ym2', ID.champion, seg(t, 1980, 2120));
        } }) },
    ritual: { group: 'Summons', name: 'Ritual Summon', today: 'The Tributes slide to the Graveyard, then the monster is shown like any Special Summon.', cards: [ID.skull, ID.sangan, ID.bls, ID.blackRitual], v: { circle: 'Circle' }, c: { both: 'Hand + field', hand: 'Hand only', field: 'Field only' },
      note: 'The Ritual Spell draws a circle, and eight flames light round it, one for each Level the monster needs. The Tributes come to either side of it, from the hand or the field, and burn blue. The Ritual Monster rises inside.',
      make: (v, c) => ({ ...SH.rite(c), handUntil: [1380, 180], end: 2350, hit: 1560, shake: [[1880, 10]], flash: [[1560, .35]], sounds: [[0, 'activate.wav', .7], [240, 'pack_swell.wav', .8], [760, 'pack_fire.wav', .7], [1560, 'specialsummon.wav'], [1880, 'pack_boom.wav', .6]], dim: t => .55 * env(t, 80, 400, 1800, 2150),
        under(t) { seal(0, 60, 150 * outC(seg(t, 200, 520)), K.ritual, env(t, 200, 420, 1850, 2150), t, 4); seal(0, 60, 104 * outC(seg(t, 320, 640)), K.ritual, .7 * env(t, 320, 520, 1850, 2100), -t, 3); },
        world(t) {
          SH.riteSpell(t, 1950);
          offers(c).forEach(([id, src], i) => { const spot = { x: i ? 212 : -212, y: 80, z: 26, rx: 0, rz: 0, s: 1 }, d = i * 130, b = bring(t, id, src, spot, 180, 600), u = t - 700 - d; if (b && u < 200) card(b[0], b[1], { white: .5 * seg(u, 60, 200), glow: Math.max(seg(u, 0, 180), .5 * seg(t, 180, 500)), color: K.ritual.a }); else if (u >= 200) wreck('burn', img(id), spot, u - 200, 1, K.ritual); lights(u - 330, { ...spot, z: 40 }, { x: 0, y: 70, z: 30 }, K.ritual, { arc: 60, seed: 60 + i }); lights(u - 420, spot, at('yg'), K.grave, { n: 12, seed: 80 + i }); });
          for (let i = 0; i < 8; i++) { const q = -Math.PI / 2 + i * Math.PI / 4, on = 300 + i * 52, a = env(t, on, on + 90, 1800, 2050); if (a <= 0) continue; const [x, y, s] = P(Math.cos(q) * 150, 60 + Math.sin(q) * 150, 4); add(() => { for (let j = 0; j < 6; j++) { const k = ((t / 420 + rnd(90 + i, j)) % 1); dot(x + (rnd(90 + i, j, 1) - .5) * 10, y - k * 40 * s, 15 * s * (1 - k), j % 3 ? K.ritual.a : K.ritual.c, a * (1 - k)); } dot(x, y - 6, 34 * env(t, on, on + 60, on + 80, on + 260), K.ritual.c, .9); }); }
          pillar(0, 80, 66, 640, K.ritual, env(t, 1300, 1560, 1650, 1980));
          const up = { ...lie('ym2'), z: 130, rx: FACE, s: 1.7 }, b = bring(t, ID.bls, 'h1', { ...up, z: 20, s: .8 }, 1380, 1540); if (b && t < 1540) card(b[0], b[1], { white: seg(t, 1400, 1540), glow: 1, color: K.ritual.a });
          if (t >= 1540) { const k = outC(seg(t, 1540, 1720)), p = t < 1780 ? { ...up, z: lerp(20, 130, k), s: lerp(.8, 1.7, k) } : lerpPose(up, lie('ym2'), inC(seg(t, 1780, 1880))); card(img(ID.bls), p, { white: Math.max(1 - seg(t, 1560, 1760), env(t, 1870, 1885, 1890, 2060)), glow: 1 - seg(t, 1950, 2250), color: K.ritual.a }); }
          land(t - 1880, 'ym2', K.ritual, 1.6); plate('ym2', ID.bls, seg(t, 2060, 2200));
        } }) },
    token: { group: 'Summons', name: 'Tokens', today: 'Each Token is shown large in turn, 0.65 s each: 2.6 s for Scapegoat’s four.', v: { pop: 'Pop' }, cards: [ID.sheep, ID.scapegoat],
      note: 'They pop up one after another with a bounce. All four take about a second.',
      make: () => ({ board: { om1: ID.jinn, om3: ID.elf, os1: 'back', ym1: ID.dm, ys2: ID.scapegoat }, own: ['ym0', 'ym2', 'ym3', 'ym4'], end: 1150, hit: 200, sounds: [0, 1, 2, 3].map(i => [150 + i * 130, 'token.wav', .8, 1 + i * .08]),
        under: t => zoneGlow('ys2', K.spell, env(t, 0, 80, 500, 900)),
        world(t) { ['ym0', 'ym2', 'ym3', 'ym4'].forEach((s, i) => { const u = t - 150 - i * 130; if (u < 0) return; const k = outBack(seg(u, 0, 260)), hop = Math.sin(seg(u, 0, 300) * Math.PI) * 60; card(img(ID.sheep), { ...lie(s, 1), z: hop, s: Math.max(.05, k) }, { white: 1 - seg(u, 0, 240) }); const [x, y] = P(at(s).x, at(s).y, 6); add(() => { burst(u / 1000, { x, y, n: 18, speed: 260, life: .45, size: 2.6, colors: ['#ffffff', K.spell.b, '#ffd0ea'], seed: 80 + i }); ring(at(s).x, at(s).y, 2, 70 * outC(seg(u, 0, 280)), '#ffffff', 2, 1 - seg(u, 40, 280)); }); plate(s, ID.sheep, seg(u, 340, 460)); }); } }) },
    boss: { group: 'Summons', name: 'Ace entrance', today: 'Nothing special: the strongest monsters are shown like any other.', v: { cutin: 'Cut-in' }, cards: [ID.bewd],
      note: 'A cut-in for a Level 8 or higher monster, or a duelist’s ace: its artwork crosses the screen, its Level stars land in a row, then it slams down.',
      make: () => ({ own: ['ym2'], hand: 4, end: 2150, hit: 1500, shake: [[1500, 17]], flash: [[1500, .4]], sounds: [[0, 'cyber_whoosh.mp3'], [180, 'pack_roar.wav', .9], [1440, 'summon.wav'], [1500, 'pack_boom.wav', 1, .85]], dim: t => .6 * env(t, 0, 160, 1350, 1750),
        world(t) { if (t > 1360) { const hi = { ...lie('ym2'), z: 330, rx: FACE, s: 1.9 }; card(img(ID.bewd), t < 1400 ? hi : lerpPose(hi, lie('ym2'), inC(seg(t, 1400, 1500))), { white: Math.max(1 - seg(t, 1360, 1440), env(t, 1490, 1505, 1520, 1780)), glow: 1 - seg(t, 1650, 2050), color: CY }); } land(t - 1500, 'ym2', K.you, 2); if (t > 1500) add(() => starAt(P(0, 80, 8), 260 * outC(seg(t, 1500, 1580)), CY, 1 - seg(t, 1520, 1760), 4)); plate('ym2', ID.bewd, seg(t, 1750, 1900)); },
        top: t => cutin(t, ID.bewd, ['BLUE-EYES', 'WHITE DRAGON'], 8, ST[ID.bewd], CY) }) },
    // ---- activations
    spell: { group: 'Activations', name: 'Spell', today: boom, v: { stand: 'Stand up', project: 'Projection' }, cards: [ID.pot],
      note: { stand: 'The card rises to face you over a seal, and a pulse crosses the field.',  project: 'The card stays put and throws its artwork up as a hologram, with its name.' },
      make: v => ({ board: { ...BOARD, ys2: ID.pot }, own: ['ys2'], end: 1150, hit: 210, shake: [[210, 3]], sounds: [[0, 'activate.wav']], dim: t => .35 * env(t, 0, 160, 620, 900),
        under(t) { seal(0, 214, 100 * outBack(seg(t, 40, 260)), K.spell, env(t, 40, 180, 640, 900), t, 3); add(() => { for (const d of [200, 320]) ring(0, 214, 1, 620 * outC(seg(t, d, d + 620)), K.spell.a, 3, .55 * (1 - seg(t, d + 100, d + 620))); }); },
        world(t) {
          if (v === 'stand') { motes(t, 0, 214, K.spell, env(t, 100, 260, 560, 800)); activation(t, 'ys2', ID.pot, K.spell); return; }
          card(img(ID.pot), lie('ys2', 0, { z: 14 * env(t, 0, 140, 700, 900) }), { glow: env(t, 0, 140, 700, 1000), color: K.spell.a, white: .7 * env(t, 0, 120, 130, 320) }); const a = env(t, 80, 260, 700, 900), k = outC(seg(t, 80, 340)), [x, y] = P(0, 214, 10), w = 300 * k; if (a <= 0) return;
          add(() => { const gr = g.createLinearGradient(0, y, 0, y - 330); gr.addColorStop(0, rgba(K.spell.a, .6 * a)); gr.addColorStop(1, rgba(K.spell.a, 0)); poly([[x - 40, y], [x - w / 2, y - 330], [x + w / 2, y - 330], [x + 40, y]], gr); }); g.save(); g.globalAlpha = a; g.drawImage(hologram(ID.pot, K.spell.a), x - w / 2, y - 70 - w, w, w); g.restore(); tag('POT OF GREED', x, y - 62, K.spell, a);
        } }) },
    trap: { group: 'Activations', name: 'Trap', today: boom, v: { snap: 'Snap' }, cards: [ID.mirror],
      note: 'Magenta, and faster than a Spell: the Set card snaps over, square shockwaves go out, and the edges of the screen flash.',
      make: () => ({ board: { ...BOARD, ys2: 'back' }, own: ['ys2'], end: 1050, hit: 150, shake: [[150, 8]], sounds: [[0, 'flip2.wav'], [120, 'activate.wav', 1, 1.12]], dim: t => .4 * env(t, 0, 100, 520, 800),
        under(t) { seal(0, 214, 104 * outBack(seg(t, 60, 220)), K.trap, env(t, 60, 150, 600, 850), -t * 1.6, 4); },
        world(t) { activation(t, 'ys2', ID.mirror, K.trap, { set: true, up: -20, hold: 520, down: 720 }); add(() => { for (const d of [150, 230, 310]) { const r = 400 * outC(seg(t, d, d + 420)), a = 1 - seg(t, d + 40, d + 420); if (t > d && a > 0) { const pts = [[-r, 0], [0, -r], [r, 0], [0, r]].map(p => P(p[0], 214 + p[1], 2)); line([...pts, pts[0]], rgba(K.trap.a, a), 3); } } }); },
        top(t) { const a = env(t, 120, 160, 180, 460) * .55; if (a > 0) add(() => { for (const x of [0, 1280]) { const gr = g.createLinearGradient(x, 0, x ? 1080 : 200, 0); gr.addColorStop(0, rgba(K.trap.a, a)); gr.addColorStop(1, rgba(K.trap.a, 0)); g.fillStyle = gr; g.fillRect(x ? 1080 : 0, 0, 200, 800); } }); } }) },
    effect: { group: 'Activations', name: 'Monster effect', today: boom, v: { bolt: 'Bolt' }, cards: [ID.breaker],
      note: 'Amber. The monster glows and throws the effect at its target, so you can see where it came from and what it hits. Here Breaker removes its Spell Counter to destroy a Set card.',
      make: () => ({ board: { ...BOARD, ym2: ID.breaker }, own: ['ym2', 'os3'], end: 1450, hit: 640, shake: [[640, 6]], sounds: [[0, 'activate.wav', .8], [120, 'removecounter.wav'], [460, 'cyber_whoosh.mp3', .8], [640, 'destroyed.wav']], dim: t => .35 * env(t, 0, 160, 900, 1200),
        under(t) { add(() => { for (const d of [0, 140, 280]) ring(0, 80, 2, 110 * outC(seg(t, d, d + 380)), K.mon.a, 3, 1 - seg(t, d + 60, d + 380)); }); },
        world(t) {
          const a = P(0, 80, 60), o = at('os3'), b = P(o.x, o.y, 14); card(img(ID.breaker), lie('ym2', 0, { z: 46 * env(t, 0, 200, 640, 900), rx: FACE * .5 * env(t, 0, 200, 640, 900) }), { glow: env(t, 0, 180, 700, 1000), color: K.mon.a, white: .6 * env(t, 0, 100, 110, 300) }); plate('ym2', ID.breaker, 1 - env(t, 0, 80, 800, 920));
          if (t < 660) card(img('back'), lie('os3'), { white: .9 * seg(t, 630, 660) }); else wreck('shatter', img('back'), lie('os3'), t - 660, -1, K.mon); lights(t - 900, o, at('og'), K.grave);
          add(() => { const c = env(t, 100, 420, 440, 480); dot(a[0], a[1] - 20, 40 * c, K.mon.a, c); dot(a[0], a[1] - 20, 16 * c, '#fff', c); const h = inC(seg(t, 460, 640)); if (t > 460 && t < 660) for (let i = 0; i < 9; i++) { const q = clamp(h - i * .045), x = lerp(a[0], b[0], q), y = lerp(a[1] - 20, b[1], q) - Math.sin(q * Math.PI) * 50; dot(x, y, 26 * (1 - i / 10), i ? K.mon.a : '#fff', 1 - i / 10); } if (t > 640) star(b[0], b[1], 130 * outC(seg(t, 640, 720)), K.mon.a, 1 - seg(t, 660, 860), 7); });
        } }) },
    solo: { group: 'Activations', name: 'Monster effect, no target', today: boom, v: {}, cards: [ID.captain], c: { summon: 'Summons', draw: 'Draws' }, note: '' },
    chain: { group: 'Activations', name: 'Chain', today: 'Each activation plays the same boom. Nothing on the field shows the links or their order, and nothing plays as the Chain starts to resolve.', v: { links: 'Chained cards' }, cards: [ID.raigeki, ID.jammer, ID.tools],
      note: 'Each card stands up with its link number, chained to the one before. The links then break from the last to the first. Here Seven Tools stops Magic Jammer, so Raigeki goes through.',
      make: () => ({ board: { ym1: ID.dm, ym3: ID.celtic, om3: ID.elf, os3: ID.raigeki, ys2: 'back', os1: 'back' }, own: ['os3', 'ys2', 'os1', 'ym1', 'ym3'], end: 3300, hit: 1500, marks: [[0, 'link 1'], [450, 'link 2'], [900, 'link 3'], [1500, 'resolve 3'], [1950, 'resolve 2'], [2350, 'resolve 1']], shake: [[1650, 5], [2450, 12]], flash: [[2450, .35]], sounds: [[0, 'activate.wav'], [450, 'activate.wav', 1, 1.08], [560, 'chain.wav'], [900, 'activate.wav', 1, 1.16], [1010, 'chain.wav', 1, 1.1], [1500, 'cyber_select.mp3'], [1650, 'destroyed.wav', .8], [2350, 'pack_thunder_clap.mp3', .8], [2480, 'destroyed.wav']], dim: t => .5 * env(t, 0, 200, 2700, 3100),
        world(t) {
          const L = [['os3', ID.raigeki, K.spell, 0, 2350, false], ['ys2', ID.jammer, K.trap, 450, 1950, true], ['os1', ID.tools, K.trap, 900, 1500, true]], pos = L.map(([s]) => stand(s, 1, { s: 1.35, y: at(s).y + (s[0] === 'o' ? 22 : -6) }));
          for (const [s, id, d] of [['ym1', ID.dm, 0], ['ym3', ID.celtic, 90]]) { const u = t - 2450 - d, p = lie(s); if (u < 0) { card(img(id), p); plate(s, id); } else wreck('burn', img(id), p, u, 1, EL.light); lights(u - 300, at(s), at('yg'), K.grave, { seed: 41 + d }); if (u > -60) add(() => { const a = env(u, -60, -20, 40, 240), [x, y] = P(p.x, p.y, 5); bolt([x + 60, -40], [x, y], (t / 40 | 0) + d, '#cfe8ff', 6, a, 44); dot(x, y, 130, '#9fd0ff', a); }); }
          L.forEach(([s, id, el, on, off, set], i) => {
            const neg = i === 1, k = outBack(seg(t, on, on + 220)) * (1 - inOut(seg(t, off + 260, off + 460))), p = lerpPose(lie(s), pos[i], k); if (neg && t > 1650) p.x += Math.sin(t / 9) * 7 * env(t, 1650, 1660, 1700, 1850);
            const [im, q] = set ? turned(id, p, inOut(seg(t, on, on + 200))) : [img(id), p]; const grey = neg ? seg(t, 1650, 1800) : 0;
            if (t < off + 480) card(im, q, { glow: k > 0 ? clamp(k) * (1 - grey) : 0, color: el.a, white: Math.max(.7 * env(t, on + 150, on + 220, on + 230, on + 420), .8 * env(t, off, off + 60, off + 80, off + 260)), tint: grey ? `rgba(20, 24, 34, ${.7 * grey})` : undefined }); else wreck('rise', img(id), lie(s), t - off - 480, 1, K.grave);
            if (i && t > on + 60) { const a = mid3(pos[i - 1]), b = mid3(pos[i]), e = outC(seg(t, on + 60, on + 300)), br = seg(t, off + 60, off + 460); if (br < 1) { const n = Math.round(Math.hypot(b[0] - a[0], b[1] - a[1]) / 17), an = Math.atan2(b[1] - a[1], b[0] - a[0]); for (let j = 0; j <= n * e; j++) { g.save(); g.globalAlpha = 1 - br; g.translate(lerp(a[0], b[0], j / n) + (rnd(3, j) - .5) * 90 * br, lerp(a[1], b[1], j / n) + (rnd(4, j) - .5) * 60 * br + 130 * br * br); g.rotate(an + rnd(5, j) * 5 * br); g.beginPath(); g.ellipse(0, 0, 12, j % 2 ? 6 : 2.4, 0, 0, 7); g.lineWidth = 5; g.strokeStyle = 'rgba(0, 0, 0, .7)'; g.stroke(); g.lineWidth = 2.6; g.strokeStyle = j % 2 ? '#ffe9b0' : '#ffc34d'; g.stroke(); g.restore(); } } }
          });
          L.forEach(([, , el, on, off], i) => { const [x, y, s] = mid3(pos[i]), a = env(t, on + 120, on + 220, off + 200, off + 380), z = 1 + 1.5 * (1 - outC(seg(t, on + 120, on + 280))) + .5 * env(t, off, off + 80, off + 90, off + 240); if (a > 0) { const cx = x + 58 * s, cy = y - 66 * s, r = 19 * z, hex = Array.from({ length: 7 }, (_, j) => [cx + Math.sin(j / 3 * Math.PI) * r, cy + Math.cos(j / 3 * Math.PI) * r]); g.save(); g.globalAlpha = a; poly(hex, '#02070d'); line(hex, '#ffc34d', 3); g.font = `900 ${20 * z}px Orbitron`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.fillStyle = '#fff'; g.fillText(i + 1, cx, cy + 1); g.restore(); } });
          const q = mid3(pos[1]), a3 = mid3(pos[2]); add(() => { const a = env(t, 1560, 1620, 1660, 1860); if (a > 0) { bolt(a3, q, t / 40 | 0, K.red.a, 4, a, 26); star(q[0], q[1], 130, K.red.a, a, 4); } }); tag('NEGATED', q[0], q[1], K.red, env(t, 1660, 1720, 2080, 2220), 17);
        } }) },
    negate: { group: 'Activations', name: 'Negated', today: 'The negated card is shown large again with the activation boom and the “destroyed” sound.', v: { signal: 'Bad signal' }, cards: [ID.hole, ID.jammer],
      note: 'The card breaks up like a bad signal, two strokes cross it out, its colour drains, and it drops and shatters. It can’t be taken for an activation.',
      make: () => ({ board: { ...BOARD, os2: ID.hole, ys2: ID.jammer }, own: ['os2'], end: 1650, hit: 420, shake: [[420, 6], [1010, 4]], sounds: [[0, 'activate.wav', .7], [400, 'pack_clank.wav'], [420, 'cyber_click.mp3'], [1010, 'destroyed.wav']], dim: t => .45 * env(t, 0, 160, 1050, 1350),
        under: t => { zoneGlow('ys2', K.trap, env(t, 200, 300, 500, 800)); seal(0, -214, 90 * outC(seg(t, 0, 200)), K.spell, env(t, 0, 140, 400, 440), t, 3); },
        world(t) {
          const k = outBack(seg(t, 0, 200)), up = stand('os2', k, { y: -170, s: 1.7 }), gl = env(t, 400, 430, 620, 900), p = t < 900 ? { ...up } : lerpPose(up, lie('os2'), inC(seg(t, 900, 1010))), [x, y, s] = mid3(up);
          if (t < 1010) { if (gl > 0) for (const [c, o] of [[CY, -1], [RED, 1]]) add(() => poly(outline({ ...p, x: p.x + o * 16 * gl * rnd(t / 40 | 0, o + 2) }), rgba(c, .5 * gl))); card(img(ID.hole), { ...p, x: p.x + (rnd(t / 40 | 0) - .5) * 16 * gl }, { glow: 1 - seg(t, 400, 480), color: K.spell.a, tint: `rgba(16, 20, 30, ${.72 * seg(t, 420, 760)})`, white: .9 * env(t, 410, 425, 430, 520) }); } else wreck('shatter', img(ID.hole), lie('os2'), t - 1010, -1, K.red); lights(t - 1240, at('os2'), at('og'), K.grave);
          if (gl > 0) for (let i = 0; i < 7; i++) { const yy = y - 90 * s + rnd(t / 40 | 0, i) * 180 * s; g.fillStyle = rgba(i % 2 ? CY : RED, .4 * gl); g.fillRect(x - 70 * s, yy, 140 * s, 2 + rnd(t / 40 | 0, i, 1) * 6); }
          const a = 1 - seg(t, 880, 960); if (t > 420 && a > 0) for (const [d, o] of [[420, 1], [500, -1]]) { const e = outC(seg(t, d, d + 90)), A = [x - 62 * o * s, y - 84 * s], B = [x + 62 * o * s, y + 84 * s], E = [lerp(A[0], B[0], e), lerp(A[1], B[1], e)]; if (e > 0) { line([A, E], `rgba(20, 0, 6, ${a})`, 17); line([A, E], rgba(RED, a), 10); line([A, E], rgba('#ffffff', a * .8), 3); } } tag('NEGATED', x, y + 4, K.red, env(t, 580, 660, 860, 940), 19);
        } }) },
    target: { group: 'Activations', name: 'Targeting', today: 'Nothing marks the target once it’s chosen.', v: { reticle: 'Reticle' }, cards: [ID.mst],
      note: 'A line runs from the card to its target and a reticle closes on it. It can stay there until the effect resolves, so you know what you’d be responding to.',
      make: () => ({ board: { ...BOARD, ys2: ID.mst }, end: 1500, hit: 560, own: ['ys2'], sounds: [[0, 'activate.wav', .7], [300, 'cyber_whoosh.mp3', .6], [540, 'target.wav']], dim: t => .3 * env(t, 0, 160, 1200, 1480),
        world(t) {
          card(img(ID.mst), lie('ys2', 0, { z: 24 * env(t, 0, 160, 1200, 1450) }), { glow: env(t, 0, 160, 1200, 1450), color: K.spell.a }); const o = at('os3'), a = env(t, 300, 420, 1250, 1480), e = inOut(seg(t, 220, 520)), pt = k => P(lerp(0, o.x, k), lerp(190, o.y, k), 12 + Math.sin(k * Math.PI) * 110);
          add(() => { const n = 26; for (let i = 0; i < n * e; i++) { const k = i / n, [x, y] = pt(k), q = ((k * 4 - t / 380) % 1 + 1) % 1; dot(x, y, 9 + 6 * (1 - q), i % 2 ? RED : '#ffd0d8', env(t, 220, 300, 1250, 1480) * (.35 + .65 * (1 - q))); } }); if (a <= 0) return;
          const r = 46 + 90 * (1 - outC(seg(t, 380, 580))) + 2.5 * Math.sin(t / 90), turn = (1 - outC(seg(t, 380, 640))) * 2.2 + t / 2600; add(() => { for (let i = 0; i < 4; i++) { const q0 = turn + i * Math.PI / 2, arc = Array.from({ length: 9 }, (_, j) => P(o.x + Math.cos(q0 + j * .13) * r, o.y + Math.sin(q0 + j * .13) * r, 6)); line(arc, rgba(RED, a * .4), 9); line(arc, rgba('#ff8fa0', a), 3); const m = q0 + .52; poly([P(o.x + Math.cos(m) * (r - 8), o.y + Math.sin(m) * (r - 8), 6), P(o.x + Math.cos(m + .12) * (r + 9), o.y + Math.sin(m + .12) * (r + 9), 6), P(o.x + Math.cos(m - .12) * (r + 9), o.y + Math.sin(m - .12) * (r + 9), 6)], rgba(RED, a)); } ring(o.x, o.y, 6, r * .5, RED, 1.2, a * .8); dot(...P(o.x, o.y, 8).slice(0, 2), 70 * env(t, 560, 590, 600, 820), RED, .9); }); frame(lie('os3', 0, { z: 2 }), K.red, a * .8, 1.05);
        } }) },
    equip: { group: 'Activations', name: 'Equip', today: 'The equip mark flies to the monster (0.5 s).', v: { cord: 'Cord' }, cards: [ID.axe, ID.dm],
      note: 'The Equip Spell sends its power along a cord that wraps the monster, the ATK counts up, and a thin cord stays to show what’s equipped to what.',
      make: () => ({ board: { ...BOARD, ys3: ID.axe }, own: ['ym1', 'ys3'], end: 1500, hit: 520, shake: [[520, 4]], sounds: [[0, 'activate.wav', .7], [420, 'equip.wav']],
        world(t) {
          const a = at('ys3'), b = at('ym1'), e = inOut(seg(t, 160, 520)), pt = k => P(lerp(a.x, b.x, k), lerp(a.y, b.y, k), 14 + Math.sin(k * Math.PI) * 60), pts = Array.from({ length: 25 }, (_, i) => pt(i / 24 * e)), on = env(t, 160, 220, 1400, 1401) || (t > 220 ? 1 : 0), calm = 1 - .6 * seg(t, 800, 1200);
          card(img(ID.axe), lie('ys3', 0, { z: 20 * env(t, 0, 140, 600, 800) }), { glow: env(t, 0, 140, 600, 900), color: K.spell.a }); card(img(ID.dm), lie('ym1', 0, { z: 34 * env(t, 460, 600, 800, 1000) }), { glow: env(t, 480, 560, 900, 1300), color: K.spell.a, white: .7 * env(t, 510, 540, 550, 760) });
          add(() => { if (on) { line(pts, rgba(K.spell.a, .35 * calm), 9 * calm); line(pts, rgba(K.spell.b, .9 * calm), 2.2); } const h = pts[pts.length - 1]; if (t > 160 && t < 540) dot(h[0], h[1], 34, K.spell.b, 1); for (let i = 0; i < 2; i++) { const w = env(t, 500, 620, 950, 1250), q0 = t / 170 + i * Math.PI; if (w > 0) line(Array.from({ length: 14 }, (_, j) => P(b.x + Math.cos(q0 + j * .16) * 58, b.y + Math.sin(q0 + j * .16) * 72, 20 + j * 4)), rgba(K.spell.b, w * .9), 3.5); } }); const up = outC(seg(t, 620, 1000)); plate('ym1', ID.dm, 1, 2500 + 1000 * up, 2100, up > 0 ? K.life.a : undefined); const [x, y] = P(b.x, b.y - 70, 40); tag('+1000 ATK', x, y - 24 * outC(seg(t, 600, 1100)), K.spell, env(t, 600, 700, 1150, 1380));
        } }) },
    field: { group: 'Activations', name: 'Field Spell', today: boom + ' The playmat then changes.', v: { wave: 'Wave' }, c: { umi: 'Umi', yami: 'Yami' }, cards: [ID.umi, ID.yami],
      note: 'It spreads out from the Field Zone and the new field is behind its edge: water with a foam line for Umi, crawling darkness for Yami. In the game the edge would wipe between the two playmats.',
      make: (_, v) => { const el = v === 'umi' ? EL.water : EL.dark, id = v === 'umi' ? ID.umi : ID.yami, o = at('yf'), R = t => 860 * inOut(seg(t, 260, 1250)); return { board: { ...BOARD, yf: id }, own: ['yf'], show: id, end: 1900, hit: 260, shake: [[300, 5]], sounds: [[0, 'activate.wav'], [240, v === 'umi' ? 'pack_swell.wav' : 'pack_arcane.wav']],
        under(t) {
          const r = R(t); if (r <= 0) return; const wob = i => (v === 'umi' ? 10 * Math.sin(i * .9 + t / 90) : 34 * rnd(7, i % 48) + 8 * Math.sin(i * 2 + t / 120)); const rim = Array.from({ length: 49 }, (_, i) => { const q = i / 24 * Math.PI, rr = r + (i === 48 ? wob(0) : wob(i)); return P(clamp(o.x + Math.cos(q) * rr, -420, 420), clamp(o.y + Math.sin(q) * rr, -300, 300), 0); }); const on = env(t, 260, 400, 5e3, 6e3);
          poly(rim, v === 'umi' ? `rgba(6, 60, 130, ${.55 * on})` : `rgba(18, 0, 34, ${.78 * on})`); add(() => { const inside = p => Math.hypot(p[0] - o.x, p[1] - o.y) < r; for (let i = 0; i < 26; i++) { const p = [(rnd(33, i) - .5) * 780, (rnd(33, i, 1) - .5) * 560], k = (t / 1300 + rnd(33, i, 2)) % 1; if (!inside(p)) continue; if (v === 'umi') ring(p[0], p[1], 1, 8 + 44 * k, el.b, 1.3, .5 * (1 - k)); else { const [x, y, s] = P(p[0], p[1], k * 90); dot(x, y, 20 * s, i % 2 ? el.a : el.b, .4 * Math.sin(k * Math.PI)); } } if (seg(t, 260, 1250) < 1) { line(rim, rgba(el.a, .5), 12); line(rim, rgba(el.c, .9), 3); } });
        }, world(t) { activation(t, 'yf', id, el, { hold: 420, down: 700, to: { x: -170 } }); } }; } },
    stats: { group: 'Activations', name: 'ATK / DEF change', today: 'The numbers on the plate change at once.', v: { chevrons: 'Chevrons' }, c: { up: 'Raised', down: 'Lowered' }, cards: [ID.dm],
      note: 'Raised: chevrons climb through the card and the number counts up in green. Lowered: they fall, the card sags and dims, and the number counts down in red.',
      make: (_, v) => { const up = v === 'up', el = up ? K.life : K.red, s = 'ym1', q = at('ym1'); return { own: ['ym1'], end: 1200, hit: 300, sounds: [[60, up ? 'pack_rise.wav' : 'pack_sp.wav', .7, up ? 1.6 : .8]],
        under: t => zoneGlow(s, el, env(t, 0, 160, 800, 1100)),
        world(t) {
          const k = env(t, 0, 200, 750, 1050); card(img(ID.dm), lie(s, 0, { z: up ? 26 * k : 0, s: up ? 1 + .05 * k : 1 - .06 * k }), { glow: up ? k : 0, color: el.a, tint: up ? undefined : `rgba(60, 0, 14, ${.5 * k})` });
          add(() => { for (let i = 0; i < 4; i++) { const c = (t / 520 + i / 4) % 1, z = up ? c * 130 : 120 - c * 120, a = k * Math.sin(c * Math.PI), d = up ? 13 : -13, pts = [P(q.x - 34, q.y, z), P(q.x, q.y, z + d), P(q.x + 34, q.y, z)]; line(pts, rgba(el.a, a * .4), 13); line(pts, rgba(el.b, a), 5); } }); if (up) motes(t, q.x, q.y, el, k);
          const e = outC(seg(t, 260, 760)); plate(s, ID.dm, 1, 2500 + (up ? 700 : -700) * e, 2100, e > 0 ? el.a : undefined); const [x, y] = P(q.x, q.y - 66, 40); tag(up ? '+700' : '-700', x, y + (up ? -26 : 18) * outC(seg(t, 200, 800)), el, env(t, 200, 300, 820, 1040), 19);
        } }; } },
    position: { group: 'Activations', name: 'Change position', today: 'The card turns in 0.35 s.', v: { shield: 'Shield and swing' }, c: { def: 'To Defense', atk: 'To Attack' }, cards: [ID.dm],
      note: 'To Defense: it turns and a shield closes over it. To Attack: it turns with a swing and an edge of light runs along it.',
      make: (_, v) => { const def = v === 'def', q = at('ym1'); return { board: { ...BOARD, ym1: ID.dm }, own: ['ym1'], end: 900, hit: 260, sounds: [[0, 'cyber_whoosh.mp3', .7], [240, def ? 'pack_clank.wav' : 'cyber_select.mp3', .6]],
        world(t) { const e = outBack(seg(t, 0, 280)); card(img(ID.dm), { ...lie('ym1'), rz: Math.PI / 2 * (def ? e : 1 - e), z: 40 * Math.sin(seg(t, 0, 280) * Math.PI) }, { glow: env(t, 60, 220, 300, 700), color: def ? CY : K.mon.a }); plate('ym1', ID.dm); const [x, y] = P(q.x, q.y, 16); add(() => { if (def) hexShield(x, y, t - 240, CY); else { const a = env(t, 180, 260, 320, 560), k = seg(t, 180, 420); line(Array.from({ length: 16 }, (_, i) => P(q.x + Math.cos(-2.4 + k * 1.2 + i * .13) * 74, q.y + Math.sin(-2.4 + k * 1.2 + i * .13) * 74, 20)), rgba(K.mon.b, a), 5); star(x, y - 48, 70 * k, K.mon.a, a, 3); } }); } }; } },
    control: { group: 'Activations', name: 'Take control', today: 'The monster flies across the field to its new zone.', v: { heart: 'Heart' }, cards: [ID.heart, ID.elf],
      note: 'A pink light beats over the monster, its frame goes from their colour to yours, and it crosses over.',
      make: () => ({ board: { ...BOARD, ys2: ID.heart }, own: ['om3'], end: 1700, hit: 1200, shake: [[1200, 4]], sounds: [[0, 'activate.wav', .7], [260, 'pack_arcane.wav', .8], [760, 'cyber_whoosh.mp3'], [1180, 'summon.wav', .7]], dim: t => .3 * env(t, 0, 200, 1100, 1500),
        under: t => zoneGlow('ys2', K.trap, env(t, 0, 100, 700, 1100)),
        world(t) {
          const a = at('om3'), lift = 60 * outC(seg(t, 200, 520)), from = lie('om3', 0, { z: lift }), e = inOut(seg(t, 760, 1200)), p = { ...lerpPose(from, { ...lie('ym3'), rz: 0 }, e, 90) }, turn = seg(t, 420, 900), el = turn < .5 ? { a: MG, b: '#ffb0f0' } : K.you; plate('om3', ID.elf, 1 - seg(t, 100, 200)); lights(t - 60, at('ys2'), { ...a, z: 30 }, K.trap, { dur: 300 });
          card(img(ID.elf), p, { glow: env(t, 200, 400, 1200, 1500), color: el.a, white: .5 * env(t, 640, 680, 690, 800) }); frame(p, el, env(t, 240, 380, 1180, 1400));
          const h = (cx, cy, r, al) => { const pts = Array.from({ length: 41 }, (_, i) => { const q = i / 20 * Math.PI; return [cx + r * 16 * Math.sin(q) ** 3 / 16, cy - r * (13 * Math.cos(q) - 5 * Math.cos(2 * q) - 2 * Math.cos(3 * q) - Math.cos(4 * q)) / 16]; }); line(pts, rgba(K.trap.a, al * .4), 8); line(pts, rgba(K.trap.b, al), 2.4); }; const [x, y] = mid3(p); add(() => { for (const d of [280, 460, 640]) { const k = seg(t, d, d + 340); if (k > 0 && k < 1) h(x, y, 30 + 60 * outC(k), 1 - k); } }); land(t - 1200, 'ym3', K.you); plate('ym3', ID.elf, seg(t, 1330, 1460));
        } }) },
    // ---- breakages
    destroy: { group: 'Breakages', name: 'Destroyed by an effect', today: slide, v: { shatter: 'Shatter', burn: 'Burn', slice: 'Slice', implode: 'Implode', rise: 'Derezz' }, cards: [ID.jinn, ID.fissure],
      note: { shatter: 'It cracks and breaks like glass. The best single choice if every card is to break the same way.',  burn: 'It burns away from the bottom edge. Suits FIRE cards.',  slice: 'It’s cut into strips that slide apart. Suits blades and wind.',  implode: 'It’s crushed into a point. Suits holes and gravity.',  rise: 'It breaks into squares of light that float up. The gentlest.' },
      make: v => { const el = { shatter: K.red, burn: EL.fire, slice: EL.wind, implode: EL.dark, rise: K.you }[v]; return { own: ['om1'], end: 1350, hit: 300, shake: [[300, 6]], sounds: [[240, { burn: 'pack_fire.wav', implode: 'pack_arcane.wav' }[v] || 'pack_boom.wav', .6, 1.2], [300, 'destroyed.wav']],
        world(t) {
          const p = lie('om1', 0, { x: at('om1').x + Math.sin(t / 8) * 4 * env(t, 0, 200, 280, 300), z: 18 * outC(seg(t, 0, 260)) }), [x, y] = mid3(p); if (t < 300) { plate('om1', ID.jinn, 1 - seg(t, 0, 80)); card(img(ID.jinn), p, { white: .9 * inC(seg(t, 60, 300)), glow: seg(t, 0, 280), color: el.a }); if (v === 'shatter') for (let i = 0; i < 7; i++) { const q = i * .95 + rnd(6, i), l = 46 * outC(seg(t, 60 + i * 12, 280)); line([[x, y], [x + Math.cos(q) * l * .5 + 4, y + Math.sin(q) * l * .5], [x + Math.cos(q + .2) * l, y + Math.sin(q + .2) * l]], 'rgba(255, 255, 255, .95)', 1.6); } } else wreck(v, img(ID.jinn), p, t - 300, -1, el);
          add(() => { if (t > 290) { star(x, y, 120 * outC(seg(t, 290, 370)), el.a, 1 - seg(t, 310, 500), 9); } if (v === 'slice') { const a = env(t, 220, 270, 310, 460); line([[x - 90, y + 60], [x + 90, y - 60]], rgba('#ffffff', a), 4 * a); } }); lights(t - 620, at('om1'), at('og'), K.grave);
        } }; } },
    hole: { group: 'Breakages', name: 'Dark Hole', today: slide + ' They go one after another.', cards: [ID.hole], v: { swallow: 'Swallow' }, note: 'It opens in the middle of the field, drags every monster in, and collapses.', make: () => wipe('hole') },
    raigeki: { group: 'Breakages', name: 'Raigeki', today: slide + ' They go one after another.', cards: [ID.raigeki], v: { strikes: 'Strikes' }, note: 'A bolt for each monster, one after another. More monsters make a longer drum roll.', make: () => wipe('raigeki') },
    mirror: { group: 'Breakages', name: 'Mirror Force', today: slide + ' They go one after another.', cards: [ID.mirror], v: { wall: 'Wall' }, note: 'A wall of glass stops the attack and throws it back at every attacking monster.', make: () => wipe('mirror') },
    st: { group: 'Breakages', name: 'Spell / Trap destroyed', today: slide, v: { twister: 'Twister' }, cards: [ID.mst],
      note: 'Mystical Space Typhoon: a whirlwind comes down on the card, spins it up off the field and tears it apart. A Set card turns over on the way, so you see what you hit.',
      make: () => ({ board: { ...BOARD, ys2: ID.mst }, own: ['os3'], end: 1750, hit: 820, shake: [[820, 7]], sounds: [[0, 'activate.wav', .7], [220, 'cyber_whoosh.mp3', 1, .6], [820, 'destroyed.wav']], dim: t => .35 * env(t, 0, 200, 1000, 1400),
        under: t => zoneGlow('ys2', K.spell, env(t, 0, 100, 600, 1000)),
        world(t) {
          const o = at('os3'), a = env(t, 180, 380, 900, 1200), e = inC(seg(t, 360, 820)), sp = { ...lie('os3'), z: 130 * e, rz: Math.PI + e * 9, rx: FACE * e }, [im, p] = turned(ID.jammer, sp, inOut(seg(t, 560, 760)));
          const winds = far => add(() => { for (let i = 0; i < 9; i++) { const z = i * 24, r = 20 + i * 8 + 5 * Math.sin(t / 60 + i), q0 = t / 90 + i * .8; if ((i % 2 === 0) === far) line(Array.from({ length: 22 }, (_, j) => P(o.x + Math.cos(q0 + j * .2) * r + Math.sin(t / 130 + i * .5) * 7, o.y + Math.sin(q0 + j * .2) * r, z)), rgba(i % 3 ? EL.wind.a : EL.wind.b, a * .75), 4.5 - i * .25); } }); winds(true);
          if (t < 820) card(im, p, { glow: .6 * a, color: EL.wind.a }); else wreck('slice', img(ID.jammer), { ...sp, rx: 0 }, t - 820, -1, EL.wind); winds(false); const [x, y] = P(o.x, o.y, 100); add(() => burst((t - 820) / 1000, { x, y, n: 34, speed: 420, life: .6, size: 2.6, shape: 'streak', colors: [EL.wind.a, EL.wind.c], seed: 15 })); lights(t - 1080, { ...o, z: 60 }, at('og'), K.grave);
        } }), extra: [ID.jammer] },
    tokenbreak: { group: 'Breakages', name: 'Token leaves', today: 'It breaks up where it stands (0.6 s).', v: { pop: 'Pop' }, cards: [ID.sheep],
      note: 'It swells and pops into light bits. Nothing goes to the Graveyard, because Tokens don’t.',
      make: () => ({ board: { ...BOARD, ym2: ID.sheep }, own: ['ym2'], end: 850, hit: 200, sounds: [[180, 'token.wav', 1, 1.3], [200, 'destroyed.wav', .4, 1.6]],
        world(t) { const p = lie('ym2', 1, { s: 1 + .22 * outC(seg(t, 0, 180)), z: 10 }), [x, y] = mid3(p); if (t < 200) { card(img(ID.sheep), p, { white: seg(t, 40, 200) }); plate('ym2', ID.sheep, 1 - seg(t, 0, 60)); } else add(() => { burst((t - 200) / 1000, { x, y, n: 46, speed: 330, life: .6, size: 4.5, jx: 70, jy: 40, g: -40, colors: ['#ffffff', '#ffd0ea', K.spell.b], seed: 3 }); ring(0, 80, 6, 95 * outC(seg(t, 200, 500)), '#ffffff', 3, 1 - seg(t, 240, 500)); dot(x, y, 90 * (1 - seg(t, 200, 420)), '#ffffff', 1 - seg(t, 200, 420)); }); } }) },
    // ---- Graveyard and other places
    togy: { group: 'Graveyard, Deck, hand', name: 'Sent to the Graveyard', today: slide, v: { sink: 'Sink', motes: 'Lights' }, cards: [ID.pot],
      note: { sink: 'For a card that’s done, not destroyed. It flies over and is pulled down into the Graveyard.',  motes: 'It comes apart where it is, and the lights go to the Graveyard.' },
      make: v => (v === 'sink' ? { board: { ...BOARD, ys2: ID.pot }, own: ['ys2'], end: 1200, hit: 420, sounds: [[0, 'cyber_whoosh.mp3', .5], [420, 'carddrop.wav']],
        under: t => gate(318, 80, 62 * outC(seg(t, 200, 420)) * (1 - inC(seg(t, 820, 1050))), K.grave, env(t, 200, 320, 900, 1080), t, 9),
        world(t) { const g0 = lie('yg', 0, { z: 46, rz: .5 }), p = t < 420 ? lerpPose(lie('ys2'), g0, inOut(seg(t, 0, 420)), 70) : { ...g0, z: lerp(46, 6, inC(seg(t, 440, 820))), rz: .5 + 2.2 * inC(seg(t, 440, 820)), s: 1 - .9 * inC(seg(t, 440, 820)) }; if (t < 820) card(img(ID.pot), p, { tint: rgba(K.grave.d, .75 * seg(t, 120, 760)) }); else if (t > 960) onPile('yg', ID.pot, .01 + seg(t, 960, 1180)); add(() => { for (let i = 0; i < 20; i++) { const st = 300 + rnd(24, i) * 500, k = seg(t, st, st + 420); if (k > 0 && k < 1) { const [x, y, s] = P(318 + (rnd(24, i, 1) - .5) * 90, 80 + (rnd(24, i, 2) - .5) * 90, k * 100); dot(x + Math.sin(k * 6 + i) * 8, y, 17 * s, K.grave.a, .5 * Math.sin(k * Math.PI)); } } }); } } : { board: { ...BOARD, ys2: ID.pot }, own: ['ys2'], end: 1100, hit: 120, sounds: [[60, 'cyber_popin.mp3', .5, .8], [620, 'carddrop.wav', .7]],
        world(t) { const p = lie('ys2'); if (t < 120) card(img(ID.pot), p, { white: .5 * seg(t, 0, 120) }); else wreck('rise', img(ID.pot), p, t - 120, 1, K.grave); if (t > 640) onPile('yg', ID.pot, .01 + seg(t, 640, 900)); lights(t - 260, at('ys2'), at('yg'), K.grave, { n: 34 }); add(() => ring(318, 80, 10, 20 + 50 * seg(t, 640, 960), K.grave.a, 3, env(t, 560, 680, 700, 960))); } }) },
    discard: { group: 'Graveyard, Deck, hand', name: 'Discard', today: 'It slides from the hand to the Graveyard, 0.25 s apart if there are several.', v: { flick: 'Flick' }, cards: [ID.kuriboh],
      note: 'It’s flicked out of the hand, tumbles, loses its colour on the way and drops on the pile.',
      make: () => ({ hand: 2, handCard: ID.kuriboh, end: 850, hit: 480, sounds: [[0, 'cyber_whoosh.mp3', .6, 1.3], [470, 'carddrop.wav']],
        world(t) { const e = inOut(seg(t, 0, 480)), p = lerpPose(hand(2), lie('yg', 0, { z: 8 }), e, 150); p.rz += (1 - e) * e * 5 - 6.28 * e; p.ry = Math.sin(e * Math.PI) * .9; if (t < 480) card(img(ID.kuriboh), p, { tint: rgba(K.grave.d, .6 * e) }); else onPile('yg', ID.kuriboh, .25 + .75 * seg(t, 480, 800)); if (t > 480) add(() => { ring(318, 80, 9, 80 * outC(seg(t, 480, 760)), K.grave.a, 3, 1 - seg(t, 520, 760)); burst((t - 480) / 1000, { x: P(318, 80)[0], y: P(318, 80)[1], n: 16, speed: 200, life: .45, size: 2.4, colors: [K.grave.a, K.grave.b], seed: 4 }); }); } }) },
    revive: { group: 'Graveyard, Deck, hand', name: 'Revived', today: bigCard + ' Nothing shows it came from the Graveyard.', v: { ankh: 'Ankh' }, cards: [ID.reborn, ID.skull],
      note: 'Monster Reborn: the Graveyard opens, an ankh lights over it, the monster is drawn up out of the dark and flies to its zone.',
      make: () => ({ board: { ...BOARD, ys2: ID.reborn }, own: ['ym2'], end: 2050, hit: 1420, shake: [[1420, 9]], sounds: [[0, 'activate.wav', .7], [220, 'pack_swell.wav', .8], [660, 'pack_rise.wav', .8], [1400, 'specialsummon.wav']], dim: t => .5 * env(t, 80, 400, 1400, 1850),
        under: t => { zoneGlow('ys2', K.spell, env(t, 0, 100, 900, 1300)); gate(318, 80, 72 * outBack(seg(t, 220, 520)) * (1 - inC(seg(t, 1100, 1350))), K.grave, env(t, 220, 360, 1200, 1360), -t, 9); zoneGlow('ym2', K.life, env(t, 900, 1100, 1420, 1500)); },
        world(t) {
          pillar(318, 80, 50, 420, K.grave, .8 * env(t, 380, 640, 1000, 1300)); const k = outC(seg(t, 560, 1000)), up = { x: 318, y: 80, z: 150, rx: FACE, s: 1.4 }, p = t < 1080 ? { ...up, z: lerp(6, 150, k), s: lerp(.3, 1.4, k) } : lerpPose(up, lie('ym2'), inOut(seg(t, 1080, 1420)), 60); if (t > 560) card(img(ID.skull), p, { tint: t < 1000 ? rgba(K.grave.d, .85 * (1 - seg(t, 640, 1000))) : undefined, white: .6 * env(t, 940, 1000, 1010, 1180), glow: 1 - seg(t, 1500, 1900), color: t < 980 ? K.grave.a : K.life.a });
          const x = P(318, 80, 150)[0], y = 190 - 14 * seg(t, 300, 1100), a = env(t, 300, 480, 1000, 1200); if (a > 0) add(() => { const c = K.life; for (const [w, q] of [[11, .3], [3.5, 1]]) { g.beginPath(); g.ellipse(x, y - 28, 13, 19, 0, 0, 7); g.moveTo(x, y - 9); g.lineTo(x, y + 40); g.moveTo(x - 21, y + 4); g.lineTo(x + 21, y + 4); g.strokeStyle = rgba(q < 1 ? c.a : c.c, a * q); g.lineWidth = w; g.stroke(); } dot(x, y, 80, c.a, a * .4); }); land(t - 1420, 'ym2', K.life, 1.4); plate('ym2', ID.skull, seg(t, 1620, 1760));
        } }) },
    tohand: { group: 'Graveyard, Deck, hand', name: 'To the hand', today: 'It flies to the hand like a draw. From the Deck, there’s only the draw sound.', v: { spring: 'Spring' }, c: { bounce: 'From the field', grave: 'From the Graveyard' }, cards: [ID.compulsory, ID.reborn, ID.elf, ID.dm],
      note: 'From the field: a spring under the card throws it back to the hand. From the Graveyard: it lifts out of the dark, turns bright and floats into your hand.',
      make: (_, v) => (v === 'bounce' ? { board: { ...BOARD, ys2: ID.compulsory }, own: ['om3'], end: 1150, hit: 280, shake: [[280, 5]], sounds: [[0, 'activate.wav', .6], [280, 'cyber_whoosh.mp3', 1, 1.2]],
        under: t => { zoneGlow('ys2', K.trap, env(t, 0, 100, 500, 800)); seal(106, -80, 70 * outC(seg(t, 60, 260)), K.trap, env(t, 60, 160, 320, 560), t * 2, 4); },
        world(t) { const e = seg(t, 280, 820), p = t < 280 ? lie('om3', 0, { z: -4 * seg(t, 120, 280) + 4, s: 1 - .06 * seg(t, 120, 280) }) : lerpPose(lie('om3'), { x: 20, y: -350, z: 60, rx: FACE, rz: Math.PI * 5, s: .9 }, outC(e), 150); plate('om3', ID.elf, 1 - seg(t, 0, 120)); const [im, q] = turned(ID.elf, p, 1 - inOut(seg(t, 520, 760))); if (t < 830) card(im, q, { glow: env(t, 200, 300, 600, 820), color: K.trap.a }); add(() => { for (let i = 0; i < 4; i++) ring(106, -80, 14 + i * 26 * outC(seg(t, 280, 460)), 46 - i * 5, K.trap.a, 3, env(t, 270, 300, 360, 620)); }); } } : { hand: 2, handCard: ID.reborn, handLate: 980, show: ID.reborn, end: 1250, hit: 980, sounds: [[0, 'cyber_popin.mp3', .7], [900, 'draw.wav']],
        under: t => gate(318, 80, 58 * outC(seg(t, 0, 220)) * (1 - inC(seg(t, 560, 760))), K.grave, env(t, 0, 120, 600, 760), -t, 9),
        world(t) { const k = outC(seg(t, 140, 460)), up = { x: 318, y: 80, z: 110, rx: FACE, s: 1.2 }, p = t < 520 ? { ...up, z: lerp(6, 110, k), s: lerp(.3, 1.2, k) } : lerpPose(up, hand(2), inOut(seg(t, 520, 980)), 60); if (t > 140 && t < 990) { card(img(ID.reborn), p, { tint: rgba(K.grave.d, .8 * (1 - seg(t, 260, 560))), glow: 1, color: t < 460 ? K.grave.a : CY, white: .5 * env(t, 440, 500, 510, 660) }); const [x, y] = mid3(p); add(() => stream((t - 520) / 1000, 0, .45, .5, i => ({ n: 1, x, y, speed: 60, life: .5, size: 2, colors: [CY, '#fff'], seed: i }))); } } }) },
    banish: { group: 'Graveyard, Deck, hand', name: 'Banished', today: 'It flies to the banished pile, just as cards fly to the Graveyard.', v: { rift: 'Rift' }, cards: [ID.lady, ID.jinn],
      note: 'White and black, nothing like the Graveyard’s violet: a rift tears open over the field, the card is drawn in edge first, and the rift snaps shut. D.D. Warrior Lady takes the monster she fought with her.',
      make: () => ({ board: { ...BOARD, ym3: ID.lady }, own: ['ym3', 'om1'], end: 1550, hit: 960, shake: [[960, 6]], flash: [[960, .25]], sounds: [[0, 'pack_secret.wav', .6], [500, 'banished.wav'], [960, 'pack_clank.wav', .7, .8]], dim: t => .6 * env(t, 0, 260, 950, 1350),
        world(t) {
          for (const [s, id, d] of [['om1', ID.jinn, 0], ['ym3', ID.lady, 90]]) {
            const q = at(s), [x, y, sc] = P(q.x + 44, q.y - 10, 96), o = outBack(seg(t, d + 40, d + 300)) * (1 - inC(seg(t, 860, 960))), h = 118 * sc * Math.max(0, o), w = 24 * sc * Math.max(0, o), lens = (m, n = 20) => [...Array.from({ length: n + 1 }, (_, i) => { const k = i / n * 2 - 1; return [x + (w * (1 - k * k) + (rnd(8, i) - .5) * 7) * m + k * 16, y + k * h]; }), ...Array.from({ length: n + 1 }, (_, i) => { const k = 1 - i / n * 2; return [x - (w * (1 - k * k) + (rnd(9, i) - .5) * 7) * m + k * 16, y + k * h]; })];
            if (o > 0) { add(() => { dot(x, y, 130 * o, K.banish.a, .5); }); poly(lens(1.35), rgba('#cfeeff', .9)); poly(lens(1), '#010208'); for (let i = 0; i < 12; i++) { const k = rnd(12, i) * 1.4 - .7; g.fillStyle = `rgba(255, 255, 255, ${.4 + .6 * rnd(t / 90 | 0, i)})`; g.fillRect(x + (rnd(12, i, 1) - .5) * w * 1.2 * (1 - k * k) + k * 16, y + k * h, 1.8, 1.8); } }
            const e = inC(seg(t, 360 + d, 840 + d * .4)), lift = outC(seg(t, 160 + d, 420 + d)), p = lerpPose(lie(s, 0, { z: 50 * lift, rx: FACE * lift, rz: lie(s).rz * (1 - lift) }), { x: q.x + 44, y: q.y - 10, z: 96, rx: FACE, ry: 1.45, rz: .25, s: .12 }, e); plate(s, id, 1 - seg(t, 0, 120)); if (e < 1) card(img(id), p, { glow: lift, color: K.banish.a, tint: rgba('#dff4ff', .7 * e) });
            add(() => { for (let i = 0; i < 16; i++) { const k = (t / 420 + rnd(13, i)) % 1, an = rnd(13, i, 1) * 7, r = 110 * (1 - k); line([[x + Math.cos(an) * r, y + Math.sin(an) * r], [x + Math.cos(an) * (r + 16), y + Math.sin(an) * (r + 16)]], rgba('#dff4ff', .7 * k * env(t, 260, 420, 820, 940)), 1.4); } const a = env(t, 930, 960, 980, 1240); line([[x - 16, y - 150 * sc], [x + 16, y + 150 * sc]], rgba('#ffffff', a), 5 * a); dot(x, y, 100 * a, '#cfeeff', a); });
          }
        } }) },
    todeck: { group: 'Graveyard, Deck, hand', name: 'Back to the Deck', today: 'Only the Set sound; a shuffle shows nothing.', v: { shuffle: 'Shuffle' }, cards: [ID.reborn],
      note: 'It turns face down on its way to the Deck, slides in, and the Deck shuffles where it lies.',
      make: () => ({ hand: 2, handCard: ID.reborn, end: 1500, hit: 460, sounds: [[0, 'cyber_whoosh.mp3', .5], [440, 'set.wav'], [600, 'shuffle.wav']],
        world(t) { const e = inOut(seg(t, 0, 460)), p = lerpPose(hand(2), lie('yd', 0, { z: 16 }), e, 90), [im, q] = turned(ID.reborn, p, 1 - inOut(seg(t, 120, 380))); if (t < 600) card(im, q); if (t >= 600 && t < 1350) for (let i = 0; i < 6; i++) { const u = seg(t, 600 + i * 45, 900 + i * 45), v2 = seg(t, 900 + i * 40, 1160 + i * 40), k = Math.sin(u * Math.PI / 2) * (1 - inOut(v2)), o = i % 2 ? 1 : -1; card(img('back'), lie('yd', 0, { x: 318 + o * 54 * k, z: 12 + i * 5 + 30 * k, ry: -o * .5 * k, rz: o * .12 * k })); } add(() => ring(318, 214, 8, 70 * outC(seg(t, 1240, 1450)), CY, 3, t > 1240 ? 1 - seg(t, 1260, 1450) : 0)); } }) },
    draw: { group: 'Graveyard, Deck, hand', name: 'Draw', today: 'Cards fly from the Deck to the hand, 0.12 s apart.', v: { arc: 'Arc' }, cards: [ID.dm, ID.bewd],
      note: 'The top card lights up, leaves a trail as it’s drawn, and turns to face you at the top of its arc. The gap between cards can stay as it is now.',
      make: () => ({ show: ID.bewd, hand: [1, 3], handLate: [560, 760], handSet: { 1: ID.kuriboh, 3: ID.bewd }, end: 1050, hit: 560, sounds: [[60, 'draw.wav'], [260, 'draw.wav', 1, 1.06]],
        world(t) { add(() => dot(...P(318, 214, 12).slice(0, 2), 100 * env(t, 0, 80, 200, 420), CY, .7)); [[1, ID.kuriboh, 0], [3, ID.bewd, 200]].forEach(([k, id, d]) => { const u = t - 60 - d; if (u < 0 || u > 500) return; const pose = w => { const p = lerpPose(lie('yd', 0, { z: 12 }), hand(k), inOut(seg(w, 0, 500)), 170); return p; }; add(() => { for (let i = 1; i < 9; i++) { const [x, y, s] = mid3(pose(Math.max(0, u - i * 16))); dot(x, y, 40 * s * (1 - i / 10), i % 2 ? CY : '#ffffff', .4 * (1 - i / 9)); } }); const [im, p] = turned(id, pose(u), inOut(seg(u, 160, 380))); card(im, p, { glow: 1 - seg(u, 300, 500), color: CY, white: .6 * env(u, 240, 290, 300, 440) }); }); } }) },
    // ---- LP
    burn: { group: 'LP', name: 'Effect damage', today: 'The LP count down with the damage sound (0.8 s). The screen shakes only for direct attacks.', v: { fireballs: 'Fireballs' }, cards: [ID.hinotama],
      note: 'Hinotama: fireballs come down on the LP box, which catches light as it counts. It’s clear the damage came from a card and not a battle.',
      make: () => ({ board: { ...BOARD, ys2: ID.hinotama }, end: 1750, hit: 620, lp: ['opp', -500, 620], shake: [[620, 5], [740, 5], [860, 7]], sounds: [[0, 'activate.wav', .7], [260, 'pack_fire.wav'], [620, 'damage.wav']],
        under: t => zoneGlow('ys2', K.spell, env(t, 0, 100, 600, 1000)),
        top(t) { const X = 1040, Y = 78; add(() => { for (let i = 0; i < 3; i++) { const h = 620 + i * 120, k = seg(t, h - 330, h), sx = 640 + i * 90, ex = X - 60 + i * 55; if (k > 0 && k < 1) for (let j = 0; j < 12; j++) { const q = clamp(inC(k) - j * .025), x = lerp(sx, ex, q), y = lerp(440, Y, q) - Math.sin(q * Math.PI) * 190; dot(x + (rnd(t / 30 | 0, j) - .5) * 10, y, 34 * (1 - j / 13), j < 2 ? '#fff2c4' : j % 2 ? EL.fire.a : '#ff3b14', 1 - j / 13); } burst((t - h) / 1000, { x: ex, y: Y, n: 34, speed: 360, life: .6, size: 4.5, g: -200, colors: [EL.fire.a, EL.fire.b, '#ff3b14'], seed: 30 + i }); if (t > h) star(ex, Y, 100 * outC(seg(t, h, h + 80)), EL.fire.b, 1 - seg(t, h + 20, h + 200), i); } stream((t - 620) / 1000, 0, .7, .6, k => ({ n: 3, x: X, y: Y + 30, jx: 250, jy: 20, speed: 60, dir: -Math.PI / 2, spread: .8, g: -190, size: 4, colors: [EL.fire.a, EL.fire.b, '#ff3b14'], a: .7, seed: 200 + k })); }); num('-500', 1040, 164, RED, env(t, 640, 720, 1300, 1560), t - 640); } }) },
    heal: { group: 'LP', name: 'Gain LP', today: 'The LP count up with their own sound (0.8 s).', v: { stream: 'Stream' }, cards: [ID.keto],
      note: 'Light rises from the card and pours into your LP box. The bar fills in green, then goes back to its own colour.',
      make: () => ({ board: { ...BOARD, ys2: ID.keto }, end: 1650, hit: 560, lp: ['you', 1000, 560], sounds: [[0, 'activate.wav', .7], [520, 'gainlp.wav']],
        under: t => { zoneGlow('ys2', K.life, env(t, 0, 100, 700, 1100)); seal(0, 214, 80 * outC(seg(t, 0, 240)), K.life, env(t, 0, 140, 500, 800), t, 4); }, world: t => motes(t, 0, 214, K.life, env(t, 0, 160, 600, 900)),
        top(t) { const [sx, sy] = P(0, 200, 40); add(() => { for (let i = 0; i < 46; i++) { const st = 120 + rnd(26, i) * 420, k = seg(t, st, st + 460); if (k <= 0 || k >= 1) continue; const e = inOut(k), x = lerp(sx + (rnd(26, i, 1) - .5) * 80, 120 + rnd(26, i, 2) * 220, e), y = lerp(sy, 690, e) - Math.sin(e * Math.PI) * (90 + rnd(26, i, 3) * 110); dot(x, y, 12, i % 3 ? K.life.a : '#ffffff', .9); } stream((t - 560) / 1000, 0, .7, .7, k => ({ n: 2, x: 230, y: 740, jx: 300, speed: 70, dir: -Math.PI / 2, spread: .4, g: -110, size: 2.6, colors: [K.life.a, K.life.c], seed: 240 + k })); dot(230, 700, 230, K.life.a, .4 * env(t, 540, 700, 1000, 1350)); }); num('+1000', 250, 620, K.life.a, env(t, 580, 680, 1250, 1500), t - 580); } }) },
  };
  for (const k of Object.keys(FX)) { const f = FX[k], ideas = { ...PICKED[k], ...NEW[k] }; f.ideas = ideas; f.v = { ...f.v, ...Object.fromEntries(Object.entries(ideas).map(([i, d]) => [i, d[0]])) }; }
  if (LAB2) { for (const k of Object.keys(FX)) delete FX[k]; for (const [k, f] of Object.entries(LAB2.make({ ...KIT, flat, FUSE: SH.FUSE, cracks: SH.cracks }))) FX[k] = { ...f, cards: f.cards || [], v: Object.fromEntries(Object.entries(f.ideas).map(([i, d]) => [i, d[0]])) }; }
  // An idea's cases, and the ideas on show: the chosen first, or only those.
  const casesOf = (k, v) => FX[k].ideas?.[v]?.[3] || FX[k].c || null;
  const shown = k => [...CHOSEN[k], ...(opt.show === 'all' ? Object.keys(FX[k].v).filter(v => !CHOSEN[k].includes(v)) : [])];
  // A change to someone's LP, by their box.
  function num(s, x, y, color, a, t) { if (a <= 0) return; const z = 42 * outBack(seg(t, 0, 160)); g.save(); g.globalAlpha = a; g.translate(x, y - 14 * outC(seg(t, 0, 700))); g.transform(1, 0, -.12, 1, 0, 0); g.font = `900 ${z}px Orbitron`; g.textAlign = 'center'; g.textBaseline = 'middle'; g.lineJoin = 'round'; g.lineWidth = 9; g.strokeStyle = 'rgba(2, 8, 12, .92)'; g.strokeText(s, 0, 0); g.fillStyle = color; g.fillText(s, 0, 0); g.restore(); }

  // ---------------------------------------------------------------- options
  const opt = { fx: FX[Q.get('fx')] ? Q.get('fx') : Object.keys(FX)[0], v: Q.get('v') || '', c: Q.get('c') || '', a: Q.get('a') || '', show: Q.has('v') || LAB2 ? 'all' : 'chosen', bg: Q.get('bg') || 'dark', reduced: Q.get('reduced') || 'off', sound: Q.get('sound') || 'on', speed: '1', mode: 'once', vol: .6 };
  const freezeAt = Q.has('freeze') ? +Q.get('freeze') : null;
  const pick = (box, key, then) => { const pills = [...box.querySelectorAll('.pill')], show = () => pills.forEach(b => b.classList.toggle('on', b.dataset.v === opt[key])); pills.forEach(b => { b.onclick = () => { opt[key] = b.dataset.v; show(); then?.(); }; }); show(); };
  const again = () => build().then(play);
  for (const key of ['bg', 'reduced', 'show']) pick($(`opt-${key}`), key, again);
  for (const key of ['sound', 'speed', 'mode']) pick($(`opt-${key}`), key);
  $('vol').oninput = e => { opt.vol = e.target.value / 100; };
  const groups = [...new Set(Object.values(FX).map(f => f.group))];
  $('groups').innerHTML = groups.map(n => `<div class="bar"><span class="lab-l">${n}</span><span class="fxs">${Object.entries(FX).filter(([, f]) => f.group === n).map(([k, f]) => `<button class="pill" data-v="${k}">${f.name}</button>`).join('')}</span></div>`).join('');
  $('groups').onclick = e => { const b = e.target.closest('.pill'); if (b) { opt.fx = b.dataset.v; opt.v = opt.c = opt.a = ''; again(); } };
  $('opt-a').innerHTML = window.CARD_FX_ACES.map(([who, l]) => `<optgroup label="${who}">${l.map(m => `<option value="${m[0]}">${m[1]}</option>`).join('')}</optgroup>`).join('');
  $('opt-a').onchange = e => { opt.a = e.target.value; opt.c = FX[opt.fx].ideas[opt.v][4][opt.a].from; again(); };
  function showPick() {
    const f = FX[opt.fx]; document.querySelectorAll('#groups .pill').forEach(b => b.classList.toggle('on', b.dataset.v === opt.fx));
    const pills = o => o.map(([k, n]) => `<button class="pill" data-v="${k}">${n}</button>`).join(''), c = casesOf(opt.fx, opt.v), at0 = CHOSEN[opt.fx].indexOf(opt.v);
    $('opt-v').innerHTML = pills(shown(opt.fx).map(v => [v, (CHOSEN[opt.fx][0] === v ? '★ ' : '') + f.v[v]])); pick($('opt-v'), 'v', again); $('case').hidden = !c; $('opt-c').innerHTML = c ? pills(Object.entries(c)) : ''; pick($('opt-c'), 'c', again); $('who').hidden = !f.ideas?.[opt.v]?.[4];
    $('about').innerHTML = `<p><b>Today</b>${f.today}</p><p><b>${f.v[opt.v]}</b>${at0 === 0 ? `${LAB2?.picked?.includes(opt.fx) ? 'Chosen' : LAB2?.word || 'Chosen'}. ` : at0 > 0 ? (LAB2 ? 'Suggested too. ' : 'Kept for single cards. ') : ''}${f.ideas?.[opt.v]?.[1] || f.note[opt.v] || f.note}</p>`;
  }

  // ---------------------------------------------------------------- one frame
  let S = null, els = {};
  const list = x => (x === undefined ? [] : [].concat(x));
  function clear(c) { c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, c.canvas.width, c.canvas.height); c.setTransform(dpr, 0, 0, dpr, 0, 0); c.globalAlpha = 1; c.globalCompositeOperation = 'source-over'; }
  function draw(t) {
    const calm = opt.reduced === 'on'; let cx = 0, cy = 0;
    if (!calm) for (const [at0, amp] of S.shake || []) { const s = t - at0, dur = 180 + amp * 16; if (s >= 0 && s < dur) { const a = amp * (1 - s / dur) ** 1.6; cx += Math.sin(s / 9) * a; cy += Math.cos(s / 11) * a; } }
    els.wrap.style.transform = `translate(${cx}px, ${cy}px)`; els.bg.style.transform = `translate(${cx}px, ${cy}px) scale(1.04)`;
    g = use(W, dpr); clear(W); W.translate(cx, cy);
    if (S.dim) { W.fillStyle = `rgba(0, 5, 12, ${S.dim(t)})`; W.fillRect(-100, -100, 1500, 1000); }
    S.under?.(t);
    for (const s of S.rest) { const id = S.board[s]; card(img(id), lie(s)); if (s[1] === 'm' && ST[id]) plate(s, id); }
    S.world?.(t);
    g = use(T, dpr); clear(T); S.top?.(t);
    for (const [at0, a] of S.flash || []) { const s = t - at0; if (s >= 0 && s < 180) add(() => { T.fillStyle = `rgba(255, 255, 255, ${a * (calm ? .2 : 1) * (1 - s / 180)})`; T.fillRect(0, 0, 1280, 800); }); }
    // A played card has left the hand; a drawn one isn't there yet.
    list(S.hand).forEach((k, i) => { const late = list(S.handLate)[i], hu = list(S.handUntil), until = hu[Math.min(i, hu.length - 1)] ?? 0; els.hand[k].style.visibility = t < until || t >= (late ?? Infinity) ? '' : 'hidden'; });
    if (S.lps) steps(t);
    if (S.lp) { const [who, d, at0] = S.lp, k = outC(seg(t, at0, at0 + 650)), from = D.battle[who].lp, now = from + d * k, e = els[who], col = k > 0 && k < 1 ? (d > 0 ? K.life.a : RED) : ''; e.lp.textContent = fmt(now); e.lp.style.color = col; e.bar.style.setProperty('--pct', `${now / D.battle[who].max * 100}%`); e.bar.style.background = d > 0 && t > at0 && t < at0 + 900 ? K.life.a : ''; }
  }

  // LP changing more than once: lps is [who, change, when] in order, and lpFrom
  // what they start at.
  function steps(t) {
    for (const who of ['you', 'opp']) {
      let v = S.lpFrom?.[who] ?? D.battle[who].lp, dir = 0; for (const [w, d, at0] of S.lps) if (w === who) { const k = outC(seg(t, at0, at0 + 500)); v += d * k; if (k > 0 && k < 1) dir = d; }
      const e = els[who]; e.lp.textContent = fmt(v); e.lp.style.color = dir ? (dir > 0 ? K.life.a : RED) : ''; e.bar.style.setProperty('--pct', `${v / D.battle[who].max * 100}%`); e.bar.style.background = dir > 0 ? K.life.a : '';
    }
  }

  // ---------------------------------------------------------------- building a scene
  let building = 0;
  async function build() {
    const mine = ++building; stop(); const f = FX[opt.fx]; if (!shown(opt.fx).includes(opt.v)) opt.v = CHOSEN[opt.fx][0]; const cs = casesOf(opt.fx, opt.v); if (!cs?.[opt.c]) opt.c = cs ? Object.keys(cs)[0] : '';
    // The chosen monster, unless it can't come from there.
    const [, , , , who, can] = FX[opt.fx].ideas?.[opt.v] || []; if (!who?.[opt.a] || !can(who[opt.a], opt.c)) opt.a = ''; showPick();
    const idea = f.ideas?.[opt.v], s = idea ? idea[2](opt.c, opt.a) : f.make(opt.v, opt.c); s.board ||= BOARD; const ids = [...new Set([...f.cards, ...(s.show ? [s.show] : []), ...(f.extra || []), ...Object.values(s.board), ...Object.values(s.handSet || {})].filter(i => i !== 'back'))];
    const want = [['back', `${window.TEX}/cover.png`], ...ids.map(i => [`c${i}`, `${window.CARDS}/${i}.png`]), ...[...new Set([...(s.art || []), ...[ID.pot, ID.bewd].filter(i => ids.includes(i))])].map(i => [`a${i}`, `${window.IMG}/cards_cropped/${i}.jpg`]), ...(s.icons || []).map(i => [`s_${i}`, `${window.IMG}/sigils/${i}.png`])];
    const got = await Promise.all(want.map(async ([k, u]) => [k, images[k]?.width ? images[k] : await load(u)])); if (mine !== building) return; for (const [k, i] of got) images[k] = i;
    if (!$('who').hidden) $('opt-a').value = opt.a || s.show;
    S = s; S.rest = Object.keys(S.board).filter(k => !(S.own || []).includes(k));
    // The battle mockup with an empty field: the cards on it are drawn here.
    const keep = D.battle, none = [null, null, null, null, null], h = [ID.skull, ID.hinotama, ID.celtic, 17358176, ID.bewd]; if (S.handCard) h[list(S.hand)[0]] = S.handCard; Object.entries(S.handSet || {}).forEach(([k, i]) => { h[k] = i; }); if (opt.fx === 'set') h[2] = ID.mirror;
    D.battle = { ...keep, handFocus: -1, actions: [], damage: 0, phase: 'M1', hand: h, oppMon: none, oppST: none, youMon: none, youST: none, ribbon: [['a', 'Select'], ['y', 'Log']] };
    const host = $('host'); host.innerHTML = SCREENS.battle(); D.battle = keep; host.classList.toggle('bright', opt.bg === 'bright'); host.classList.toggle('short-info', !!S.shortInfo);
    const scr = host.querySelector('.scr'), info = scr.querySelector('.detail'); info.innerHTML = S.sigil ? `<h2>${S.sigil[1]}</h2><div class="fx-sigil ${S.sigil[3] || ''}">${S.sigil[0] ? `<img src="${window.IMG}/sigils/${S.sigil[0]}.png" alt="">` : '<span class="ico">skull</span>'}</div><p>${S.sigil[2]}</p>` : `<h2>${f.name}</h2><img class="fx-card" src="${window.CARDS}/${S.show || f.cards[0]}.png" alt="">`;
    dpr = Math.min(2, Math.max(1, (window.devicePixelRatio || 1) * $('stage').clientWidth / 1280)); [W, T] = ['fx-world', 'fx-top'].map(id => { const e = mk(1280 * dpr, 800 * dpr); e.id = id; e.className = 'fxc'; scr.append(e); return e.getContext('2d'); });
    els = { wrap: scr.querySelector('.field-wrap'), bg: scr.querySelector('.arena-bg'), hand: [...scr.querySelectorAll('.hand .h')] }; for (const who of ['you', 'opp']) { const b = scr.querySelector(`.hud-${who}`); els[who] = { lp: b.querySelector('.lp'), bar: b.querySelector('.lpbar i') }; }
    $('seek').max = S.end; $('marks').innerHTML = (S.marks || [[S.hit, `key ${S.hit}`]]).map(([t, n]) => `<span class="mark" style="left:${t / S.end * 100}%">${n}</span>`).join(''); seek(0);
  }

  // ---------------------------------------------------------------- playing
  let pos = 0, playing = false, last = 0, due = [], raf = 0, heard = [];
  function seek(ms) { pos = ms; $('seek').value = ms; $('time').textContent = `${Math.round(ms)} / ${S.end} ms`; draw(ms); }
  function stop() { playing = false; cancelAnimationFrame(raf); $('pause').textContent = 'Resume'; heard.forEach(a => a.pause()); heard = []; }
  function sound([, name, gain = 1, rate = 1]) { if (opt.sound !== 'on') return; const a = new Audio(SND + name); a.preservesPitch = false; a.playbackRate = clamp(rate * Math.max(.5, +opt.speed), .25, 4); a.volume = clamp(opt.vol * gain); heard.push(a); a.play().catch(() => {}); }
  function resume() { if (!S) return; if (pos >= S.end) pos = 0; cancelAnimationFrame(raf); playing = true; last = performance.now(); due = (S.sounds || []).filter(s => s[0] >= pos).sort((a, b) => a[0] - b[0]); $('pause').textContent = 'Pause'; raf = requestAnimationFrame(tick); }
  function play() { if (freezeAt !== null || !S) return; stop(); pos = 0; resume(); }
  // On to the next case, then the next idea, then the next effect.
  function next(d = 1) { const all = Object.keys(FX).flatMap(k => shown(k).flatMap(v => Object.keys(casesOf(k, v) || { '': '' }).map(c => [k, v, c]))), i = all.findIndex(([k, v, c]) => k === opt.fx && v === opt.v && c === opt.c); opt.a = ''; [opt.fx, opt.v, opt.c] = all[(i + d + all.length) % all.length]; return again(); }
  function tick(now) {
    if (!playing) return; pos += Math.min(60, now - last) * +opt.speed; last = now; while (due.length && due[0][0] <= pos) sound(due.shift());
    // Something that stays (S.stays: from when): on and on, with no seam.
    if (S.stays !== undefined && opt.mode !== 'tour' && pos >= S.end) { while (pos >= S.end) pos -= S.end - S.stays; } else if (pos >= S.end + (opt.mode === 'once' ? 0 : 500)) { if (opt.mode === 'loop') return play(); if (opt.mode === 'tour') return void next(); playing = false; seek(S.end); $('pause').textContent = 'Resume'; return; }
    const p = pos; seek(Math.min(p, S.end)); pos = p; raf = requestAnimationFrame(tick);
  }
  $('play').onclick = play; $('pause').onclick = () => (playing ? stop() : resume()); $('prev').onclick = () => next(-1); $('next').onclick = () => next();
  $('seek').oninput = e => { stop(); seek(+e.target.value); };
  addEventListener('keydown', e => {
    if (e.target.tagName === 'INPUT' && e.key.startsWith('Arrow')) return;
    if (e.key === 'r') play(); else if (e.key === 'n') next(); else if (e.key === 'p') next(-1); else if (e.key === ' ') { e.preventDefault(); $('pause').click(); } else if ((e.key === 'ArrowLeft' || e.key === 'ArrowRight') && S) { stop(); seek(clamp(pos + (e.key === 'ArrowLeft' ? -16 : 16), 0, S.end)); }
  });
  function fit() { $('host').style.transform = `scale(${$('stage').clientWidth / 1280})`; } addEventListener('resize', fit); fit();

  // For card_fx_shoot.py.
  window.LAB = { all: () => Object.entries(FX).map(([k, f]) => [k, f.group, f.name, f.v, Object.fromEntries(Object.keys(f.v).map(v => [v, casesOf(k, v) || { '': '' }])), CHOSEN[k]]), set: async o => { Object.assign(opt, { show: 'all', a: '' }, o); await build(); return S.end; }, seek };
  Promise.all(['900 20px Orbitron', '800 20px Orbitron', "12px 'Share Tech Mono'"].map(f => document.fonts.load(f))).then(build).then(() => { if (freezeAt !== null) seek(Math.min(freezeAt, S.end)); else play(); document.documentElement.dataset.ready = '1'; }).catch(e => { $('about').textContent = `Can't show the lab: ${e.message}. It needs the art (see the README) and the cards make_cards.py draws.`; });
}());
