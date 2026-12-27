import { createContext, createEffect, createMemo, createSignal } from "solid-js";
import { useSearchParams } from "@solidjs/router";
import { get, live, Refused, token, type Catalog, type LiveDuel, type Report, type Slowdowns } from "./api";

export const FILTERS = ["mode", "since", "character", "version", "challenge", "who"] as const;
export type FilterName = (typeof FILTERS)[number];

/** Midnight, `days` ago, as the server compares it. */
const ago = (days: string) => new Date(Date.now() - Number(days) * 86_400_000).toISOString().slice(0, 10);

/** The filters (in the address), and the numbers for them. What is shown
 *  stays until all of the next has come. */
export function createDashboard(wantsSlow: () => boolean, wantsLive: () => boolean) {
  const [search, setSearch] = useSearchParams();
  const one = (name: string) => {
    const v = search[name];
    return (Array.isArray(v) ? v[0] : v) ?? "";
  };
  const mode = () => one("mode") || "spirit";
  const query = createMemo(() => {
    const q = new URLSearchParams({ mode: mode() });
    for (const f of FILTERS) if (f !== "mode" && one(f)) q.set(f, f === "since" ? ago(one(f)) : one(f));
    return q.toString();
  });

  const [report, setReport] = createSignal<Report>();
  const [catalog, setCatalog] = createSignal<Catalog>({});
  const [loading, setLoading] = createSignal(true);
  const [failed, setFailed] = createSignal("");
  const [locked, setLocked] = createSignal(token.get() ? "" : "ask");
  let names: Promise<Catalog> | undefined;
  const [asked, ask] = createSignal(0);
  // The Performance page's own numbers: every log is read for them, so only
  // when they are looked at.
  const [slow, setSlow] = createSignal<Slowdowns>();

  createEffect(
    () => ({ q: query(), again: asked(), locked: locked() }),
    ({ q, locked }) => {
      if (locked) return;
      const stop = new AbortController();
      (async () => {
        setLoading(true);
        try {
          const [r, c] = await Promise.all([
            get<Report>(`/v1/analytics?${q}`, stop.signal),
            (names ??= get<Catalog>("/v1/catalog")),
          ]);
          setCatalog(() => c);
          setReport(() => r);
          setFailed("");
        } catch (e) {
          names = undefined;
          if (stop.signal.aborted) return;
          if (e instanceof Refused) setLocked(e.message);
          else setFailed(e instanceof Error ? e.message : String(e));
        }
        if (!stop.signal.aborted) setLoading(false);
      })();
      return () => stop.abort();
    },
  );

  createEffect(
    () => (wantsSlow() && !locked() ? { q: query(), again: asked() } : undefined),
    want => {
      if (!want) return;
      const stop = new AbortController();
      get<Slowdowns>(`/v1/slowdowns?${want.q}&duels=200`, stop.signal).then(
        s => { setSlow(() => s); },
        e => { if (!stop.signal.aborted) setFailed(e instanceof Error ? e.message : String(e)); },
      );
      return () => stop.abort();
    },
  );

  // The Live page's: they come by themselves, while it is open.
  const [playing, setPlaying] = createSignal<LiveDuel[]>();
  const [there, setThere] = createSignal(false);
  createEffect(
    () => wantsLive() && !locked(),
    want => {
      if (want) return live(l => { setPlaying(() => l); }, setThere, setLocked);
    },
  );

  return {
    slow, playing, there,
    one, mode, query, report, catalog, loading, failed, locked,
    set: (name: string, value: string) => setSearch({ [name]: value || undefined }, { replace: true }),
    /** Another mode: its characters, versions and levels aren't this one's. */
    setMode: (m: string) => setSearch({ mode: m === "spirit" ? undefined : m, character: undefined, version: undefined, challenge: undefined }, { replace: true }),
    /** A page's address, with the filters as they are. */
    link: (path: string) => {
      const q = new URLSearchParams();
      for (const f of FILTERS) if (one(f)) q.set(f, one(f));
      return q.size ? `${path}?${q}` : path;
    },
    refresh: () => ask(n => n + 1),
    unlock: (t: string) => { token.set(t); setLocked(""); },
    forget: () => { token.forget(); setLocked("ask"); },
  };
}

export type Dashboard = ReturnType<typeof createDashboard>;
export const DashboardContext = createContext<Dashboard>();
