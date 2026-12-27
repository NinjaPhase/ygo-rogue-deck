// Collection: the Spirits and Sigils tabs, and Spirit Mode's achievements.
// Names, texts, groups and buffs are the game's own (spirit-data.js); the
// profile's progress and the feats are made up.
window.SPIRIT = function ({ ico, key, bar, frame }) {
  const D = window.SPIRIT_DATA, IMG = '../../../../assets/img/';
  const G = Object.fromEntries(D.groups.map(g => [g.id, g]));
  const S = Object.fromEntries(D.sigils.map(s => [s.id, s]));
  const RN = ['I', 'II', 'III'];

  // ---------------------------------------------------------------- the made-up profile
  const HIDDEN = new Set(['conduit', 'breath', 'backdraft', 'dragonriders', 'jack_in_the_box', 'rift']);
  const P = {
    won: new Set(['command_knight']),
    ranks: { round_table: 3, armory: 3, dojo: 2, manifest: 2, treasury: 2, little_army: 1, lone_wolf: 1, pot_luck: 1 },
    // A sigil is seen with both its groups, so one of a hidden group isn't.
    seen: new Set(D.sigils.filter((s, i) => !(s.groups || []).some(g => HIDDEN.has(g)) && i % 7 !== 3).map(s => s.id)),
    buffsSeen: new Set(['wider_circuit', 'stand_together', 'shared_strength', 'loyal_return', 'lifeline', 'second_order', 'reserves', 'outnumbered']),
    buffsTaken: new Set(['wider_circuit', 'stand_together', 'reserves']),
    fresh: new Set(['rank:round_table']),
  };
  D.spirits.forEach(s => P.seen.add(s.relic));
  P.seen.delete('violet_staff');
  // A Rank reached means that many sigils were seen.
  for (const [g, r] of Object.entries(P.ranks)) D.sigils.filter(s => (s.groups || []).includes(g) && !s.groups.some(x => HIDDEN.has(x))).slice(0, r + 1).forEach(s => P.seen.add(s.id));
  const open = s => !s.unlock_by || P.won.has(s.unlock_by.won_as);
  open(D.spirits.find(s => s.id === 'dark_magician')) && P.seen.add('violet_staff');
  const inGroup = g => D.sigils.filter(s => (s.groups || []).includes(g));
  const known = g => inGroup(g).some(s => P.seen.has(s.id));
  const nSeen = l => l.filter(s => P.seen.has(s.id)).length;

  // ---------------------------------------------------------------- pieces
  const sig = (s, cls = '') => `<img class="sg ${cls} ${P.seen.has(s.id) ? '' : 'dark'}" src="${IMG}sigils/${encodeURIComponent(s.icon)}" alt="">`;
  const pips = (g, n) => `<span class="rk" style="--g:${g.color}">${RN.map((_, i) => `<i class="${i < n ? 'on' : ''}"></i>`).join('')}</span>`;
  const chip = g => `<span class="gchip" style="--g:${g.color}">${ico(g.glyph)}</span>`;
  const cut = s => `<img src="${IMG}spirits/${s.portrait}" alt="" class="${open(s) ? '' : 'dark'}">`;
  const st = (c, i, t) => `<span class="st ${c}">${ico(i)}${t}</span>`;

  // ---------------------------------------------------------------- Spirits
  // `focus`: the buff the box describes; none, the passive.
  function spirits(id, focus) {
    const w = D.spirits.find(s => s.id === id), ok = open(w), won = P.won.has(id);
    const tiles = D.spirits.map(s => `<div class="sp ${P.won.has(s.id) ? 'earned' : open(s) ? 'open' : 'locked'} ${s.id === id ? (focus ? 'at' : 'focus') : ''}">${cut(s)}${open(s) ? '' : ico('lock', 'lk')}${P.won.has(s.id) ? ico('trophy', 'cup') : ''}</div>`).join('');
    const buff = b => {
      const seen = P.buffsSeen.has(b.id);
      return `<div class="bf ${seen ? '' : 'unk'} ${focus === b.id ? 'focus' : ''}">${ico(seen ? b.glyph : 'help')}<span>${seen ? b.name : '???'}</span>${P.buffsTaken.has(b.id) ? ico('check', 'ok') : ''}</div>`;
    };
    const own = D.buffs.filter(b => b.spirit === id), any = D.buffs.filter(b => !b.spirit);
    const f = D.buffs.find(b => b.id === focus), r = S[w.relic];
    const info = f
      ? P.buffsSeen.has(f.id)
        ? `<div class="ih">${ico(f.glyph)}<b>${f.name}</b><span>${P.buffsTaken.has(f.id) ? 'Taken before' : 'Offered, never taken'}</span></div><p>${f.effect_text}</p>`
        : `<div class="ih">${ico('help')}<b>???</b><span>Never offered</span></div><p class="dim">Buffs are offered after a won Shadow Duel.</p>`
      : `<div class="ih">${ico('auto_awesome')}<b>Passive</b><span>Always on</span></div><p>${w.passive}</p>`;
    const detail = ok ? `
        <div class="sect">Passive and buffs</div>
        <div class="info">${info}</div>
        <div class="sect">Starting sigil</div>
        <div class="srow">${sig(r)}<div><b>${r.name}</b>${(r.groups || []).filter(known).map(g => chip(G[g])).join('')}</div></div>
        <div class="sect">Its own buffs</div>
        ${own.length ? `<div class="bfs">${own.map(buff).join('')}</div>` : '<div class="fine">None yet: it is offered the ones below.</div>'}
        <div class="sect">Buffs any Spirit can have</div>
        <div class="bfs">${any.map(buff).join('')}</div>`
      : `<div class="sect">How to unlock</div><div class="tbox">${w.unlock === '???' ? '???' : w.unlock + '.'}</div>
        <div class="fine">Its passive, starting sigil and buffs are shown once it is unlocked.</div>`;
    return frame({
      tab: 'spirits', sub: `<b>${P.won.size}</b> of ${D.spirits.length} won with`,
      body: `<div class="splist"><div class="gh"><span class="label">Spirits</span></div><div class="sps">${tiles}</div></div>
        <div class="stage ${ok ? '' : 'shut'}"><div class="halo"></div>${cut(w)}<div class="nmb"><div><div class="nm">${ok ? w.name : '???'}</div><div class="fo">${ok ? `Focus: ${w.focus}` : 'Locked'}</div></div>
          ${won ? st('earned', 'trophy', 'Run won') : ok ? st('prog', 'lock_open', 'Unlocked') : st('locked', 'lock', 'Locked')}</div></div>
        <div class="det wide plate">${detail}</div>`,
      ctl: [['✥', 'Move'], ...(ok ? [focus ? ['Y', 'Back to Spirits'] : ['Y', 'Look at buffs']] : [])],
    });
  }

  // ---------------------------------------------------------------- Sigils
  const PAGE = 16;
  function sigils(gid, sid) {
    const g = G[gid], at = D.groups.indexOf(g), page = Math.floor(at / PAGE), pages = Math.ceil(D.groups.length / PAGE);
    const rows = D.groups.slice(page * PAGE, (page + 1) * PAGE).map(x => {
      const k = known(x.id), l = inGroup(x.id);
      return `<div class="gr ${x === g ? 'on' : ''} ${k ? '' : 'unk'}" style="--g:${x.color}">${ico(k ? x.glyph : 'help')}<span class="n">${k ? x.name : '???'}</span>${k ? pips(x, P.ranks[x.id] || 0) + `<span class="c">${nSeen(l)}/${l.length}</span>` : ''}</div>`;
    }).join('');
    const list = inGroup(gid), k = known(gid);
    const tiles = list.map(s => {
      const seen = P.seen.has(s.id);
      return `<div class="sgt ${seen ? '' : 'unk'} ${s.id === sid ? 'focus' : ''}">${sig(s)}<div class="n">${seen ? s.name : '???'}</div></div>`;
    }).join('');
    const best = P.ranks[gid] || 0;
    const ranks = k ? g.ranks.map((t, i) => `<div class="rr ${i < best ? 'on' : ''}"><b>${RN[i]}</b><p>${t}</p></div>`).join('') : '<div class="fine">A group is shown once you have seen one of its sigils.</div>';
    const s = S[sid], seen = P.seen.has(sid), starts = D.spirits.find(x => x.relic === sid && open(x));
    const det = seen ? `<div class="sgbig">${sig(s)}</div><div><div class="nm">${s.name}</div></div>
        <div class="tbox">${s.effect_text}</div>
        <div class="sect">Groups</div>
        <div class="gls">${(s.groups || []).map(x => `<div class="gl" style="--g:${G[x].color}">${ico(G[x].glyph)}${G[x].name}${pips(G[x], P.ranks[x] || 0)}</div>`).join('')}</div>
        <div class="fine">Usual price <b>${s.price}</b> coins.${starts ? ` ${starts.name} starts with it.` : ''}</div>`
      : `<div class="sgbig">${sig(s)}</div><div><div class="nm">???</div></div><div class="tbox off">Not seen yet.</div>
        <div class="fine">A sigil is shown here once its picture has come up in a run: in a shop, as a reward, or in a slot.</div>`;
    return frame({
      tab: 'sigils', sub: `<b>${P.seen.size}</b> of ${D.sigils.length} sigils seen`,
      body: `<div class="grail"><div class="gh"><span class="label">Groups</span><span class="pg">${page + 1}/${pages}</span></div>${rows}</div>
        <div class="grid" style="--g:${k ? g.color : '#7f9aa3'}"><div class="gh"><span class="label" style="color:var(--g)">${k ? g.name : '???'}</span><span class="pg">${nSeen(list)} of ${list.length} seen</span></div>
          <div class="sgs">${tiles}</div>
          <div class="ranks"><div class="sect">${k ? `Ranks · best reached: ${best ? RN[best - 1] : 'none'}` : 'Ranks'}</div>${ranks}</div></div>
        <div class="det plate">${det}</div>`,
      ctl: [['✥', 'Move'], ['LB', ''], ['RB', 'Group']],
    });
  }

  // ---------------------------------------------------------------- achievements
  const ACH = [];
  const add = (cat, id, name, icon, desc, have, need, x = {}) => ACH.push({ cat, id, name, icon, desc, have: Math.min(have, need), need, ...x });
  for (const s of D.spirits) {
    const next = D.spirits.find(o => o.unlock_by && o.unlock_by.won_as === s.id);
    const ok = open(s);
    add('sp_spirits', `spirit:${s.id}`, ok ? s.name : '???', ok ? 'auto_awesome' : 'lock', ok ? `Win a run with ${s.name}` : 'Win a run with a Spirit you haven\'t unlocked', P.won.has(s.id) ? 1 : 0, 1, { spirit: s, spiritReward: next });
  }
  for (const g of D.groups) {
    const k = known(g.id);
    add('sp_groups', `rank:${g.id}`, k ? g.name : '???', k ? g.glyph : 'help', k ? `Reach Rank III in ${g.name}` : 'Reach Rank III in a group you haven\'t seen', P.ranks[g.id] || 0, 3, { rank: true });
  }
  const third = Math.round(D.sigils.length / 3), r3 = Object.values(P.ranks).filter(r => r === 3).length;
  add('sp_finds', 'f:third', 'Curious', 'visibility', `See ${third} different sigils`, P.seen.size, third);
  add('sp_finds', 'f:two', 'Collector', 'visibility', `See ${third * 2} different sigils`, P.seen.size, third * 2);
  add('sp_finds', 'f:all', 'Every Sigil', 'workspace_premium', 'See every sigil', P.seen.size, D.sigils.length);
  add('sp_finds', 'f:groups', 'Every Group', 'layers', 'See a sigil of every group', D.groups.filter(g => known(g.id)).length, D.groups.length);
  add('sp_finds', 'f:buffs', 'Every Buff', 'add_circle', 'Take every buff', P.buffsTaken.size, D.buffs.length);
  add('sp_finds', 'f:ranks', 'Every Rank', 'trophy', 'Reach Rank III in every group', r3, D.groups.length);
  for (const [id, name, icon, desc, have = 0, need = 1] of [
    ['spares', 'Nothing Spare', 'inventory_2', 'Win a run with no spare sigils at the end', 1],
    ['twins', 'Double Circuit', 'sync', 'Have 2 groups at Rank III at the same time'],
    ['wide', 'Spread Thin', 'category', 'Have 5 active groups at the same time', 1],
    ['six', 'Full Circuit', 'diamond', 'Win a Duel with 6 sigils in slots'],
    ['one', 'Less Is More', 'remove_circle', 'Win a Shadow Duel with only 1 sigil in a slot'],
    ['self', 'In Person', 'person', 'Win a Duel while you control a monster with your Duel Spirit\'s name', 1],
    ['hit', 'Overkill', 'bolt', 'Inflict 5000 or more damage at once'],
    ['untouched', 'Untouched', 'shield', 'Win a Shadow Duel without losing LP'],
    ['coins', 'Hoarder\'s Luck', 'monetization_on', 'Hold 300 coins at once', 186, 300],
  ]) add('sp_feats', `sf:${id}`, name, icon, desc, have, need);
  // Hidden: only "???" until earned. One for each Spirit, done as that Spirit.
  for (const [spirit, id, name, icon, desc, have = 0] of [
    ['command_knight', 'captain', 'Captain\'s Commander', 'flag', 'Summon "Command Knight" with the effect of "Marauding Captain"'],
    ['baby_dragon', 'thousand', 'Not so Baby Dragon', 'trending_up', 'Fuse "Baby Dragon" and "Time Wizard" into "Thousand Dragon"', 1],
    ['dark_magician', 'apprentice', 'Master and Apprentice', 'auto_awesome', 'Control "Dark Magician" and "Dark Magician Girl" at the same time'],
    ['blue_eyes_white_dragon', 'toon', 'Cartoon Violence', 'star', 'Summon "Blue-Eyes Toon Dragon"'],
    ['red_eyes_black_dragon', 'family', 'Red-Eyes Family Reunion', 'group', 'Summon "Red-Eyes Black Dragon", "Red-Eyes Black Metal Dragon" and "Red-Eyes Darkness Dragon" in the same Duel'],
    ['gaia_the_dragon_champion', 'champion', 'The Proper Champion', 'crown', 'Equip "Gaia The Fierce Knight" to "Curse of Dragon"'],
    ['curse_of_dragon', 'nofuse', 'Gaia the Rejected Knight', 'heart_broken', 'Equip "Polymerization" to "Curse of Dragon"'],
  ]) add('sp_hidden', `h:${id}`, name, icon, `${desc}, with ${D.spirits.find(s => s.id === spirit).name} as your Duel Spirit`, have, 1, { hidden: true });
  P.fresh.add('h:thousand');
  const CATS = [['sp_spirits', 'Spirits', 'auto_awesome'], ['sp_groups', 'Groups', 'layers'], ['sp_feats', 'Feats', 'military_tech'], ['sp_finds', 'Discoveries', 'visibility'], ['sp_hidden', 'Hidden', 'help']];
  return { D, P, ACH, CATS, spirits, sigils, cut, open };
};
