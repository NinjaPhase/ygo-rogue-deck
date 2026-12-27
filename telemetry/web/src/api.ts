// What the server answers (telemetry/src/analytics.rs, facts.rs, build.rs).

export interface Tally { n: number; won: number; exp: number }
export type Sign = "no_time" | "burst" | "outclassed" | "few_plays" | "worn_down";
export type Signs = Partial<Record<Sign, number>>;
export interface Build { slots?: number; sigils: string[]; spares?: string[]; buffs?: string[]; groups?: [string, number][] }
export interface Blow { card: string; damage: number; battle: boolean }

export interface Totals {
  runs: number; won: number; lost: number; abandoned: number; open: number; players: number;
  duels: Tally; first: Tally; second: Tally; turns: number; minutes: number;
  losses: number; unfair: number; signs: Signs; reasons: Record<string, number>;
}
export interface Round { round: number; reached: number; cleared: number; lost: number; abandoned: number; duels: Tally; lp: [number, number] }
export interface Ending {
  duel_id: string; run_id: string; started_at: string; character: string | null; opponent: string; round: number | null; shadow: boolean;
  turns: number; lp: number; reason: string; blow: Blow | null; signs: Sign[]; unfair: boolean;
}
export interface Killer { card: string; ended: number; damage: number }
export interface Character { id: string; runs: number; won: number; lost: number; abandoned: number; cleared: number; duels: Tally }
export interface Group { id: string; ranks: [Tally, Tally, Tally]; any: Tally }
export interface Pair { a: string; b: string; duels: Tally }
export interface Piece { id: string; offered: number; taken: number; active: Tally; spare: Tally; took: Tally; passed: Tally }
export interface Early { kind: "sigil" | "buff" | "group"; id: string; with: Tally; without: Tally }
export interface Card { name: string; opening: Tally; rest: Tally; seen: number; played: number; stuck: number; damage: number }
export interface Opponent {
  name: string; shadow: number; duels: Tally; first: Tally; second: Tally; turns: number; taken: number; unfair: number;
  signs: Signs; rounds: Record<string, Tally>; killers: [string, number][];
}
export interface RunStep { round: number; duel_id: string; opponent: string; shadow: boolean; won: boolean; turns: number; lp: [number, number]; build: Build }
export interface Run {
  run_id: string; player: string; started_at: string; updated_at: string; version: string; character: string | null; challenge: number;
  outcome: "open" | "won" | "lost" | "abandoned"; partial: boolean; cleared: number; rounds: number; lp: number; coins: number;
  build: Build; duels: RunStep[];
}
export interface Duel {
  duel_id: string; started_at: string; player: string; character: string | null; opponent: string; round: number | null; shadow: boolean;
  won: boolean | null; reason: string; turns: number; first: boolean; lp: [number, number]; opponent_lp: [number, number];
  unfair: boolean; signs: Sign[]; build: Build;
}
export interface Report {
  mode: string; options: { versions: string[]; characters: string[]; challenges: number[] };
  totals: Totals; rounds: Round[]; endings: Ending[]; killers: Killer[]; characters: Character[]; groups: Group[]; pairs: Pair[];
  sigils: Piece[]; buffs: Piece[]; early: Early[]; cards: Card[]; opponents: Opponent[]; runs: Run[]; duels: Duel[];
}

export interface Entry { name: string; text?: string; ranks?: string[]; color?: string; glyph?: string; groups?: string[]; spirit?: string; cursed?: boolean }
export type Kind = "sigils" | "groups" | "buffs" | "characters";
export type Catalog = Record<string, Record<Kind, Record<string, Entry>>>;

export interface Hotspot { what: string; kind: string; count: number; duels: number; max_ms: number; median_ms: number; total_ms: number; app_versions: string[]; first_hour: string | null; last_hour: string | null }
export interface Slowdowns { duels: number; steps: number; timed_steps: number; hotspots: Hotspot[] }

/** A Duel being played (telemetry/src/live.rs). */
export interface LiveDuel {
  duel_id: string; player: string; mode: string; character: string | null; opponent: string; round: number | null; shadow: boolean; version: string;
  started_at: string; seat: number; turn: number; lp: [number, number]; action: string; played_at: number; state: "playing" | "away" | "over";
}

/** The duel viewer uses the same key. */
const KEY = "ygoReadToken";
export const token = {
  get: () => localStorage.getItem(KEY) ?? "",
  set: (t: string) => localStorage.setItem(KEY, t),
  forget: () => localStorage.removeItem(KEY),
};

export class Refused extends Error {}

/** The Duels being played, told as they change, for as long as it is asked
 *  for. `on`: whether the server is there. */
export function live(tell: (duels: LiveDuel[]) => void, on: (yes: boolean) => void, refused: (why: string) => void): () => void {
  let ws: WebSocket | undefined, again: ReturnType<typeof setTimeout> | undefined, stopped = false;
  const open = () => {
    ws = new WebSocket(`${location.origin.replace(/^http/, "ws")}/v1/live`);
    ws.onopen = () => ws!.send(JSON.stringify({ token: token.get() }));
    ws.onmessage = e => { on(true); tell(JSON.parse(e.data).duels); };
    ws.onclose = e => {
      if (stopped) return;
      on(false);
      if (e.code === 4401) refused("That token was refused.");
      else again = setTimeout(open, 3000);
    };
  };
  open();
  return () => { stopped = true; clearTimeout(again); ws?.close(); };
}

export async function get<T>(path: string, signal?: AbortSignal): Promise<T> {
  const r = await fetch(path, { headers: { Authorization: `Bearer ${token.get()}` }, signal });
  if (r.status === 401 || r.status === 403) throw new Refused("That token was refused.");
  if (!r.ok) throw new Error(`The server answered ${r.status}: ${(await r.text()).slice(0, 200)}`);
  return r.json();
}
