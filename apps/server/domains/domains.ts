// An owner's own web address for their booking pages, such as book.theirname.com, through Cloudflare custom hostnames.
// Rust does the work (crates/server/src/domains.rs). Requests on the address are scoped to that owner in own-address.ts.
import type { Env, User } from "../bookings/booking.ts";
import { ask, run } from "../rust/engine.ts";

type Shown = { hostname: string; status: "waiting" | "live" | "failed"; url: string; problem?: string; records: { type: string; name: string; value: string }[]; gives_up_at?: string };

export const getDomain = (env: Env, user: User) => ask<{ available: false; in_plan?: undefined; domain?: undefined } | { available: true; in_plan: boolean; domain: Shown | null }>((rust) => rust.get_domain(env, user));
/** Starts an owner's own address, or looks at it again. Says what happens first, unless it's confirmed. */
export const setDomain = (env: Env, user: User, a: { hostname?: unknown }, confirm: boolean) =>
  ask<Shown | { hostname: string; what_happens: string[] }>((rust) => rust.set_domain(env, user, typeof a.hostname === "string" ? a.hostname : "", confirm));
export const removeDomain = (env: Env, user: User, confirm: boolean) => ask<{ removed: string } | { remove: string; what_happens: string[] }>((rust) => rust.remove_domain(env, user, confirm));
/** For closing an account: the address goes first, so it isn't left at Cloudflare. */
export const forgetDomain = (env: Env, userId: string) => run((rust) => rust.forget_domain(env, userId));
/** The five minute job: looks at the addresses that are due, and lets go of one that hasn't worked for 7 days. */
export const checkDue = (env: Env, at = Date.now()) => run((rust) => rust.check_domains(env, at));
/** The owner whose pages a request on this address may show, or null when the address isn't live here. */
export const ownerAt = async (env: Env, host: string) => (await run((rust) => rust.domain_owner(env, host))) ?? null;
