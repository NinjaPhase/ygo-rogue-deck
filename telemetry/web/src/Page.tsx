import { createEffect, createMemo, createSignal, For, Show, useContext, type Component } from "solid-js";
import type { Element } from "solid-js";
import { Title } from "@solidjs/meta";
import type { Catalog, LiveDuel, Report, Slowdowns } from "./api";
import { DashboardContext } from "./state";
import { Empty, Icon, Segments, Table, type Column, type Sort } from "./ui";

/** What a page's functions are given. */
export interface Data { r: Report; c: Catalog; mode: string; slow?: Slowdowns; live?: LiveDuel[]; /** Still hearing from the server. */ there?: boolean }
export interface Kpi { label: string; value: string; sub: string; bad?: boolean }
export interface Tab<T = any> {
  id: string;
  /** Some are named by the mode. */
  label: string | ((mode: string) => string);
  kpis: (d: Data) => [Kpi, Kpi, Kpi, Kpi];
  rows: (d: Data) => T[];
  id_of: (row: T) => string;
  /** What Find looks in. */
  words?: (row: T, d: Data) => string;
  few?: (row: T) => boolean;
  columns: (d: Data) => Column<T>[];
  sort: Sort;
  /** Above the table (or, with `alone`, in its place). */
  chart?: (d: Data, rows: T[], pick: (id: string) => void, selected: () => string) => Element;
  alone?: boolean;
  note: string;
  empty: [string, string];
  detail: (row: T, d: Data) => Element;
}
export interface PageDef { path: string; icon: string; label: (mode: string) => string; tabs: Tab[]; /** Needs the slowdowns too. */ slow?: boolean; /** Needs the Duels being played. */ live?: boolean }

const BLANK: Kpi = { label: "\u00a0", value: "–", sub: "\u00a0" };

/** Every page: four numbers, a panel of tabs, and the details of what is
 *  chosen in it. The boxes are the same on all of them, and always there. */
export const Page: Component<{ def: PageDef }> = props => {
  const dash = useContext(DashboardContext);
  const tab = createMemo(() => props.def.tabs.find(t => t.id === dash.one("tab")) ?? props.def.tabs[0]);
  const data = createMemo<Data | undefined>(() => {
    const r = dash.report(), slow = dash.slow(), live = props.def.live ? dash.playing() : undefined;
    return r && (!props.def.slow || slow) && (!props.def.live || live) ? { r, c: dash.catalog(), mode: r.mode, slow, live, there: dash.there() } : undefined;
  });
  const [find, setFind] = createSignal("");
  // Each tab keeps how it is sorted and what is chosen in it.
  const [sorts, setSorts] = createSignal<Record<string, Sort>>({});
  const [chosen, setChosen] = createSignal<Record<string, string>>({});
  const sort = () => sorts()[tab().id] ?? tab().sort;
  const choose = (id: string) => setChosen(c => ({ ...c, [tab().id]: id }));

  const rows = createMemo(() => {
    const d = data(), t = tab(), words = find().trim().toLowerCase();
    if (!d) return [];
    return t.rows(d).filter(r => !words || (t.words?.(r, d) ?? t.id_of(r)).toLowerCase().includes(words));
  });
  const columns = createMemo(() => (data() ? tab().columns(data()!) : []));
  /** The chosen row, else the one the table starts with. */
  const row = createMemo(() => {
    const t = tab(), all = rows(), id = chosen()[t.id];
    const found = all.find(r => t.id_of(r) === id);
    if (found || !all.length) return found;
    const col = columns().find(c => c.id === sort().id) ?? columns()[0], way = sort().up ? 1 : -1;
    const key = (r: unknown) => col.sort(r);
    return all.reduce((best, r) => {
      const low = col.sure && t.few ? Number(t.few(r)) - Number(t.few(best)) : 0;
      const a = key(r), b = key(best);
      const less = typeof a === "string" ? a.localeCompare(String(b)) : (Number.isNaN(a) ? -Infinity : a) - (Number.isNaN(b as number) ? -Infinity : (b as number));
      return (low || way * less) < 0 ? r : best;
    });
  });
  const selected = () => (row() === undefined ? "" : tab().id_of(row()));

  let panel: HTMLElement | undefined;
  createEffect(selected, () => { if (panel) panel.scrollTop = 0; });

  return (
    <main
      aria-busy={dash.loading() ? "true" : "false"}
      class={["col-start-2 row-start-3 grid min-h-0 grid-cols-[minmax(0,1fr)_372px] grid-rows-[88px_minmax(0,1fr)] gap-3.5 px-5 pb-5 transition-opacity max-lg:col-start-1 max-lg:row-start-4 max-lg:grid-cols-1 max-lg:grid-rows-[190px_560px_560px]", { "opacity-50": dash.loading() && !!data() }]}
    >
      <Title>{`${props.def.label(dash.mode())} · YGO dashboard`}</Title>
      <section aria-label="Key numbers" class="col-span-full grid grid-cols-4 gap-3.5 max-lg:grid-cols-2">
        <For each={data() ? tab().kpis(data()!) : [BLANK, BLANK, BLANK, BLANK]} keyed={false}>
          {k => (
            <div class="box overflow-hidden px-4 py-2.5">
              <p class="cut text-[13px] leading-[18px] text-dim">{k().label}</p>
              <p class={["cut text-[21px] leading-[30px]", { "text-bad": !!k().bad }]}>{k().value}</p>
              <p class="cut text-xs leading-[18px] text-faint">{k().sub}</p>
            </div>
          )}
        </For>
      </section>

      <section class="box grid grid-cols-[minmax(0,1fr)] grid-rows-[52px_minmax(0,1fr)_48px]" aria-label={props.def.label(dash.mode())}>
        <div class="flex items-center justify-between gap-3 border-b border-line px-3 max-lg:overflow-x-auto">
          <Segments label="Views" width="w-[148px]" items={props.def.tabs.map(t => ({ id: t.id, label: typeof t.label === "string" ? t.label : t.label(dash.mode()) }))} at={tab().id} onPick={id => dash.set("tab", id === props.def.tabs[0].id ? "" : id)} />
          <label class={["flex h-8 max-w-48 min-w-32 flex-1 items-center gap-1.5 border border-line bg-ink px-2 focus-within:border-cy", { invisible: !!tab().alone }]}>
            <Icon name="filter_list" class="text-dim" />
            <input type="search" placeholder="Find" aria-label="Find a row" value={find()} onInput={e => setFind(e.currentTarget.value)} class="w-full min-w-0 bg-transparent outline-none placeholder:text-faint" />
          </label>
        </div>
        <div class="scrolls relative min-h-0">
          <Show when={data() && rows().length} fallback={<Empty title={!data() ? (dash.failed() ? "Couldn't load" : "Loading") : find() ? "Nothing by that name" : tab().empty[0]} text={!data() ? dash.failed() : find() ? "Clear Find to see every row." : tab().empty[1]} />}>
            {/* The chart stays while its numbers change; another tab's is another. */}
            <Show when={tab()} keyed>{t => <>{t.chart?.(data()!, rows(), choose, selected)}</>}</Show>
            <Show when={!tab().alone}>
              <Table columns={columns()} rows={rows()} id={r => tab().id_of(r)} few={tab().few} selected={selected()} onSelect={choose} sort={sort()} onSort={s => setSorts(x => ({ ...x, [tab().id]: s }))} />
            </Show>
          </Show>
        </div>
        <div class="flex items-center border-t border-line px-3.5" title={tab().note}><p class="line-clamp-2 text-xs leading-4 text-faint">{tab().note}</p></div>
      </section>

      <aside ref={el => { panel = el; }} aria-label="Details" class="box scrolls py-4 pr-2 pl-4.5">
        <Show when={row()} keyed>{r => <>{tab().detail(r, data()!)}</>}</Show>
      </aside>
    </main>
  );
};
