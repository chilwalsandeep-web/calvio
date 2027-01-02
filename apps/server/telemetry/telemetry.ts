// Install reports: once a day a self-hosted server says it exists, so the project knows how many run. Never the hosted version.
// What goes: a random install id, the version, local or public, how many owners, which sign-in methods are on, and the
// emails of owners who ticked the box for product updates. Nothing else: no names, handles, addresses or URLs.
// This file reads the server's settings, and Rust does the work (crates/server/src/telemetry.rs).
import type { Env } from "../bookings/booking.ts";
import { hosted, randomToken } from "../auth/auth.ts";
import { isLocal, methods } from "../auth/signin.ts";
import { forRust, run } from "../rust/engine.ts";
import pkg from "../../../package.json" with { type: "json" };

// Where reports go unless TELEMETRY_URL says otherwise. Empty until the project has a domain for it.
export const TELEMETRY_URL = "";

const url = (env: Env) => env.TELEMETRY_URL || TELEMETRY_URL;
// Off with INSTALL_REPORTS=off/0/false/no, or DO_NOT_TRACK set to anything but 0 or false.
const no = (v?: string) => ["off", "0", "false", "no"].includes((v ?? "").trim().toLowerCase());
export const telemetryOn = (env: Env) =>
  !hosted(env) && !no(env.INSTALL_REPORTS) && ["", "0", "false"].includes((env.DO_NOT_TRACK ?? "").trim().toLowerCase()) && Boolean(url(env));

/** An owner's yes or no to product-update emails. */
export async function setUpdates(env: Env, userId: string, email: string, on: boolean) {
  on &&= telemetryOn(env); // a server that doesn't report keeps no yes
  await run((rust) => rust.set_updates(env.DB, userId, email, on));
  return { updates: on };
}

/** Sends the day's report, from the cron. */
export async function report(env: Env, now = Date.now()) {
  if (hosted(env)) return false;
  const me = telemetryOn(env) ? forRust({ id: randomToken(), version: pkg.version, mode: isLocal(env) ? "local" : "public", methods: Object.entries(methods(env)).filter(([, on]) => on).map(([name]) => name) }) : undefined;
  return run((rust) => rust.report(env.DB, url(env), me, now));
}

/** Takes a report from another server, with TELEMETRY_RECEIVE=on. */
export async function receive(env: Env, b: unknown, ip = "") {
  await run((rust) => rust.receive_report(env.DB, forRust(b), Object.keys(methods({} as Env)), ip));
  return { ok: true };
}
