import type { Entry, Catalog, Kind, Sign, Tally } from "./api";

/** Fewer than this and a rate says little: greyed, and sorted last. */
export const FEW = 30;

export const none: Tally = { n: 0, won: 0, exp: 0 };
export const rate = (a: number, b: number) => (b ? a / b : NaN);
export const won = (t: Tally) => rate(t.won, t.n);

/** The 95% range of a rate (Wilson's: sound for few Duels and near 0 or 1). */
export function range({ won, n }: Tally): [number, number] {
  if (!n) return [0, 1];
  const z = 1.96, p = won / n, d = 1 + (z * z) / n;
  const mid = (p + (z * z) / (2 * n)) / d, half = (z * Math.sqrt((p * (1 - p)) / n + (z * z) / (4 * n * n))) / d;
  return [Math.max(0, mid - half), Math.min(1, mid + half)];
}

export interface Lift { at: number; lo: number; hi: number; n: number }
/** How much more is won than the same rounds' average Duel. */
export function lift(t: Tally): Lift {
  const exp = rate(t.exp, t.n), [lo, hi] = range(t);
  return { at: won(t) - exp, lo: lo - exp, hi: hi - exp, n: t.n };
}
/** How much more is won with something than without it (Newcombe's range). */
export function apart(a: Tally, b: Tally): Lift {
  const pa = won(a), pb = won(b), [la, ha] = range(a), [lb, hb] = range(b);
  return { at: pa - pb, lo: pa - pb - Math.hypot(pa - la, hb - pb), hi: pa - pb + Math.hypot(ha - pa, pb - lb), n: Math.min(a.n, b.n) };
}

const int = new Intl.NumberFormat("en-GB");
export const num = (n: number) => (Number.isFinite(n) ? int.format(Math.round(n)) : "–");
export const dec = (n: number) => (Number.isFinite(n) && n ? n.toFixed(1) : "–");
export const pct = (r: number) => (Number.isFinite(r) ? `${Math.round(r * 100)}%` : "–");
export const points = (r: number) => {
  const n = Math.round(r * 100);
  return Number.isFinite(n) ? `${n > 0 ? "+" : n < 0 ? "−" : ""}${Math.abs(n)}` : "–";
};
export const day = (iso: string) => (iso ? new Date(iso).toLocaleString("en-GB", { day: "2-digit", month: "short", hour: "2-digit", minute: "2-digit" }) : "–");
export const plural = (n: number, one: string) => `${num(n)} ${one}${n === 1 ? "" : "s"}`;

export const SIGNS: Record<Sign, { name: string; text: string }> = {
  no_time: { name: "No time", text: "Lost within the player's first 3 turns." },
  burst: { name: "Burst", text: "From 4,000 LP or more to 0 in one turn." },
  outclassed: { name: "Outclassed", text: "The opponent's strongest monster beat all of the player's at the end of their last 2 turns." },
  few_plays: { name: "Few plays", text: "2 plays or fewer to choose from on their last turn." },
  worn_down: { name: "Worn down", text: "Began at 4,000 LP or less: earlier Duels did it, so it isn't counted as unfair." },
};
export const UNFAIR = "Unfair: No time, Burst, or both Outclassed and Few plays.";

export const entry = (c: Catalog, mode: string, kind: Kind, id: string): Entry =>
  c[mode]?.[kind]?.[id] ?? { name: id.replaceAll("_", " ").replace(/^./, x => x.toUpperCase()) };
