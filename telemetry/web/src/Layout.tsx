import { createEffect, createMemo, For, Show, type Component } from "solid-js";
import type { Element } from "solid-js";
import { useLocation } from "@solidjs/router";
import { createDashboard, DashboardContext, type Dashboard } from "./state";
import { entry } from "./stats";
import { Icon, Segments } from "./ui";
import { PAGES } from "./views";

const MODES = [{ id: "spirit", label: "Spirit" }, { id: "rogue", label: "Rogue" }, { id: "story", label: "Story" }, { id: "free", label: "Free" }];
const NAV = "flex h-11 w-full items-center gap-3 border-l-3 px-[17px] text-left whitespace-nowrap max-lg:h-[51px] max-lg:w-auto";

const Pick: Component<{ label: string; at: string; any: string; options: [string, string][]; onPick: (v: string) => void; off?: boolean }> = props => (
  <label class="block min-w-0 flex-1 max-lg:w-[138px] max-lg:flex-none">
    <span class="block text-xs leading-4 text-dim">{props.label}</span>
    <select value={props.at} disabled={props.off} onChange={e => props.onPick(e.currentTarget.value)} class="h-8 w-full border border-line bg-panel px-1.5 disabled:cursor-default disabled:opacity-40">
      <option value="" selected={!props.at}>{props.any}</option>
      <For each={props.options} keyed={o => o[0]}>{o => <option value={o()[0]} selected={o()[0] === props.at}>{o()[1]}</option>}</For>
    </select>
  </label>
);

const Filters: Component<{ dash: Dashboard }> = props => {
  const options = () => props.dash.report()?.options;
  const pick = (name: string) => (v: string) => props.dash.set(name, v);
  // One in the address stays listed, even if no Duel has it.
  const kept = (list: string[] = [], at: string) => (at && !list.includes(at) ? [at, ...list] : list);
  return (
    <form aria-label="Filters" onSubmit={e => e.preventDefault()} class="col-start-2 row-start-2 flex items-end gap-3 px-5 pb-3 max-lg:col-start-1 max-lg:row-start-3 max-lg:flex-wrap">
      <Segments label="Mode" width="w-[74px]" items={MODES} at={props.dash.mode()} onPick={props.dash.setMode} />
      <Pick label="Since" any="The start" at={props.dash.one("since")} options={[["7", "Last 7 days"], ["30", "Last 30 days"], ["90", "Last 90 days"]]} onPick={pick("since")} />
      <Pick
        label={props.dash.mode() === "spirit" ? "Duel Spirit" : "Duelist"} any="All" at={props.dash.one("character")} onPick={pick("character")}
        options={kept(options()?.characters, props.dash.one("character")).map(id => [id, entry(props.dash.catalog(), props.dash.mode(), "characters", id).name])}
      />
      <Pick label="Version" any="All" at={props.dash.one("version")} options={kept(options()?.versions, props.dash.one("version")).map(v => [v, v])} onPick={pick("version")} />
      <Pick label="Challenge" any="All" off={props.dash.mode() !== "rogue"} at={props.dash.one("challenge")} options={kept(options()?.challenges.map(String), props.dash.one("challenge")).map(l => [l, `Level ${l}`])} onPick={pick("challenge")} />
      <Pick label="Played by" any="People" at={props.dash.one("who")} options={[["ai", "AI against AI"]]} onPick={pick("who")} />
    </form>
  );
};

const Login: Component<{ dash: Dashboard }> = props => {
  let box!: HTMLDialogElement, field!: HTMLInputElement;
  createEffect(() => props.dash.locked(), locked => {
    if (locked && !box.open) box.showModal();
    if (!locked && box.open) box.close();
  });
  return (
    <dialog ref={el => { box = el; }} onCancel={e => e.preventDefault()} class="m-auto w-96 border border-cy bg-panel p-6 text-fg backdrop:bg-ink/80">
      <form onSubmit={e => { e.preventDefault(); if (field.value.trim()) props.dash.unlock(field.value.trim()); field.value = ""; }}>
        <h2 class="font-head text-lg">Read token</h2>
        <p class="my-2.5 text-dim">The server's read token. It is kept in this browser only.</p>
        <input ref={el => { field = el; }} type="password" autocomplete="off" aria-label="Read token" class="h-9 w-full border border-line bg-ink px-2.5" />
        <p class="my-2 h-5 text-bad" role="alert">{props.dash.locked() === "ask" ? "" : props.dash.locked()}</p>
        <button class="h-9 w-32 border border-line bg-raised hover:border-cy">Open</button>
      </form>
    </dialog>
  );
};

export const Layout: Component<{ children?: Element }> = props => {
  const location = useLocation();
  const page = createMemo(() => PAGES.find(p => p.path === location.pathname) ?? PAGES[0]);
  const dash = createDashboard(() => !!page().slow, () => !!page().live);
  return (
    <DashboardContext value={dash}>
      <div class="grid h-full grid-cols-[212px_minmax(0,1fr)] grid-rows-[64px_60px_minmax(0,1fr)] max-lg:h-auto max-lg:grid-cols-[minmax(0,1fr)] max-lg:grid-rows-[52px_56px_auto_auto]">
        <nav aria-label="Pages" class="row-span-3 flex min-h-0 flex-col border-r border-line bg-panel max-lg:row-span-1 max-lg:flex-row max-lg:overflow-x-auto max-lg:overflow-y-hidden max-lg:[scrollbar-width:none] max-lg:border-r-0 max-lg:border-b">
          <p class="h-16 shrink-0 pl-5 font-head text-lg leading-16 text-cy max-lg:hidden">YGO <span class="text-fg">Dashboard</span></p>
          <div class="min-h-0 flex-1 overflow-y-auto max-lg:flex max-lg:overflow-visible">
            <For each={PAGES} keyed={p => p.path}>
              {p => (
                <a href={dash.link(p().path)} aria-current={page() === p() ? "page" : undefined} class={[NAV, page() === p() ? "border-cy bg-raised text-fg" : "border-transparent text-dim hover:bg-raised hover:text-fg"]}>
                  <Icon name={p().icon} class={page() === p() ? "text-cy" : ""} /><span>{p().label(dash.mode())}</span>
                </a>
              )}
            </For>
          </div>
          <div class="shrink-0 border-t border-line max-lg:hidden">
            <a href="/logs" rel="external" target="_blank" class={[NAV, "border-transparent text-dim hover:bg-raised hover:text-fg"]}><Icon name="science" /><span>AI rules</span></a>
            <button type="button" onClick={dash.forget} class={[NAV, "border-transparent text-dim hover:bg-raised hover:text-fg"]}><Icon name="lock" /><span>Forget token</span></button>
          </div>
        </nav>
        <header class="flex items-center justify-between px-5 max-lg:row-start-2">
          <h1 class="font-head text-[22px]">{page().label(dash.mode())}</h1>
          <button type="button" onClick={dash.refresh} disabled={dash.loading()} class="flex h-9 w-32 items-center justify-center gap-2 border border-line bg-raised hover:border-cy disabled:cursor-default">
            <Icon name="refresh" /><span class="w-16 text-left">{dash.loading() ? "Loading" : "Refresh"}</span>
          </button>
        </header>
        <Filters dash={dash} />
        {props.children}
      </div>
      <Login dash={dash} />
      <Show when={dash.failed() && dash.report()}>
        <p role="alert" class="fixed bottom-7 left-1/2 z-30 -translate-x-1/2 border border-bad bg-[#3a0f1a] px-4 py-2.5">{dash.failed()}</p>
      </Show>
    </DashboardContext>
  );
};
