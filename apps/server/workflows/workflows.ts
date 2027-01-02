// Emails owners write themselves: before a meeting, after it, or when the guest didn't show up. They go through the same outbox as the rest.
// Rust does the work (crates/server/src/workflows.rs).
import { UserError, type Booking, type Env, type User } from "../bookings/booking.ts";
import { mailer, type Mail, type Sender } from "../mail/email.ts";
import { ask, forRust, now, run } from "../rust/engine.ts";

// What the tools say about these. Rust checks the same ones.
export const TRIGGERS = ["before_start", "after_end", "no_show"] as const;
export const SEND_TO = ["guest", "owner"] as const;
export const VARIABLES = ["guest_name", "event", "start", "end", "timezone", "join_link", "manage_link", "owner_name"] as const;
export const CHANNELS = ["email", "text"] as const;
export const MAX_WORKFLOWS = 20;
/** A text as the owner writes it. Filled in, it mostly fits two messages. */
export const MAX_TEXT = 300;
/** Own emails one owner sends in any 24 hours. The rest wait. */
export const DAILY = 200;

export type Workflow = { id: string; trigger: (typeof TRIGGERS)[number]; offset_min: number; send_to: (typeof SEND_TO)[number]; event_type_ids: string[] | null; subject: string; body: string; active: boolean; channel: (typeof CHANNELS)[number]; /** For a text: how many messages a usual one takes. */ segments?: number };
type Given = Record<string, unknown>;

/** How many messages a text is sent as, which is what the provider charges for. */
export const segments = (text: string) => now((rust) => rust.segments(text));

/** A whole workflow, checked. With `cur`, only what's given changes. */
export const checkWorkflow = (env: Env, user: User, a: Given, cur?: Workflow) =>
  ask<Omit<Workflow, "id">>((rust) => rust.check_workflow(env, user, forRust(a), cur && forRust(cur)));
export const listWorkflows = (env: Env, user: User) =>
  ask<{ emails: "on" | "off"; sent_today: number; daily_limit: number; workflows: Workflow[] }>((rust) => rust.list_workflows(env, user));
export const getWorkflow = (env: Env, user: User, id: unknown) => ask<Workflow>((rust) => rust.get_workflow(env.DB, user, String(id ?? "")));
export const addWorkflow = (env: Env, user: User, a: Given) => ask<Workflow>((rust) => rust.add_workflow(env, user, forRust(a)));
export const updateWorkflow = (env: Env, user: User, a: Given) => ask<Workflow>((rust) => rust.update_workflow(env, user, forRust(a)));
export async function removeWorkflow(env: Env, user: User, id: unknown) {
  await run((rust) => rust.remove_workflow(env.DB, user, String(id ?? "")));
  return { id: String(id), removed: true };
}

type Sent = Pick<Booking, "start_utc" | "end_utc" | "guest_name" | "guest_email" | "meet_url" | "location"> & { guest_tz?: string | null; origin?: string | null; site?: string };
/** One text to a guest with its variables filled in, and how to stop them. manage: their private link. */
export const fillText = (body: string, user: User, event: string, b: Sent, manage: string) =>
  now((rust) => rust.fill_text(body, user, event, forRust({ ...b, location: b.location && JSON.stringify(b.location) }), b.site ?? b.origin ?? "", manage.split("/").pop()!));

/** Sends a sample to the owner's own address, never one that's passed in. */
export async function testWorkflow(env: Env, user: User, a: { id?: unknown; subject?: unknown; body?: unknown; send_to?: unknown }, send: Sender = mailer(env)) {
  const m = await ask<Mail>((rust) => rust.test_workflow(env, user, forRust(a)));
  try { await send(m, "wftest:" + crypto.randomUUID()); }
  catch (e) { console.error("test email not sent", e); throw new UserError("The test email didn't send. Try again in a few minutes."); }
  return { sent_to: user.email };
}

/** Queues own emails that are due. */
export const queueWorkflows = (env: Env, until = Infinity) => run((rust) => rust.queue_workflows(env, until));

/** Marks a guest as not having come, once. Sends the owner's no-show emails and tells their webhooks. */
export async function markNoShow(env: Env, user: User, id: unknown) {
  const bookingId = String(id ?? "");
  return { id: bookingId, no_show_at: await run((rust) => rust.mark_no_show(env, user, bookingId)) };
}
