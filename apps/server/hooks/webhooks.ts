// Webhooks: an owner's own addresses hear when bookings change. Each call is signed, queued and retried.
// Rust does the work (crates/server/src/hooks.rs).
import type { Env, User } from "../bookings/booking.ts";
import { ask, forRust, now, run } from "../rust/engine.ts";

// What the tools say about these. Rust reads this list too.
export const EVENTS = ["booked", "requested", "declined", "rescheduled", "cancelled", "email_failed", "no_show", "form_submitted", "guest_deleted"] as const;
export type HookEvent = (typeof EVENTS)[number];
type Given = { url?: unknown; events?: unknown };
type Hook = { id: string; url: string; events: HookEvent[]; created_at: number; zapier?: true };

/** Public https addresses only, so a webhook can't reach this server, the account service or a private network. */
export const checkUrl = (v: unknown, env: Pick<Env, "origin" | "ACCOUNT_URL">) => now((rust) => rust.check_hook_url(String(v ?? ""), env as Env));
export const checkEvents = (v: unknown) => now((rust) => rust.check_hook_events(forRust(v))) as HookEvent[];

export const listWebhooks = (db: D1Database, user: User) => ask<(Hook & { recent: Record<string, unknown>[] })[]>((rust) => rust.list_webhooks(db, user));
/** The secret is returned only here and when it's rolled. */
export const addWebhook = (env: Env, user: User, a: Given) => ask<Hook & { secret: string }>((rust) => rust.add_webhook(env, user, forRust(a)));
export const updateWebhook = (env: Env, user: User, id: string, a: Given) => ask<Hook>((rust) => rust.update_webhook(env, user, String(id ?? ""), forRust(a)));
export const rollWebhookSecret = async (db: D1Database, user: User, id: string) => ({ id, secret: await run((rust) => rust.roll_webhook_secret(db, user, String(id ?? ""))) });
export async function removeWebhook(db: D1Database, user: User, id: string) {
  await run((rust) => rust.remove_webhook(db, user, String(id ?? "")));
  return { id, removed: true };
}

/** HMAC-SHA256 of "timestamp.body", so the receiver can check it came from this server and isn't replayed late. */
export const sign = (secret: string, timestamp: number, body: string) => run((rust) => rust.sign_hook(secret, timestamp, body));

/** What a delivery says about a booking. Never the guest's private manage link. */
export const payloadFor = (env: Env, bookingId: string) => ask<{ user_id: string; seq: number; booking: Record<string, unknown> } | null>((rust) => rust.hook_payload(env, bookingId));

/** Cloudflare stopped the run from making more calls. Nothing was tried, so it counts against nothing. */
export const outOfCalls = (e: unknown) => now((rust) => rust.out_of_calls(e));

/** Queues a delivery to each of the owner's webhooks that wants this event, and to those of the host who had it before.
 * Never fails what the guest or owner was doing. Whether they were queued. */
export const queueHooks = (env: Env, event: Exclude<HookEvent, "guest_deleted" | "form_submitted">, bookingId: string, before?: string) =>
  run((rust) => rust.queue_hooks(env, event, bookingId, before)).catch((e) => { console.error("webhooks not queued", event, bookingId, e); return false; });

/** Tells the owner's webhooks which bookings lost their guest, so receivers can delete their copies. Never who it was.
 * The timer sends it, after the rest: flushHooks holds it. */
export const queueGuestDeleted = (env: Env, userId: string, bookings: string[]) => run((rust) => rust.queue_guest_deleted({ ...env, waitUntil: undefined }, userId, bookings))
  .catch((e) => console.error("webhooks not queued", "guest_deleted", e));

/** Finished deliveries hold guests' details, so they go after a month. */
export const pruneHooks = (db: D1Database, at = Date.now()) => run((rust) => rust.prune_hooks(db, at));

/** Sends what's due, or only these of it. Gives back how many were dealt with. */
export const flushHooks = (env: Env, limit = 20, ids?: string[]) => run((rust) => rust.flush_hooks(env, limit, ids));
