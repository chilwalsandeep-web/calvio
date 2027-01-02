// Checks on addresses owners give: where webhooks are sent, and where guests go after booking. Rust does the work (crates/server/src/address.rs).
import type { Env } from "../bookings/booking.ts";
import type { AfterBooking } from "../bookings/after.ts";
import { forRust, now } from "../rust/engine.ts";

/** A full https address on the public internet that isn't this service's own. `port`: one of its own is fine. `what` starts the messages, such as "Webhook addresses". */
export const publicUrl = (v: unknown, env: Pick<Env, "origin" | "ACCOUNT_URL">, what: string, port = false): URL =>
  now((rust) => rust.public_url(String(v ?? ""), env as Env, what, port));

/** What guests see after booking, checked. Null keeps the usual confirmation. */
export const checkAfter = (v: unknown, env: Pick<Env, "origin" | "ACCOUNT_URL">): AfterBooking | null =>
  v === null || v === undefined ? null : JSON.parse(now((rust) => rust.check_after(forRust(v), env as Env)));
