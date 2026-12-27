// Sigil effects lab, "Ready to use": the Extra Deck saying one of your sigils
// can be used from it now (Fusion Time and the others under its Sigil button).
//
// Unlike the lab's other effects this isn't a moment: it wakes once (WAKE ms),
// then stays for as long as the sigil can be used, so it has to be calm. After
// WAKE everything repeats every LOOP ms.
window.SIGIL_FX_READY = kit => {
  const { clamp, lerp, seg, outC, inOut, outBack, env, rnd, rgba, P, dot, add, poly, line, outline, card } = window.FXC;
  const { G, K, ID, at, lie, img, tag, ST, X, YOU, SOUL = 'SoulFusion', medal, pulse, flatHex, flatIcon, PLATE, scene } = kit;
  const TAU = Math.PI * 2, WAKE = 600, LOOP = 2400, INK = '#020a10', ICON = 'FusionTime', MASAKI = 44287299;
  Object.assign(ST, { [MASAKI]: [1100, 1100] });
  const E = at('ye'), TOP = 10, W2 = 40, H2 = 58;
  const CASES = { one: 'One ready', two: 'Two ready', on: 'Cursor on it' };
  const TIME = [ICON, 'Fusion Time', 'You can Fusion Summon 1 Fusion Monster from your Extra Deck, using monsters you control as Fusion Material, without "Polymerization".'];

  const wake = t => seg(t, 0, WAKE), breath = t => .5 - .5 * Math.cos((t - WAKE) / LOOP * TAU) * wake(t);
  const turnAt = (t, every = LOOP) => ((t - WAKE) / every % 1 + 1) % 1;
  // A lit line that reads on a bright field too: ink under it.
  function lit(pts, el, w, a) { if (a <= 0) return; line(pts, rgba(INK, .5 * a), w * 2.6); add(() => line(pts, rgba(el.a, .45 * a), w * 3.4)); line(pts, rgba(el.a, a), w); add(() => line(pts, rgba(el.c, .6 * a), w * .4)); }
  // The pile, its top card at `p`.
  function pile(p = {}, o = {}) { for (let i = 0; i < 5; i++) card(img('back'), lie('ye', 0, { z: i * 2 })); card(img('back'), lie('ye', 0, { z: TOP, ...p }), o); }
  // A point of the top card: u, v from -1 to 1.
  const on = (u, v, z = TOP + 1) => P(E.x + u * W2, E.y + v * H2, z).slice(0, 2);
  const rim = (g = 0, z = TOP) => { const w = W2 + g, h = H2 + g; return [[-w, -h], [w, -h], [w, h], [-w, h], [-w, -h]].map(([x, y]) => P(E.x + x, E.y + y, z)); };
  // How many are ready, or, with the cursor on it, which.
  function label(t, c, el = YOU) {
    const [x, y] = on(0, 1);
    if (c === 'on') tag('FUSION TIME', x + 14, y + 20, el, outC(seg(t, 200, 420)), 13);
    if (c === 'two') { const q = on(1, -1); tag('2', q[0] + 2, q[1] + 6, el, seg(t, 400, 600), 14); }
  }
  // Every idea: the same field, a wake and two turns of the loop.
  const make = (o, sound = true) => c => scene(TIME, {
    icons: [ICON, SOUL], own: ['ye'], hit: WAKE, stays: WAKE, shortInfo: true, marks: [[WAKE, 'it stays like this'], [WAKE + LOOP, 'repeats']], end: WAKE + 2 * LOOP,
    board: { ym1: X.flame, ym2: MASAKI, ys1: 'back', om2: ID.jinn, os3: 'back', ye: 'back' }, sounds: sound ? [[0, 'cyber_popin.mp3', .5, .9]] : [],
    under: t => o.under?.(t, c), world: t => { (o.pile || pile)(t, c); o.over?.(t, c); }, top(t) { o.top?.(t, c); if (!o.own) label(t, c, o.el); },
  });
  const plain = t => pile();

  const ideas = {
    // The swirl every card back already has.
    swirl: ['Swirl wakes', 'The swirl printed on the card back starts to turn, in Fusion purple, drawing sparks into its eye. It is the same whirl the Fusion Summon opens with, so the Extra Deck looks like it is already pulling. Nothing is added round the pile: the card itself does it.', make({ el: K.fusion,
      pile(t, c) { pile({ z: TOP + (c === 'on' ? 10 * outBack(seg(t, 100, 420)) : 0) }, { glow: (.35 + .35 * breath(t)) * wake(t), color: K.fusion.a }); },
      over(t, c) {
        const a = outC(wake(t)), el = K.fusion, z = TOP + 1 + (c === 'on' ? 10 * outBack(seg(t, 100, 420)) : 0), spin = -(t - WAKE) / LOOP * TAU * (c === 'two' ? 2 : 1), R = .86;
        const p = (r, q) => on(Math.cos(q) * r * R, Math.sin(q) * r * R, z);
        poly(Array.from({ length: 32 }, (_, i) => p(1, i / 32 * TAU)), rgba(el.d, .72 * a));
        for (let i = 0; i < 6; i++) { const arm = Array.from({ length: 18 }, (_, j) => { const k = j / 17; return p(.12 + .86 * k, spin + i * TAU / 6 + k * 2.5); }); add(() => { line(arm, rgba(el.a, .4 * a), 7); line(arm, rgba(i % 2 ? el.a : el.b, .95 * a), 2.4); }); }
        poly(Array.from({ length: 20 }, (_, i) => p(.2, i / 20 * TAU)), rgba('#000000', .85 * a));
        add(() => {
          line([...Array.from({ length: 33 }, (_, i) => p(.2, i / 32 * TAU))], rgba(el.c, .9 * a), 1.4); dot(...on(0, 0, z), 26 + 8 * breath(t), el.a, .55 * a);
          for (let i = 0; i < 14; i++) { const k = (turnAt(t) + rnd(5, i)) % 1, r = 1.7 * (1 - k) + .15, q = rnd(5, i, 1) * TAU + spin * .5 + k * 3; const [x, y] = on(Math.cos(q) * r * R, Math.sin(q) * r * R, z + 26 * (1 - k)); dot(x, y, 5, i % 3 ? el.b : el.c, a * Math.sin(k * Math.PI)); }
        });
        lit(rim(1, z - 1), el, 1.6, a * (.6 + .4 * breath(t)));
      } }), CASES],
    // The sigil itself.
    medal: ['Medal on top', 'The sigil’s own medal comes up out of the pile and floats over it, turning once in a while, with a hexagon going out across the mat. You see which sigil it is without opening anything; two ready are two medals.', make({ own: true, pile: plain,
      under(t) { const k = turnAt(t), a = wake(t); lit([...flatHex(E.x, E.y, 62 + 40 * outC(k), 2), flatHex(E.x, E.y, 62 + 40 * outC(k), 2)[0]], YOU, 2, a * (1 - k)); },
      top(t, c) {
        const [x, y] = on(0, 0), up = outBack(seg(t, 0, 480)), bob = 4 * breath(t), big = c === 'on' ? 1.22 : 1, r = 33 * big;
        const [l, m] = [on(-.75, .5), on(.75, .5)]; add(() => poly([l, [x - r * .8, y - 30 * up - bob], [x + r * .8, y - 30 * up - bob], m], rgba(YOU.a, .16 * wake(t))));
        const spin = q => { const k = seg(turnAt(t, LOOP * 2), q, q + .16); return (t < WAKE ? Math.cos((1 - outC(seg(t, 0, 480))) * TAU) : Math.cos(inOut(k) * TAU)); };
        const each = c === 'two' ? [[SOUL, 25, -10, .82, .3], [ICON, -23, 4, .92, .1]] : [[ICON, 0, 0, 1, .1]];
        for (const [ic, dx, dy, s, q] of each) medal(ic, x + dx * up, y - 28 * up - bob + dy, r * s * lerp(.3, 1, up), { a: seg(t, 0, 120), turn: spin(q), glow: .5 + .4 * breath(t), white: .7 * env(t, 380, 480, 500, 760) });
        pulse(t - 480, x, y - 28, r, YOU); if (c === 'on') tag('FUSION TIME', x + 14, y + 66, YOU, outC(seg(t, 200, 420)), 13);
      } }), CASES],
    lift: ['Top card lifts', 'The top card comes loose and floats, and light spills out of the gap. It looks like a card waiting to be taken, and it is the only thing on the field that isn’t lying flat.', make({
      pile(t, c) {
        for (let i = 0; i < 5; i++) card(img('back'), lie('ye', 0, { z: i * 2 }));
        const k = outBack(wake(t)), h = (c === 'on' ? 44 : 24) + 7 * breath(t), z = TOP + h * k, a = wake(t);
        add(() => { poly(rim(-3, TOP), rgba(YOU.a, .85 * a)); poly(rim(-9, TOP), rgba(YOU.c, .8 * a)); const lo = rim(-2, TOP), hi = rim(5, z); for (let i = 0; i < 4; i++) poly([lo[i], lo[i + 1], hi[i + 1], hi[i]], rgba(YOU.a, .3 * a)); dot(...on(0, .9), 80, YOU.a, .4 * a); });
        const n = c === 'two' ? 2 : 1; for (let i = 0; i < n; i++) card(img('back'), lie('ye', 0, { z: z + i * 13 * k, x: E.x + i * 5, rz: (.05 * Math.sin((t - WAKE) / LOOP * TAU) + (c === 'two' ? .12 * (i - .5) : 0)) * k, rx: -.1 * k }), { glow: .4 * a, color: YOU.a });
        add(() => { for (let i = 0; i < 12; i++) { const q = (turnAt(t) + rnd(8, i)) % 1, [x, y] = P(E.x + (rnd(8, i, 1) - .5) * 100, E.y + (rnd(8, i, 2) - .5) * 130, TOP + q * 80); dot(x, y, 5, i % 3 ? YOU.a : YOU.c, a * Math.sin(q * Math.PI)); } });
      } }), CASES],
    brand: ['Branded', 'The sigil is burned onto the back of the top card in a hexagon, glowing as it breathes, and a glint crosses the card every couple of seconds. The quietest one that still says which sigil it is.', make({
      pile(t) { pile({}, { glow: .3 * breath(t) * wake(t), color: YOU.a }); },
      over(t, c) {
        const a = wake(t), z = TOP + 1, s = c === 'on' ? 1.16 : 1, hx = r => { const p = flatHex(E.x, E.y, r * s, z, 0); return [...p, p[0]]; }, two = c === 'two' && turnAt(t, LOOP * 2), fade = c === 'two' ? clamp(env(two, .46, .5, .96, 1)) : 0;
        poly(hx(38), rgba('#04141c', .94 * a)); add(() => poly(hx(38), rgba(YOU.a, (.12 + .2 * breath(t)) * a)));
        flatIcon(ICON, E.x, E.y, 56 * s, a * (1 - fade), z); if (fade) flatIcon(SOUL, E.x, E.y, 56 * s, a * fade, z);
        lit(hx(38), YOU, 2.6, a); add(() => line(hx(42 + 4 * breath(t)), rgba(YOU.b, .5 * a), 1));
        if (t < WAKE + 200) add(() => poly(hx(38), rgba('#ffffff', env(t, 60, 200, 260, WAKE + 100))));
        const k = lerp(-2, 2, seg(turnAt(t), .55, .85)), e = v => clamp(v, -1, 1); if (k > -2 && k < 2) add(() => poly([on(e(k - .35 + .4), -1), on(e(k + .4), -1), on(e(k - .4), 1), on(e(k - .75), 1)], rgba('#ffffff', .5 * a)));
      } }), CASES],
    circle: ['Hexagon on the mat', 'A hexagon is drawn on the mat round the pile and stays, with two lights running along it. Brighter with the cursor on it, a second hexagon when two are ready. Sits under everything, so it covers no card.', make({ pile: plain,
      under(t, c) {
        const a = wake(t), ringAt = (r, dir, off) => {
          const h = flatHex(E.x, E.y, r, 1), p = q => { const f = ((q % 1) + 1) % 1 * 6, i = Math.floor(f), e = f - i; return [0, 1].map(n => lerp(h[i % 6][n], h[(i + 1) % 6][n], e)); };
          const upto = Array.from({ length: 61 }, (_, i) => p(i / 60 * .9999 * inOut(a))); lit(upto, YOU, c === 'on' ? 3.4 : 2.2, (.45 + .25 * breath(t)) * (c === 'on' ? 1.4 : 1));
          if (t > 200) for (const o of [0, .5]) { const q0 = off + o + dir * (t - WAKE) / LOOP, tail = Array.from({ length: 12 }, (_, j) => p(q0 - dir * j * .012)); for (let j = 0; j < 11; j++) lit([tail[j], tail[j + 1]], YOU, 4 * (1 - j / 12), a * (1 - j / 12)); add(() => dot(...tail[0], 20, YOU.c, a)); }
        };
        poly(flatHex(E.x, E.y, 84, 1), rgba(YOU.d, .55 * a)); ringAt(84, 1, 0); if (c === 'two') ringAt(98, -1, .25);
      } }), CASES],
    beacon: ['Beacon', 'A soft column of light over the pile with hexagons rising through it. The easiest to spot from across the screen, and the loudest: it is there the whole Main Phase.', make({ pile: (t, c) => pile({}, { glow: .3 * wake(t), color: YOU.a }),
      over(t, c) {
        const a = wake(t), H = (c === 'on' ? 170 : 130) * outC(a), el = c === 'two' ? K.fusion : YOU, lo = rim(-2, TOP), hi = rim(8, TOP + H), g = G();
        const y0 = (lo[2][1] + lo[0][1]) / 2, y1 = hi[0][1]; add(() => { const gr = g.createLinearGradient(0, y0, 0, y1); gr.addColorStop(0, rgba(YOU.a, .3 * a)); gr.addColorStop(1, rgba(YOU.a, 0)); poly([lo[3], lo[0], hi[0], hi[1], lo[1], lo[2]], gr); });
        for (let i = 0; i < 3; i++) { const k = (turnAt(t) + i / 3) % 1, h = flatHex(E.x, E.y, 46 - 8 * k, TOP + H * k); lit([...h, h[0]], i === 1 ? el : YOU, 2.2, a * Math.sin(k * Math.PI)); }
        add(() => { for (let i = 0; i < 12; i++) { const k = (turnAt(t) * 2 + rnd(3, i)) % 1, [x, y] = P(E.x + (rnd(3, i, 1) - .5) * 74, E.y + (rnd(3, i, 2) - .5) * 100, TOP + H * k); dot(x, y, 4.5, YOU.c, a * Math.sin(k * Math.PI)); } });
      } }), CASES],
    wire: ['Fed from your LP box', 'Sigils live in your LP box, so a pulse runs from it along the mat into the Extra Deck, and brackets round the pile flash as it arrives. Says whose power it is, and the movement leads your eye there.', make({ pile: (t) => { const hit = t > WAKE ? env(turnAt(t), .4, .45, .5, .8) : 0; pile({}, { glow: .15 * wake(t) + .6 * hit, color: YOU.a }); },
      under(t, c) {
        const A = [PLATE.you[0] + 40, PLATE.you[1] - 34], B = on(-1.15, .4, 1), m = [A[0], B[1]], a = wake(t), len1 = Math.abs(A[1] - B[1]), len = len1 + Math.abs(B[0] - m[0]), p = q => (q * len < len1 ? [A[0], lerp(A[1], m[1], q * len / len1)] : [lerp(m[0], B[0], (q * len - len1) / (len - len1)), B[1]]);
        for (const dy of c === 'two' ? [0, 9] : [0]) { const s = q => { const [x, y] = p(q); return [x + dy, y + dy]; }; lit(Array.from({ length: 41 }, (_, i) => s(i / 40 * a)), YOU, 1.4, .5 * a); if (t > WAKE) { const k = seg((turnAt(t) + dy * .03) % 1, 0, .45); if (k > 0 && k < 1) for (let j = 0; j < 10; j++) { const q = Math.max(0, inOut(k) - j * .018); add(() => dot(...s(q), 15 * (1 - j / 12), j ? YOU.a : YOU.c, 1 - j / 11)); } } }
      },
      over(t, c) {
        const a = wake(t), hit = t > WAKE ? env(turnAt(t), .4, .45, .5, .85) : 0, g = (c === 'on' ? 5 : 9) + 7 * (1 - outC(a)) - 3 * hit, w = W2 + g, h = H2 + g, L = 18;
        for (const [sx, sy] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) lit([[sx * (w - L), sy * h], [sx * w, sy * h], [sx * w, sy * (h - L)]].map(([x, y]) => P(E.x + x, E.y + y, 2)), YOU, 2.6 + 1.6 * hit, a * (.6 + .4 * Math.max(hit, c === 'on' ? 1 : 0)));
      } }), CASES],
    today: ['Yellow dashes', 'For comparison: the outline the game puts round every card of yours that can do something. It says “you can click here” but nothing about a sigil.', make({ own: true, pile: plain,
      over() { const z = 1, r = rim(6, z), g = G(); g.save(); g.setLineDash([9, 7]); line(r, '#ffd21f', 2.6); g.restore(); } }, false), { one: 'One ready' }],
  };
  return { ready: { group: 'Ready to use', name: 'Extra Deck: a sigil can be used', today: 'Nothing on the Extra Deck. Cards that can act themselves get a dashed yellow outline.', ideas } };
};
