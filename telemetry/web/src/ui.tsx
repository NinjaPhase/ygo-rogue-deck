import { createEffect, createMemo, createSignal, For, onSettled, Show, type Component } from "solid-js";
import type { Element } from "solid-js";
import type { Build, Catalog, Sign } from "./api";
import type { ChartConfiguration } from "chart.js";
import { Chart } from "./chart";
import { entry, FEW, points, SIGNS, type Lift } from "./stats";

export const Icon: Component<{ name: string; class?: string; color?: string }> = props => (
  <span class={["ico", props.class]} style={{ color: props.color }} aria-hidden="true">{props.name}</span>
);

/** Buttons of one width, the chosen one told by colour alone. */
export const Segments: Component<{ label: string; items: { id: string; label: string }[]; at: string; onPick: (id: string) => void; width: string }> = props => (
  <div role="group" aria-label={props.label} class="flex h-8 shrink-0 border border-line">
    <For each={props.items} keyed={i => i.id}>
      {item => (
        <button
          type="button"
          aria-pressed={item().id === props.at ? "true" : "false"}
          onClick={() => props.onPick(item().id)}
          class={["cut border-l border-line px-2 first:border-l-0", props.width, item().id === props.at ? "bg-cy text-ink" : "text-dim hover:bg-raised hover:text-fg"]}
        >
          {item().label}
        </button>
      )}
    </For>
  </div>
);

export const Empty: Component<{ title: string; text?: string }> = props => (
  <div class="absolute inset-x-0 top-[38%] px-6 text-center text-dim">
    {/* Another message is another element: its words don't slide. */}
    <Show when={props.title} keyed>{t => <p class="text-base text-fg">{t}</p>}</Show>
    <p class="mx-auto mt-1 max-w-md">{props.text}</p>
  </div>
);

/** Better or worse than zero (the middle), with its 95% range. */
export const LiftMark: Component<{ lift: Lift; few: boolean }> = props => {
  // 40 points each way.
  const x = (v: number) => 50 + Math.max(-1, Math.min(1, v / 0.4)) * 50;
  const color = () => (props.few ? "var(--color-few)" : props.lift.at < 0 ? "var(--color-worse)" : "var(--color-better)");
  return (
    <span class="grid grid-cols-[1fr_3.2rem] items-center gap-2">
      <span class="relative block h-4" title={Number.isFinite(props.lift.at) ? `${points(props.lift.at)} points, likely between ${points(props.lift.lo)} and ${points(props.lift.hi)}` : "Not enough to tell"}>
        <span class="absolute inset-y-0 left-1/2 w-px bg-line" />
        <Show when={Number.isFinite(props.lift.at)}>
          <span class="absolute top-[7px] h-0.5 opacity-60" style={{ left: `${x(props.lift.lo)}%`, width: `${x(props.lift.hi) - x(props.lift.lo)}%`, background: color() }} />
          <span class="absolute top-[3px] -ml-[5px] size-2.5 rounded-full ring-2 ring-panel" style={{ left: `${x(props.lift.at)}%`, background: color() }} />
        </Show>
      </span>
      <span class="text-right font-mono text-[15px]">{points(props.lift.at)}</span>
    </span>
  );
};

export interface Column<T> {
  id: string;
  label: string;
  /** What the header says when pointed at. */
  hint?: string;
  /** Percent of the table. */
  width: number;
  left?: boolean;
  num?: boolean;
  cell: (row: T) => Element;
  sort: (row: T) => number | string;
  /** Rows with too few Duels come last, whichever way it is sorted. */
  sure?: boolean;
}
export interface Sort { id: string; up: boolean }

const compare = (a: number | string, b: number | string) =>
  typeof a === "string" ? a.localeCompare(String(b)) : (Number.isNaN(a) ? -Infinity : a) - (Number.isNaN(b as number) ? -Infinity : (b as number));

export function Table<T>(props: {
  columns: Column<T>[]; rows: T[]; id: (row: T) => string; few?: (row: T) => boolean;
  selected?: string; onSelect: (id: string) => void; sort: Sort; onSort: (s: Sort) => void;
}) {
  const sorted = createMemo(() => {
    const col = props.columns.find(c => c.id === props.sort.id) ?? props.columns[0], way = props.sort.up ? 1 : -1;
    return [...props.rows].sort((a, b) => {
      const last = col.sure && props.few ? Number(props.few(a)) - Number(props.few(b)) : 0;
      return last || way * compare(col.sort(a), col.sort(b));
    });
  });
  const move = (e: KeyboardEvent) => {
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!by) return;
    e.preventDefault();
    const rows = sorted(), i = rows.findIndex(r => props.id(r) === props.selected);
    const next = rows[Math.max(0, Math.min(rows.length - 1, i + by))];
    if (!next) return;
    props.onSelect(props.id(next));
    (e.currentTarget as HTMLElement).querySelectorAll("tr")[rows.indexOf(next)]?.scrollIntoView({ block: "nearest" });
  };
  return (
    <table class="w-full min-w-[600px] table-fixed border-collapse">
      <colgroup><For each={props.columns} keyed={c => c.id}>{c => <col style={{ width: `${c().width}%` }} />}</For></colgroup>
      <thead>
        <tr>
          <For each={props.columns} keyed={c => c.id}>
            {c => {
              const on = () => props.sort.id === c().id;
              return (
                <th aria-sort={on() ? (props.sort.up ? "ascending" : "descending") : undefined} class="sticky top-0 z-10 bg-panel p-0 font-normal shadow-[0_1px_var(--color-line)]">
                  <button
                    type="button"
                    title={c().hint}
                    onClick={() => props.onSort({ id: c().id, up: on() ? !props.sort.up : !!c().left })}
                    class={["flex h-9 w-full items-center pr-1 pl-1.5 text-xs hover:text-fg", c().left ? "justify-start" : "justify-end", on() ? "text-cy" : "text-dim"]}
                  >
                    <span class="cut">{c().label}</span>
                    <span class={["w-3 shrink-0 text-right text-[9px]", { invisible: !on() }]} aria-hidden="true">{props.sort.up ? "▲" : "▼"}</span>
                  </button>
                </th>
              );
            }}
          </For>
        </tr>
      </thead>
      <tbody tabindex={0} onKeyDown={move} aria-label="Rows: up and down to choose">
        <For each={sorted()} keyed={props.id}>
          {row => {
            const on = () => props.id(row()) === props.selected;
            return (
              <tr
                aria-selected={on() ? "true" : "false"}
                onClick={() => props.onSelect(props.id(row()))}
                class={["cursor-pointer border-b border-hair", on() ? "bg-raised shadow-[inset_3px_0_var(--color-cy)]" : "hover:bg-hair", { "text-faint": !!props.few?.(row()) }]}
              >
                <For each={props.columns} keyed={c => c.id}>
                  {c => <td class={["cut h-[34px] pr-4 pl-1.5", c().left ? "text-left" : "text-right", { "font-mono text-[15px]": !!c().num }]}>{c().cell(row())}</td>}
                </For>
              </tr>
            );
          }}
        </For>
      </tbody>
    </table>
  );
}

/** A chart in a box of a fixed size, whatever is in it. */
export const Plot: Component<{ config: ChartConfiguration; label: string; class: string; onPick?: (index: number, dataset: number) => void }> = props => {
  let canvas!: HTMLCanvasElement;
  const [ready, setReady] = createSignal(false);
  onSettled(() => { setReady(true); });
  let chart: Chart | undefined;
  createEffect(
    () => (ready() ? props.config : undefined),
    config => {
      if (!config) return;
      const options = { ...config.options, onClick: (_: unknown, hit: { index: number; datasetIndex: number }[]) => hit[0] && props.onPick?.(hit[0].index, hit[0].datasetIndex) };
      if (chart) {
        chart.data = config.data;
        chart.options = options as never;
        chart.update("none");
      } else {
        chart = new Chart(canvas, { ...config, options } as ChartConfiguration);
      }
    },
  );
  onSettled(() => () => chart?.destroy());
  return <div class={["relative", props.class]}><canvas ref={el => { canvas = el; }} role="img" aria-label={props.label} /></div>;
};

// ---- what the details panel is made of

export const Section: Component<{ title: string; children: Element }> = props => (
  <section class="mt-5"><h3 class="mb-2 font-head text-xs text-cy">{props.title}</h3>{props.children}</section>
);

export const Facts: Component<{ rows: [string, Element][] }> = props => (
  <dl>
    <For each={props.rows} keyed={r => r[0]}>
      {r => <div class="flex min-h-[27px] items-center justify-between gap-3 border-b border-hair py-0.5"><dt class="shrink-0 text-dim">{r()[0]}</dt><dd class="min-w-0 text-right font-mono text-[15px] leading-5">{r()[1]}</dd></div>}
    </For>
  </dl>
);

/** Amounts side by side, the longest the full width. */
export const Bars: Component<{ rows: { name: string; n: number; text: string; note?: string }[]; none: string }> = props => {
  const most = () => Math.max(1, ...props.rows.map(r => r.n));
  return (
    <Show when={props.rows.length} fallback={<p class="text-dim">{props.none}</p>}>
      <ul class="space-y-2.5">
        <For each={props.rows} keyed={r => r.name}>
          {r => (
            <li>
              <div class="flex justify-between gap-3"><span class="cut">{r().name}</span><span class="shrink-0 font-mono text-[15px]">{r().text}</span></div>
              <div class="mt-1 h-2 bg-hair"><div class="h-full rounded-r-[4px] bg-better" style={{ width: `${(100 * r().n) / most()}%` }} /></div>
              <Show when={r().note}><p class="mt-1 text-[13px] text-dim">{r().note}</p></Show>
            </li>
          )}
        </For>
      </ul>
    </Show>
  );
};

export const signBars = (signs: Partial<Record<Sign, number>>, of: number, notes = false) =>
  (Object.keys(SIGNS) as Sign[]).map(s => ({ name: SIGNS[s].name, n: signs[s] ?? 0, text: `${signs[s] ?? 0} of ${of}`, note: notes ? SIGNS[s].text : undefined }));

export const GroupTag: Component<{ catalog: Catalog; mode: string; id: string; rank?: number }> = props => {
  const g = () => entry(props.catalog, props.mode, "groups", props.id);
  return (
    <span class="mr-1.5 mb-1.5 inline-flex h-6 items-center gap-1 border border-line pr-2 pl-1 text-[13px]">
      <Icon name={g().glyph ?? "stacks"} class="text-[16px]!" color={g().color} />{g().name}<Show when={props.rank}>{r => <span class="font-mono text-dim">{"I".repeat(r())}</span>}</Show>
    </span>
  );
};

const HEX = "0,-30 26,-15 26,15 0,30 -26,15 -26,-15";
/** A Spirit's sigils in their slots, as the game draws them: a triangle to a
 *  hexagon, a line between two that share an active group. */
export const Circuit: Component<{ catalog: Catalog; mode: string; build: Build; character: string | null }> = props => {
  const slots = () => Math.max(3, Math.min(6, props.build.slots ?? 3));
  const at = (i: number): [number, number] => {
    const a = -Math.PI / 2 + ((2 * Math.PI * i) / slots()) + (slots() === 4 ? Math.PI / 4 : 0);
    return [170 + Math.cos(a) * 118, (slots() === 3 ? 160 : 138) + Math.sin(a) * (slots() === 3 ? 110 : 88)];
  };
  const nodes = createMemo(() => Array.from({ length: slots() }, (_, i) => {
    const id = props.build.sigils[i], e = id ? entry(props.catalog, props.mode, "sigils", id) : undefined;
    return { i, e, xy: at(i), color: e?.groups?.map(g => entry(props.catalog, props.mode, "groups", g)).find(g => g.color)?.color };
  }));
  const links = createMemo(() => nodes().flatMap((a, i) => nodes().slice(i + 1).flatMap(b => {
    const shared = (props.build.groups ?? []).filter(([g]) => a.e?.groups?.includes(g) && b.e?.groups?.includes(g));
    return shared.map(([g], k) => ({ key: `${a.i}-${b.i}-${g}`, a: a.xy, b: b.xy, off: (k - (shared.length - 1) / 2) * 5, color: entry(props.catalog, props.mode, "groups", g).color }));
  })));
  return (
    <svg viewBox="0 0 340 290" class="block h-[290px] w-full" role="img" aria-label={`Sigils in slots: ${nodes().map(n => n.e?.name ?? "empty").join(", ")}`}>
      <polygon points={nodes().map(n => n.xy.join()).join(" ")} fill="rgba(25,240,255,.03)" stroke="var(--color-line)" />
      <For each={links()} keyed={l => l.key}>{l => <line x1={l().a[0] + l().off} y1={l().a[1] + l().off} x2={l().b[0] + l().off} y2={l().b[1] + l().off} stroke={l().color} stroke-width="2.5" opacity=".75" />}</For>
      <text x="170" y={slots() === 3 ? 172 : 142} text-anchor="middle" fill="var(--color-fg)" font-size="14">{props.character ? entry(props.catalog, props.mode, "characters", props.character).name : ""}</text>
      <For each={nodes()} keyed={n => n.i}>
        {n => (
          <g transform={`translate(${n().xy[0]} ${n().xy[1]})`}>
            <polygon points={HEX} fill="var(--color-raised)" stroke={n().e ? (n().color ?? "var(--color-cy)") : "var(--color-line)"} stroke-width="1.5" stroke-dasharray={n().e ? "none" : "4 4"} />
            <text y="7" text-anchor="middle" font-size="20" fill={n().color ?? "var(--color-dim)"} style={{ "font-family": "Symbols", "font-feature-settings": '"liga"' }}>{n().e ? "diamond" : ""}</text>
            <text y="46" text-anchor="middle" font-size="12" fill={n().e ? "var(--color-fg)" : "var(--color-faint)"} stroke="var(--color-panel)" stroke-width="4" paint-order="stroke">{n().e?.name ?? "Empty"}</text>
          </g>
        )}
      </For>
    </svg>
  );
};

export { FEW };
