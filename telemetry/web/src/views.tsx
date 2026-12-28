// The pages, each as data: its tabs, their numbers, columns and details.
import { For, Show } from "solid-js";
import type { ChartConfiguration } from "chart.js";
import type { Build, Card, Character, Duel, Early, Ending, Group, Hotspot, Killer, LiveDuel, Opponent, Pair, Piece, Report, Round, Run, Tally } from "./api";
import { COLORS } from "./chart";
import type { Data, Kpi, PageDef, Tab } from "./Page";
import { apart, day, dec, entry, FEW, lift, none, num, pct, plural, points, rate, SIGNS, UNFAIR, won, type Lift } from "./stats";
import { Bars, Circuit, Facts, GroupTag, Icon, LiftMark, Plot, Section, signBars, type Column } from "./ui";

const FEW_NOTE = `Fewer than ${FEW}: greyed and sorted last, as chance alone could explain it. Lines show the likely range (95%).`;
const LIFT = "Points of win rate above or below the average Duel of the same rounds";

const name = (d: Data, kind: "sigils" | "groups" | "buffs" | "characters", id: string) => entry(d.c, d.mode, kind, id).name;
const who = (d: Data, id: string | null) => (id ? name(d, "characters", id) : "–");
const few = (t: Tally) => t.n < FEW;
const kpi = (label: string, value: string, sub: string, bad = false): Kpi => ({ label, value, sub, bad });
const best = <T,>(rows: T[], by: (r: T) => number, ok: (r: T) => boolean): T | undefined =>
  rows.filter(r => ok(r) && Number.isFinite(by(r))).sort((a, b) => by(b) - by(a))[0];
/** The best (or worst) of a list, for a number at the top. */
const top = <T,>(label: string, rows: T[], of: (r: T) => Lift, ok: (r: T) => boolean, title: (r: T) => string, worst = false): Kpi => {
  const r = best(rows, x => (worst ? -1 : 1) * of(x).at, ok);
  // The only one there is isn't both the best and the worst.
  if (worst && rows.filter(ok).length === 1) return kpi(label, "–", "Only one to go by yet");
  return r ? kpi(label, title(r), `${points(of(r).at)} points`) : kpi(label, "–", `None with ${FEW} Duels yet`);
};

// ---- columns that several pages have
const text = <T,>(id: string, label: string, width: number, get: (r: T) => string, hint?: string): Column<T> => ({ id, label, width, left: true, hint, cell: get, sort: get });
const count = <T,>(id: string, label: string, width: number, get: (r: T) => number, hint?: string): Column<T> => ({ id, label, width, num: true, hint, cell: r => num(get(r)), sort: get });
const share = <T,>(id: string, label: string, width: number, get: (r: T) => number, hint?: string, sure = true): Column<T> => ({ id, label, width, num: true, hint, sure, cell: r => pct(get(r)), sort: get });
const mark = <T,>(id: string, label: string, width: number, get: (r: T) => Lift, hint?: string): Column<T> => ({
  id, label, width, hint, sure: true, sort: r => get(r).at, cell: r => <LiftMark lift={get(r)} few={get(r).n < FEW} />,
});

const Head = (props: { title: string; sub: string; text?: string }) => (
  <>
    <h2 class="cut font-head text-[17px] leading-6" title={props.title}>{props.title}</h2>
    <p class="cut h-5 text-dim">{props.sub}</p>
    <Show when={props.text}><p class="mt-3">{props.text}</p></Show>
  </>
);
const Groups = (props: { d: Data; ids: string[] }) => (
  <Show when={props.ids.length}><div class="mt-3 -mb-1.5"><For each={props.ids}>{g => <GroupTag catalog={props.d.c} mode={props.d.mode} id={g} />}</For></div></Show>
);
const LogLink = (props: { id: string }) => (
  <a href={props.id ? `/duel/${props.id}` : undefined} rel="external" target="_blank" class="mt-5 flex h-9 items-center justify-center gap-2 border border-line bg-raised hover:border-cy">
    <Icon name="visibility" />{props.id ? "Open this Duel's log" : "This Duel's log isn't here"}
  </a>
);
/** What a mode calls them: Rogue Mode has relics, Spirit Mode sigils. */
const called = (mode: string) => (mode === "rogue" ? "Relic" : "Sigil");
const kindOf = (kind: string, mode: string) => (kind === "sigil" ? called(mode) : kind[0].toUpperCase() + kind.slice(1));
const record = (t: Tally) => `${num(t.won)} of ${num(t.n)}`;

const BuildOf = (props: { d: Data; build: Build; character: string | null; title: string }) => (
  <Section title={props.title}>
    <Show when={props.d.mode === "spirit"} fallback={
      <p>{props.build.sigils.length ? props.build.sigils.map(s => name(props.d, "sigils", s)).join(", ") : "No relics recorded."}</p>
    }>
      <Circuit catalog={props.d.c} mode={props.d.mode} build={props.build} character={props.character} />
      <div class="mt-1"><For each={props.build.groups ?? []}>{g => <GroupTag catalog={props.d.c} mode={props.d.mode} id={g[0]} rank={g[1]} />}</For></div>
      <Facts rows={[
        ["Spares", props.build.spares?.map(s => name(props.d, "sigils", s)).join(", ") || "None"],
        ["Buffs", props.build.buffs?.map(s => name(props.d, "buffs", s)).join(", ") || "None"],
      ]} />
    </Show>
  </Section>
);

// ---- Overview
const runKpis = ({ r }: Data): [Kpi, Kpi, Kpi, Kpi] => {
  const t = r.totals, ended = t.won + t.lost + t.abandoned;
  return [
    kpi("Runs completed", pct(rate(t.won, ended)), ended ? `${num(t.won)} of ${num(ended)} that ended` : "No run has ended yet"),
    kpi("Runs given up", pct(rate(t.abandoned, ended)), `${num(t.abandoned)} deleted, ${num(t.open)} still going`),
    kpi("Duels won", pct(won(t.duels)), `${record(t.duels)}, ${plural(t.players, "player")}`),
    kpi("Losses that look unfair", pct(rate(t.unfair, t.losses)), `${num(t.unfair)} of ${num(t.losses)} losses`, t.losses >= FEW && t.unfair / t.losses > 0.5),
  ];
};
const labels = (rounds: Round[]) => rounds.map(x => `Duel ${x.round + 1}`);
const roundChart = (rounds: Round[], runs: boolean): ChartConfiguration<"bar"> => {
  const bar = (label: string, color: string, data: number[]) => ({ label, data, backgroundColor: color, borderColor: COLORS.panel, borderWidth: { top: 2, right: 0, bottom: 0, left: 0 }, maxBarThickness: 46 });
  return {
    type: "bar",
    data: {
      labels: labels(rounds),
      datasets: runs
        ? [bar("Runs that got past it", COLORS.better, rounds.map(x => x.cleared)), bar("Ended here", COLORS.worse, rounds.map(x => x.lost)), bar("Given up here", COLORS.gone, rounds.map(x => x.abandoned))]
        : [bar("Duels won", COLORS.better, rounds.map(x => x.duels.won)), bar("Duels lost", COLORS.worse, rounds.map(x => x.duels.n - x.duels.won))],
    },
    options: { interaction: { mode: "index", intersect: false }, scales: { x: { stacked: true, grid: { display: false } }, y: { stacked: true, beginAtZero: true, ticks: { precision: 0 }, border: { display: false } } } },
  };
};
const rounds: Tab<Round> = {
  id: "rounds", label: "By round", kpis: runKpis,
  rows: d => d.r.rounds, id_of: r => String(r.round), few: r => few(r.duels),
  words: r => `Duel ${r.round + 1}`,
  chart: (d, rows, pick) => {
    const sorted = [...rows].sort((a, b) => a.round - b.round);
    return <Plot class="mx-3 mt-3 h-[250px]" label="Runs at each Duel: got past it, ended there, or given up" config={roundChart(sorted, d.r.totals.runs > 0) as ChartConfiguration} onPick={i => pick(String(sorted[i].round))} />;
  },
  columns: () => [
    { id: "round", label: "Duel", width: 13, left: true, cell: r => `Duel ${r.round + 1}`, sort: r => r.round },
    count("reached", "Runs here", 16, r => r.reached), count("lost", "Ended", 12, r => r.lost), count("gone", "Given up", 14, r => r.abandoned),
    share("won", "Duels won", 16, r => won(r.duels), undefined, false), count("lp0", "LP before", 15, r => r.lp[0], "On average"), count("lp1", "LP after", 14, r => r.lp[1], "On average"),
  ],
  sort: { id: "round", up: true },
  note: "Duels 3, 6 and 9 are Shadow Duels. Runs are counted from the first build that records them; before that the chart shows Duels.",
  empty: ["No Duels here yet", "Play a run with a build that sends its logs, or change the filters."],
  detail: (r, d) => {
    const lost = d.r.endings.filter(e => e.round === r.round), by = (f: (e: Ending) => string) => {
      const m = new Map<string, number>();
      for (const e of lost) m.set(f(e), (m.get(f(e)) ?? 0) + 1);
      return [...m].sort((a, b) => b[1] - a[1]).slice(0, 5).map(([name, n]) => ({ name, n, text: num(n) }));
    };
    return (
      <>
        <Head title={`Duel ${r.round + 1}`} sub={`${record(r.duels)} Duels won`} />
        <Section title="Who ends it here"><Bars none="No losses here." rows={by(e => e.opponent)} /></Section>
        <Section title="With what"><Bars none="No final blows recorded." rows={by(e => e.blow?.card ?? (e.reason === "LifePoints" ? "Unknown" : e.reason))} /></Section>
        <Section title="Life points">
          <Facts rows={[["Before", num(r.lp[0])], ["After", num(r.lp[1])], ["Lost in it", num(r.lp[0] - r.lp[1])]]} />
        </Section>
      </>
    );
  },
};
const killers: Tab<Killer> = {
  id: "ends", label: "What ends runs", kpis: runKpis,
  rows: d => d.r.killers, id_of: k => k.card,
  columns: () => [text("card", "Card", 52, k => k.card), count("ended", "Final blows", 22, k => k.ended), count("damage", "Damage done", 26, k => k.damage)],
  sort: { id: "ended", up: false },
  note: "Damage to the player, by the attacking monster or the card whose effect it was.",
  empty: ["Nothing has done any damage", "Lost Duels show here by what dealt the damage."],
  detail: (k, d) => (
    <>
      <Head title={k.card} sub={`${plural(k.ended, "final blow")}, ${num(k.damage)} damage`} />
      <Section title="Who plays it"><Bars none="Not among anyone's five worst." rows={d.r.opponents.flatMap(o => o.killers.filter(x => x[0] === k.card).map(x => ({ name: o.name, n: x[1], text: num(x[1]) }))).sort((a, b) => b.n - a.n).slice(0, 6)} /></Section>
      <Section title="Signs in every loss"><Bars none="" rows={signBars(d.r.totals.signs, d.r.totals.losses, true)} /></Section>
    </>
  ),
};
const early: Tab<Early> = {
  id: "completes", label: "What wins runs", kpis: runKpis,
  rows: d => d.r.early, id_of: e => `${e.kind}:${e.id}`, few: e => few(e.with),
  words: (e, d) => name(d, `${e.kind}s`, e.id),
  columns: d => [
    text("name", "In force by Duel 4", 28, e => name(d, `${e.kind}s`, e.id)), text("kind", "What", 12, e => kindOf(e.kind, d.mode)),
    count("n", "Runs", 10, e => e.with.n), share("with", "Completed", 15, e => won(e.with), "Runs that had it by Duel 4"), share("without", "Without", 13, e => won(e.without), "Runs that didn't"),
    mark("lift", "Difference", 22, e => apart(e.with, e.without)),
  ],
  sort: { id: "lift", up: false },
  note: `Only runs that got to Duel 4, by what they had as it began: a long run owns more of everything, so its last build would prove nothing. ${FEW_NOTE}`,
  empty: ["No finished run has got to Duel 4", "This compares finished runs by what they had in force as Duel 4 began."],
  detail: (e, d) => {
    const x = entry(d.c, d.mode, `${e.kind}s`, e.id);
    return (
      <>
        <Head title={x.name} sub={`${kindOf(e.kind, d.mode)}, in ${plural(e.with.n, "run")} by Duel 4`} text={x.text} />
        <Groups d={d} ids={x.groups ?? []} />
        <Section title="Runs completed"><Facts rows={[["With it", `${pct(won(e.with))} (${record(e.with)})`], ["Without it", `${pct(won(e.without))} (${record(e.without)})`]]} /></Section>
      </>
    );
  },
};

// ---- Runs
const OUTCOME = { won: "Completed", lost: "Lost", abandoned: "Given up", open: "Going" };
const runs: Tab<Run> = {
  id: "all", label: "All runs", kpis: runKpis,
  rows: d => d.r.runs, id_of: r => r.run_id, words: (r, d) => `${who(d, r.character)} ${r.player} ${OUTCOME[r.outcome]}`,
  columns: d => [
    { id: "at", label: "Last played", width: 19, left: true, cell: r => day(r.updated_at), sort: r => r.updated_at },
    text("who", d.mode === "spirit" ? "Duel Spirit" : "Duelist", 23, r => who(d, r.character)), text("outcome", "Outcome", 17, r => OUTCOME[r.outcome]),
    { id: "cleared", label: "Won", width: 11, num: true, cell: r => `${r.cleared}/${r.rounds}`, sort: r => r.cleared }, count("lp", "LP", 11, r => r.lp), text("player", "Player", 19, r => r.player),
  ],
  sort: { id: "at", up: false },
  note: "The last 300. A run is sent after each of its Duels, and as its save is deleted.",
  empty: ["No runs recorded yet", "Runs are sent by builds from this update on. Older logs still count on the other pages."],
  detail: (r, d) => (
    <>
      <Head title={who(d, r.character)} sub={`${OUTCOME[r.outcome]}, ${r.cleared} of ${r.rounds} won`} text={r.partial ? "Its first Duels were before runs were recorded." : undefined} />
      <BuildOf d={d} build={r.build} character={r.character} title={r.outcome === "open" ? "Build now" : "Build at the end"} />
      <Section title="Its Duels">
        <Show when={r.duels.length} fallback={<p class="text-dim">None yet.</p>}>
          <ul>
            <For each={r.duels}>
              {s => (
                <li class="flex h-7 items-center gap-2 border-b border-hair">
                  <span class="w-4 shrink-0 font-mono text-dim">{s.round + 1}</span>
                  <a href={s.duel_id ? `/duel/${s.duel_id}` : undefined} rel="external" target="_blank" class={["cut min-w-0 flex-1", { "underline-offset-2 hover:underline": !!s.duel_id }]}>{s.opponent}</a>
                  <span class="w-24 shrink-0 text-right font-mono text-dim">{num(s.lp[0])}→{num(s.lp[1])}</span>
                  <span class={["w-9 shrink-0 text-right", s.won ? "text-dim" : "text-bad"]}>{s.won ? "Won" : "Lost"}</span>
                </li>
              )}
            </For>
          </ul>
        </Show>
      </Section>
      <Section title="Run"><Facts rows={[["Started", day(r.started_at)], ["Version", r.version], ["Coins", num(r.coins)]]} /></Section>
    </>
  ),
};

// ---- Spirits, or duelists
const characters: Tab<Character> = {
  id: "all", label: "All", few: c => few(c.duels),
  kpis: d => [
    runKpis(d)[0],
    kpi("Played", num(d.r.characters.length), d.mode === "spirit" ? "Duel Spirits" : "duelists"),
    top("Wins the most", d.r.characters, c => lift(c.duels), c => !few(c.duels), c => who(d, c.id)),
    top("Wins the least", d.r.characters, c => lift(c.duels), c => !few(c.duels), c => who(d, c.id), true),
  ],
  rows: d => d.r.characters, id_of: c => c.id, words: (c, d) => who(d, c.id),
  columns: d => [
    text("name", d.mode === "spirit" ? "Duel Spirit" : "Duelist", 22, c => who(d, c.id)), count("runs", "Runs", 10, c => c.runs), share("done", "Completed", 15, c => rate(c.won, c.won + c.lost + c.abandoned)),
    { id: "cleared", label: "Duels a run", width: 15, num: true, hint: "Won by a run that ended, on average", cell: c => dec(c.cleared), sort: c => c.cleared }, count("duels", "Duels", 10, c => c.duels.n), mark("lift", "Against average", 28, c => lift(c.duels), LIFT),
  ],
  sort: { id: "lift", up: false }, note: FEW_NOTE,
  empty: ["Nobody to compare yet", "Duels say who they were played as from this update on."],
  detail: (c, d) => {
    const mine = d.r.runs.filter(r => r.character === c.id && r.outcome === "won");
    return (
      <>
        <Head title={who(d, c.id)} sub={`${plural(c.runs, "run")}, ${plural(c.duels.n, "Duel")}`} text={entry(d.c, d.mode, "characters", c.id).text} />
        <Section title="Runs"><Facts rows={[["Completed", num(c.won)], ["Lost", num(c.lost)], ["Given up", num(c.abandoned)], ["Duels won in a run", dec(c.cleared)]]} /></Section>
        <Section title="Duels"><Facts rows={[["Won", `${pct(won(c.duels))} (${record(c.duels)})`], ["Expected of its rounds", pct(rate(c.duels.exp, c.duels.n))]]} /></Section>
        <Show when={mine[0]}>{r => <BuildOf d={d} build={r().build} character={c.id} title="Its latest completed build" />}</Show>
      </>
    );
  },
};

// ---- Groups
const SPIRIT_ONLY: [string, string] = ["No groups in these Duels", "Groups are Spirit Mode's: choose Spirit above. They are recorded from this update on."];
const groupKpis = (d: Data): [Kpi, Kpi, Kpi, Kpi] => {
  const ok = (g: Group) => !few(g.any);
  const three = d.r.groups.reduce((n, g) => n + g.ranks[2].n, 0);
  return [
    top("Best group", d.r.groups, g => lift(g.any), ok, g => name(d, "groups", g.id)), top("Worst group", d.r.groups, g => lift(g.any), ok, g => name(d, "groups", g.id), true),
    top("Best pair", d.r.pairs, p => lift(p.duels), p => !few(p.duels), p => `${name(d, "groups", p.a)} + ${name(d, "groups", p.b)}`),
    kpi("Reached Rank III", num(three), "Duels with a group at it"),
  ];
};
const groupCell = (d: Data, id: string) => <><Icon name={entry(d.c, d.mode, "groups", id).glyph ?? "stacks"} class="mr-2 align-[-4px] text-[18px]!" color={entry(d.c, d.mode, "groups", id).color} />{name(d, "groups", id)}</>;
const groups: Tab<Group> = {
  id: "groups", label: "Groups and Ranks", kpis: groupKpis, few: g => few(g.any),
  rows: d => d.r.groups, id_of: g => g.id, words: (g, d) => name(d, "groups", g.id),
  columns: d => [
    { id: "name", label: "Group", width: 23, left: true, cell: g => groupCell(d, g.id), sort: g => name(d, "groups", g.id) }, count("n", "Duels", 12, g => g.any.n, "With it active"),
    ...[0, 1, 2].map(i => share<Group>(`r${i}`, `Rank ${"I".repeat(i + 1)}`, 13, g => won(g.ranks[i]), `Duels won with it at Rank ${"I".repeat(i + 1)}`)),
    mark("lift", "Against average", 26, g => lift(g.any), LIFT),
  ],
  sort: { id: "lift", up: false }, note: FEW_NOTE, empty: SPIRIT_ONLY,
  detail: (g, d) => {
    const x = entry(d.c, d.mode, "groups", g.id);
    const with_ = d.r.pairs.filter(p => p.a === g.id || p.b === g.id).sort((a, b) => b.duels.n - a.duels.n).slice(0, 6);
    const members = Object.entries(d.c[d.mode]?.sigils ?? {}).filter(([, s]) => s.groups?.includes(g.id));
    return (
      <>
        <Head title={x.name} sub={`Active in ${plural(g.any.n, "Duel")}`} />
        <For each={x.ranks ?? []}>
          {(t, i) => (
            <Section title={`Rank ${"I".repeat(i() + 1)}`}>
              <p>{t}</p>
              <Facts rows={[["Duels won", `${pct(won(g.ranks[i()]))} (${record(g.ranks[i()])})`], ["Against average", points(lift(g.ranks[i()]).at)]]} />
            </Section>
          )}
        </For>
        <Section title="Played with"><Bars none="Always alone." rows={with_.map(p => ({ name: name(d, "groups", p.a === g.id ? p.b : p.a), n: p.duels.n, text: `${num(p.duels.n)}, ${pct(won(p.duels))} won` }))} /></Section>
        <Section title="Its sigils"><Facts rows={members.map(([id, s]) => [s.name, plural(d.r.sigils.find(p => p.id === id)?.active.n ?? 0, "Duel")])} /></Section>
      </>
    );
  },
};
const pairs: Tab<Pair> = {
  id: "pairs", label: "Pairs of groups", kpis: groupKpis, few: p => few(p.duels),
  rows: d => d.r.pairs, id_of: p => `${p.a}+${p.b}`, words: (p, d) => `${name(d, "groups", p.a)} ${name(d, "groups", p.b)}`,
  columns: d => [
    { id: "a", label: "Group", width: 25, left: true, cell: p => groupCell(d, p.a), sort: p => name(d, "groups", p.a) }, { id: "b", label: "With", width: 25, left: true, cell: p => groupCell(d, p.b), sort: p => name(d, "groups", p.b) },
    count("n", "Duels", 10, p => p.duels.n), share("won", "Won", 11, p => won(p.duels)), mark("lift", "Against average", 29, p => lift(p.duels), LIFT),
  ],
  sort: { id: "lift", up: false }, note: `Both active in the same Duel, whatever their Ranks. ${FEW_NOTE}`, empty: SPIRIT_ONLY,
  detail: (p, d) => {
    const alone = (id: string) => d.r.groups.find(g => g.id === id)?.any ?? none;
    const both = Object.values(d.c[d.mode]?.sigils ?? {}).filter(s => s.groups?.includes(p.a) && s.groups.includes(p.b));
    return (
      <>
        <Head title={`${name(d, "groups", p.a)} + ${name(d, "groups", p.b)}`} sub={`Together in ${plural(p.duels.n, "Duel")}`} />
        <Section title="Points against average"><Facts rows={[["Together", points(lift(p.duels).at)], [`Every ${name(d, "groups", p.a)} Duel`, points(lift(alone(p.a)).at)], [`Every ${name(d, "groups", p.b)} Duel`, points(lift(alone(p.b)).at)]]} /></Section>
        <Section title="Sigils in both"><p class={{ "text-dim": !both.length }}>{both.map(s => s.name).join(", ") || "None: they are joined only by slots."}</p></Section>
      </>
    );
  },
};

// ---- Sigils and buffs
const pieceTab = (kind: "sigils" | "buffs"): Tab<Piece> => ({
  id: kind, label: kind === "sigils" ? m => `${called(m)}s` : "Buffs", few: p => few(p.active),
  kpis: d => {
    const list = d.r[kind], ok = (p: Piece) => !few(p.active), title = (p: Piece) => name(d, kind, p.id);
    const passed = best(list, p => -rate(p.taken, p.offered), p => p.offered >= FEW);
    const one = kind === "sigils" ? called(d.mode).toLowerCase() : "buff";
    return [
      top(`Best ${one}`, list, p => lift(p.active), ok, title), top(`Worst ${one}`, list, p => lift(p.active), ok, title, true),
      passed ? kpi("Least wanted", title(passed), `Taken ${num(passed.taken)} of ${num(passed.offered)} times`) : kpi("Least wanted", "–", `None offered ${FEW} times yet`),
      kpi(`${kind === "sigils" ? `${called(d.mode)}s` : "Buffs"} seen`, num(list.length), `of ${num(Object.keys(d.c[d.mode]?.[kind] ?? {}).length)} in the game`),
    ];
  },
  rows: d => d.r[kind], id_of: p => p.id, words: (p, d) => `${name(d, kind, p.id)} ${entry(d.c, d.mode, kind, p.id).groups?.map(g => name(d, "groups", g)).join(" ") ?? ""}`,
  columns: d => [
    text("name", kind === "sigils" ? called(d.mode) : "Buff", 26, p => name(d, kind, p.id)), count("offered", "Offered", 13, p => p.offered), share("taken", "Taken", 10, p => rate(p.taken, p.offered), "Of the times it was offered", false),
    count("n", "Duels", 10, p => p.active.n, "With it in force"), share("won", "Won", 11, p => won(p.active)), mark("lift", "Against average", 30, p => lift(p.active), LIFT),
  ],
  sort: { id: "lift", up: false },
  note: kind === "sigils" ? `In Spirit Mode only the sigils in slots count. ${FEW_NOTE}` : FEW_NOTE,
  empty: [kind === "sigils" ? "No relics or sigils in these Duels" : "No buffs in these Duels", kind === "buffs" ? "Buffs are Spirit Mode's, after a won Shadow Duel." : "They are recorded from this update on."],
  detail: (p, d) => {
    const x = entry(d.c, d.mode, kind, p.id);
    return (
      <>
        <Head title={x.name} sub={x.spirit ? `${who(d, x.spirit)}'s own` : kind === "sigils" ? called(d.mode) : "Any Spirit's buff"} text={x.text} />
        <Groups d={d} ids={x.groups ?? []} />
        <Section title="In force"><Facts rows={[["Duels won", `${pct(won(p.active))} (${record(p.active)})`], ["Expected of those rounds", pct(rate(p.active.exp, p.active.n))]]} /></Section>
        <Show when={kind === "sigils" && d.mode === "spirit"}>
          <Section title="Slot or spare">
            <p class="mb-1 text-dim">Owned both ways, so a fairer test than having it or not.</p>
            <Facts rows={[["In a slot, against average", points(lift(p.active).at)], ["As a spare, against average", points(lift(p.spare).at)], ["Duels as a spare", num(p.spare.n)]]} />
          </Section>
        </Show>
        <Section title="Finished runs offered it">
          <Facts rows={[["Took it, completed", `${pct(won(p.took))} (${record(p.took)})`], ["Passed, completed", `${pct(won(p.passed))} (${record(p.passed)})`], ["Offered", num(p.offered)], ["Taken", num(p.taken)]]} />
        </Section>
      </>
    );
  },
});

// ---- Cards
const drawn = (c: Card) => apart(c.opening, c.rest);
const cards: Tab<Card> = {
  id: "all", label: "All cards", few: c => few(c.opening) || few(c.rest),
  kpis: d => {
    const ok = (c: Card) => !few(c.opening) && !few(c.rest), stuck = best(d.r.cards, c => rate(c.stuck, c.seen), c => c.seen >= FEW);
    return [
      top("Best to open with", d.r.cards, drawn, ok, c => c.name), top("Worst to open with", d.r.cards, drawn, ok, c => c.name, true),
      stuck ? kpi("Most often stuck", stuck.name, `In hand at the end ${pct(rate(stuck.stuck, stuck.seen))} of the time`) : kpi("Most often stuck", "–", `None drawn in ${FEW} Duels yet`),
      kpi("Cards played", num(d.r.cards.length), "different names in Decks"),
    ];
  },
  rows: d => d.r.cards, id_of: c => c.name,
  columns: () => [
    text("name", "Card", 27, c => c.name), count("n", "Duels", 11, c => c.opening.n + c.rest.n, "With it in the Deck"), share("open", "Opened", 12, c => won(c.opening), "Won with it in the opening hand"), share("rest", "Not", 9, c => won(c.rest), "Won without it in the opening hand"),
    share("stuck", "Stuck", 11, c => rate(c.stuck, c.seen), "Still in hand at the end, of the Duels it was drawn in", false), mark("lift", "Opening with it", 30, drawn, "Points of win rate more than when it wasn't in the opening hand"),
  ],
  sort: { id: "lift", up: false },
  note: `The shuffle decides who opens with a card, so this compares the same Decks fairly. ${FEW_NOTE}`,
  empty: ["No Decks here yet", "Change the filters, or play a Duel."],
  detail: c => (
    <>
      <Head title={c.name} sub={`In the Deck for ${plural(c.opening.n + c.rest.n, "Duel")}`} />
      <Section title="Duels won"><Facts rows={[["In the opening hand", `${pct(won(c.opening))} (${record(c.opening)})`], ["Not in it", `${pct(won(c.rest))} (${record(c.rest)})`]]} /></Section>
      <Section title="In the Duels it was drawn"><Facts rows={[["Drawn", num(c.seen)], ["Played", `${num(c.played)} (${pct(rate(c.played, c.seen))})`], ["In hand at the end", `${num(c.stuck)} (${pct(rate(c.stuck, c.seen))})`], ["Damage it did", num(c.damage)], ["Damage a Duel played", num(rate(c.damage, c.played))]]} /></Section>
    </>
  ),
};

// ---- Opponents
const against = (o: Opponent): Lift => { const l = lift(o.duels); return { at: -l.at, lo: -l.hi, hi: -l.lo, n: l.n }; };
const lost = (o: Opponent) => o.duels.n - o.duels.won;
const oppKpis = (d: Data): [Kpi, Kpi, Kpi, Kpi] => {
  const ok = (o: Opponent) => !few(o.duels), t = d.r.totals;
  const unfair = best(d.r.opponents, o => rate(o.unfair, lost(o)), o => ok(o) && lost(o) >= 5);
  return [
    top("Hardest", d.r.opponents, against, ok, o => o.name), top("Easiest", d.r.opponents, against, ok, o => o.name, true),
    unfair ? kpi("Least fair", unfair.name, `${num(unfair.unfair)} of ${num(lost(unfair))} losses look unfair`) : kpi("Least fair", "–", `None with ${FEW} Duels and 5 losses yet`),
    kpi("Going first", `${points(won(t.first) - won(t.second))} points`, `Won ${pct(won(t.first))} first, ${pct(won(t.second))} second`),
  ];
};
const oppDetail = (o: Opponent) => (
  <>
    <Head title={o.name} sub={`${plural(o.duels.n, "Duel")}, ${num(lost(o))} lost to them`} />
    <Section title="Is it fair?">
      <Bars none="" rows={signBars(o.signs, lost(o))} />
      <p class="mt-3 text-dim">{UNFAIR}</p>
    </Section>
    <Section title="The coin"><Facts rows={[["Won going first", `${pct(won(o.first))} (${record(o.first)})`], ["Won going second", `${pct(won(o.second))} (${record(o.second)})`]]} /></Section>
    <Section title="What does the damage"><Bars none="None yet." rows={o.killers.map(([card, n]) => ({ name: card, n, text: num(n) }))} /></Section>
    <Section title="A Duel against them"><Facts rows={[["Turns", dec(o.turns)], ["LP they take", num(o.taken)], ["Met as a Shadow Duel", num(o.shadow)], ...Object.entries(o.rounds).map(([r, t]): [string, string] => [`Won at Duel ${Number(r) + 1}`, record(t)])]} /></Section>
  </>
);
const OPP_EMPTY: [string, string] = ["No opponents here yet", "Change the filters, or play a Duel."];
const opponents: Tab<Opponent> = {
  id: "all", label: "All opponents", kpis: oppKpis, few: o => few(o.duels),
  rows: d => d.r.opponents, id_of: o => o.name,
  columns: () => [
    text("name", "Opponent", 25, o => o.name), count("n", "Duels", 11, o => o.duels.n), share("lost", "Beat you", 13, o => rate(lost(o), o.duels.n), "Duels the player lost"),
    count("lp", "LP taken", 13, o => o.taken, "On average, won or lost"), share("unfair", "Unfair", 11, o => rate(o.unfair, lost(o)), "Of the losses"), mark("lift", "Harder than average", 27, against, "Points of win rate lost against the average Duel of the same rounds"),
  ],
  sort: { id: "lift", up: false }, note: FEW_NOTE, empty: OPP_EMPTY, detail: oppDetail,
};
const fairness: Tab<Opponent> = {
  id: "fair", label: "Fair or unfair", kpis: oppKpis, few: o => few(o.duels), alone: true,
  rows: d => d.r.opponents.filter(o => lost(o) > 0), id_of: o => o.name, columns: opponents.columns, sort: opponents.sort,
  chart: (_, rows, pick, selected) => {
    const sets = [rows.filter(o => !few(o.duels)), rows.filter(o => few(o.duels))];
    const set = (label: string, list: Opponent[], color: string, hollow: boolean) => ({
      label, data: list.map(o => ({ x: against(o).at * 100, y: 100 * rate(o.unfair, lost(o)), name: o.name })), backgroundColor: hollow ? COLORS.panel : color,
      borderColor: list.map(o => (o.name === selected() ? COLORS.fg : color)), borderWidth: list.map(o => (o.name === selected() ? 3 : 2)), pointRadius: 6, pointHoverRadius: 8, pointHitRadius: 14,
    });
    const config = (): ChartConfiguration<"scatter"> => ({
      type: "scatter",
      data: { datasets: [set(`${FEW} Duels or more`, sets[0], COLORS.better, false), set("Fewer: not sure yet", sets[1], COLORS.few, true)] },
      options: {
        layout: { padding: 12 },
        scales: {
          x: { suggestedMin: -30, suggestedMax: 30, title: { display: true, text: "Easier   ←   points against the average Duel   →   Harder" }, grid: { color: c => (c.tick?.value === 0 ? COLORS.dim : COLORS.hair) } },
          y: { min: 0, max: 100, title: { display: true, text: "Losses that look unfair, %" }, grid: { color: c => (c.tick?.value === 50 ? COLORS.dim : COLORS.hair) }, ticks: { stepSize: 25 } },
        },
        plugins: { tooltip: { callbacks: { label: c => { const p = c.raw as { name: string; x: number; y: number }; return `${p.name}: ${Math.round(p.y)}% unfair, ${p.x > 0 ? "+" : ""}${Math.round(p.x)} points`; } } } },
      },
    });
    return (
      <div class="relative h-full min-h-[320px]">
        <Plot class="absolute! inset-2" label="Opponents by how hard and how unfair they are" config={config() as ChartConfiguration} onPick={(i, set) => pick(sets[set][i].name)} />
        <p class="pointer-events-none absolute top-14 right-8 text-dim">Hard and unfair: fix first</p>
        <p class="pointer-events-none absolute right-8 bottom-20 text-dim">Hard but fair</p>
      </div>
    );
  },
  note: `Only opponents that have beaten someone. ${UNFAIR} All opponents has the same as a table.`,
  empty: ["Nobody has lost yet", "Opponents show here once they have won a Duel."], detail: oppDetail,
};

// ---- Duels
const at = <T extends { started_at: string }>(): Column<T> => ({ id: "at", label: "Played", width: 19, left: true, cell: r => day(r.started_at), sort: r => r.started_at });
const roundCol = <T extends { round: number | null }>(): Column<T> => ({ id: "round", label: "Duel", width: 9, num: true, cell: r => (r.round === null ? "–" : String(r.round + 1)), sort: r => r.round ?? -1 });
const duelKpis = ({ r: { totals: t } }: Data): [Kpi, Kpi, Kpi, Kpi] => [
  kpi("Duels", num(t.duels.n), plural(t.players, "player")), kpi("Won", pct(won(t.duels)), record(t.duels)),
  kpi("Turns a Duel", dec(t.turns), "both players' turns"), kpi("Minutes a Duel", dec(t.minutes), "from start to end"),
];
const result = (r: Duel) => (r.won === null ? "Unfinished" : r.won ? "Won" : r.reason === "LifePoints" ? "Lost" : `Lost: ${r.reason}`);
const signsOf = (r: { signs: Duel["signs"] }) => r.signs.map(s => SIGNS[s].name).join(", ");
const duels: Tab<Duel> = {
  id: "all", label: "All Duels", kpis: duelKpis,
  rows: d => d.r.duels, id_of: r => r.duel_id, words: (r, d) => `${r.opponent} ${who(d, r.character)} ${r.player} ${result(r)}`,
  columns: d => [at(), text("opponent", "Opponent", 22, r => r.opponent), text("who", "Played as", 17, r => who(d, r.character)), roundCol(), text("result", "Result", 12, result), count("turns", "Turns", 10, r => r.turns), count("lp", "LP left", 11, r => r.lp[1])],
  sort: { id: "at", up: false }, note: "The last 300.", empty: ["No Duels here yet", "Change the filters, or play a Duel."],
  detail: (r, d) => (
    <>
      <Head title={r.opponent} sub={`${result(r)}, ${plural(r.turns, "turn")}, went ${r.first ? "first" : "second"}`} />
      <Section title="Life points"><Facts rows={[["Player", `${num(r.lp[0])} → ${num(r.lp[1])}`], ["Opponent", `${num(r.opponent_lp[0])} → ${num(r.opponent_lp[1])}`]]} /></Section>
      <Show when={r.signs.length}><Section title={r.unfair ? "Looks unfair" : "Signs"}><ul class="space-y-2"><For each={r.signs}>{s => <li>{SIGNS[s].name}<p class="text-[13px] text-dim">{SIGNS[s].text}</p></li>}</For></ul></Section></Show>
      <BuildOf d={d} build={r.build} character={r.character} title="Build" />
      <LogLink id={r.duel_id} />
    </>
  ),
};
const losses: Tab<Ending> = {
  id: "lost", label: "Losses", kpis: runKpis,
  rows: d => d.r.endings, id_of: r => r.duel_id, words: (r, d) => `${r.opponent} ${who(d, r.character)} ${r.blow?.card ?? ""} ${signsOf(r)}`,
  columns: () => [at(), text("opponent", "Lost to", 22, r => r.opponent), roundCol(), count("lp", "LP before", 14, r => r.lp), text("blow", "Final blow", 20, r => r.blow?.card ?? r.reason), text("signs", "Signs", 16, signsOf)],
  sort: { id: "at", up: false }, note: `The last 300. ${UNFAIR}`, empty: ["No losses here", "Every Duel these filters pick was won."],
  detail: (r, d) => (
    <>
      <Head title={r.opponent} sub={`Lost on turn ${r.turns}, played as ${who(d, r.character)}`} />
      <Section title="Final blow"><Facts rows={[["By", r.blow?.card ?? "–"], ["Damage", r.blow ? num(r.blow.damage) : "–"], ["From", r.blow ? (r.blow.battle ? "Battle" : "An effect") : r.reason], ["LP as it began", num(r.lp)]]} /></Section>
      <Section title={r.unfair ? "Looks unfair" : "Looks fair"}>
        <Show when={r.signs.length} fallback={<p class="text-dim">No signs of an unfair loss.</p>}><ul class="space-y-2"><For each={r.signs}>{s => <li>{SIGNS[s].name}<p class="text-[13px] text-dim">{SIGNS[s].text}</p></li>}</For></ul></Show>
      </Section>
      <LogLink id={r.duel_id} />
    </>
  ),
};

// ---- Live
const STATE = { playing: "Playing", away: "Away", over: "Over" };
/** Its own mode's names: the list has every mode's Duels. */
const player = (d: Data, r: LiveDuel) => (r.character ? entry(d.c, r.mode, "characters", r.character).name : r.player);
const clock = (unix: number) => new Date(unix * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
const live: Tab<LiveDuel> = {
  id: "all", label: "Being played",
  kpis: d => {
    const all = d.live ?? [], n = (s: LiveDuel["state"]) => all.filter(r => r.state === s).length;
    return [
      kpi("Being played", num(n("playing")), "right now"), kpi("Away", num(n("away")), "quit, asleep or offline"),
      kpi("Just over", num(n("over")), "in the last minute"), kpi("Connection", d.there ? "Live" : "Lost", d.there ? "new plays show by themselves" : "trying again", !d.there),
    ];
  },
  rows: d => d.live ?? [], id_of: r => r.duel_id, words: (r, d) => `${r.opponent} ${player(d, r)} ${r.player} ${r.mode} ${r.action}`,
  columns: d => [
    text("state", "State", 10, r => STATE[r.state]), text("who", "Played as", 16, r => player(d, r)), text("opponent", "Opponent", 18, r => r.opponent),
    count("turn", "Turn", 8, r => r.turn), count("lp", "LP", 9, r => r.lp[r.seat]), count("their", "Theirs", 9, r => r.lp[1 - r.seat]), text("action", "Last play", 30, r => r.action),
  ],
  sort: { id: "state", up: false },
  note: "Every mode's Duels, whatever the filters say. One left alone for 10 minutes goes to Duels, as unfinished.",
  empty: ["Nobody is playing", "A Duel shows here as soon as it begins, from builds that send as they play."],
  detail: (r, d) => (
    <>
      <Head title={r.opponent} sub={`${STATE[r.state]}, turn ${r.turn}, played as ${player(d, r)}`} />
      <a href={`/duel/${r.duel_id}`} rel="external" target="_blank" class="mt-5 flex h-9 items-center justify-center gap-2 border border-line bg-raised hover:border-cy">
        <Icon name="visibility" />Watch this Duel
      </a>
      <Section title="Life points"><Facts rows={[["Player", num(r.lp[r.seat])], ["Opponent", num(r.lp[1 - r.seat])]]} /></Section>
      <Section title="Last play"><p class="line-clamp-3 h-[60px] leading-5">{r.action || "–"}</p><p class="text-dim">{clock(r.played_at)}</p></Section>
      <Section title="Duel"><Facts rows={[["Mode", r.mode], ["Round", r.round === null ? "–" : `${r.round + 1}${r.shadow ? ", Shadow Duel" : ""}`], ["Began", day(r.started_at)], ["Player", r.player], ["Version", r.version]]} /></Section>
    </>
  ),
};

// ---- Performance
const KINDS: Record<string, string> = { think: "AI thinking", apply: "Engine", log: "Writing the log", stall: "Screen frozen", wall: "Slow step" };
const secs = (ms: number) => `${(ms / 1000).toFixed(1)} s`;
const slow: Tab<Hotspot> = {
  id: "all", label: "Slowdowns",
  kpis: ({ slow: s }) => [
    kpi("Duels looked at", num(s?.duels ?? 0), `${num(s?.steps ?? 0)} steps`), kpi("Steps timed", pct(rate(s?.timed_steps ?? 0, s?.steps ?? 0)), "the rest are older logs"),
    kpi("Kinds of slowdown", num(s?.hotspots.length ?? 0), "alike ones counted together"), kpi("Longest", s?.hotspots.length ? secs(Math.max(...s.hotspots.map(h => h.max_ms))) : "–", "one step"),
  ],
  rows: d => d.slow?.hotspots ?? [], id_of: h => `${h.kind}:${h.what}`,
  columns: () => [
    text("what", "Where", 42, h => h.what), text("kind", "What", 18, h => KINDS[h.kind] ?? h.kind), count("n", "Times", 10, h => h.count),
    { id: "mid", label: "Usual", width: 10, num: true, cell: h => secs(h.median_ms), sort: h => h.median_ms }, { id: "max", label: "Longest", width: 10, num: true, cell: h => secs(h.max_ms), sort: h => h.max_ms }, { id: "all", label: "In all", width: 10, num: true, cell: h => secs(h.total_ms), sort: h => h.total_ms },
  ],
  sort: { id: "all", up: false }, note: "Where the game held things up, not the player thinking. In the newest 200 Duels; of the filters, only Mode and Since apply here.",
  empty: ["Nothing was slow", "No step in these Duels took too long."],
  detail: h => (
    <>
      <Head title={KINDS[h.kind] ?? h.kind} sub={`${plural(h.count, "time")} in ${plural(h.duels, "Duel")}`} text={h.what} />
      <Section title="Time"><Facts rows={[["Usual", secs(h.median_ms)], ["Longest", secs(h.max_ms)], ["In all", secs(h.total_ms)]]} /></Section>
      <Section title="Seen"><Facts rows={[["First", h.first_hour ?? "–"], ["Last", h.last_hour ?? "–"]]} /><p class="mt-2 break-words text-dim">{h.app_versions.join(", ")}</p></Section>
    </>
  ),
};

export const PAGES: PageDef[] = [
  { path: "/", icon: "home", label: () => "Overview", tabs: [rounds, killers, early] },
  { path: "/live", icon: "visibility", label: () => "Live", tabs: [live], live: true },
  { path: "/runs", icon: "flag", label: () => "Runs", tabs: [runs] },
  { path: "/spirits", icon: "auto_awesome", label: m => (m === "spirit" ? "Duel Spirits" : "Duelists"), tabs: [characters] },
  { path: "/groups", icon: "stacks", label: () => "Groups", tabs: [groups, pairs] },
  { path: "/sigils", icon: "diamond", label: m => `${called(m)}s`, tabs: [pieceTab("sigils"), pieceTab("buffs")] },
  { path: "/cards", icon: "style", label: () => "Cards", tabs: [cards] },
  { path: "/opponents", icon: "swords", label: () => "Opponents", tabs: [opponents, fairness] },
  { path: "/duels", icon: "sports_esports", label: () => "Duels", tabs: [duels, losses] },
  { path: "/performance", icon: "timer", label: () => "Performance", tabs: [slow], slow: true },
];
export type { Report };
