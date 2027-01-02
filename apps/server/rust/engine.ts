// Runs the areas written in Rust (crates/server, built by tools/build-server.sh).
import * as rust from "./server.js";
import module from "./server.wasm";

let state: "new" | "running" | "stopped" = "new", waiting: ((e: Error) => void)[] = [];

/** Rust calls this as it panics. Nothing in its memory can be trusted after that, so what waits on it fails, and the next call starts it again. */
export function crashed(why: string) {
  console.error("The Rust part stopped:", why);
  state = "stopped";
  const all = waiting;
  waiting = [];
  for (const fail of all) fail(new Error("The Rust part stopped"));
}

/** Rust asks for rows of two numbers this way: each row's first, then its second, in the query's order. */
export function pairs(rows: Record<string, number>[]) {
  const all = new Float64Array(rows.length * 2);
  let i = 0;
  for (const r of rows) for (const column in r) all[i++] = r[column]!;
  return all;
}

/** What someone sent, as text for Rust. Half a character can't be there, so it becomes the sign for one, as it would in the database.
 * JSON has no number as large as 1e999 and would make it null, as if it wasn't sent, so it goes as a word that no check takes for a number. */
export function forRust(v: unknown) {
  const text = JSON.stringify(v ?? null, (_, x) => typeof x === "number" && !Number.isFinite(x) ? String(x) : x);
  return /\\ud[89a-f]/.test(text) ? text.replace(/\\(u[d][89a-f]..|.)/g, (all, x) => x.length > 1 ? "\ufffd" : all) : text;
}

/** Calls into Rust, which answers in JSON. */
export const ask = async <T>(call: (r: typeof rust) => Promise<string>): Promise<T> => JSON.parse(await run(call));

function start() {
  if (state === "new") rust.initSync({ module });
  if (state === "stopped") rust.__wbg_reset_state();
  state = "running";
}

/** Calls into Rust for something that doesn't wait on anything. */
export function now<T>(call: (r: typeof rust) => T): T {
  start();
  return call(rust);
}

/** Calls into Rust. */
export async function run<T>(call: (r: typeof rust) => Promise<T>): Promise<T> {
  start();
  let fail!: (e: Error) => void;
  const stopped = new Promise<never>((_, reject) => waiting.push(fail = reject));
  try { return await Promise.race([call(rust), stopped]); }
  finally { waiting = waiting.filter((f) => f !== fail); }
}
