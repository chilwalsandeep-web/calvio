// Text reminders, through the owner's own Twilio account. Rust does the work (crates/server/src/texts.rs).
import type { Env, EventType, User } from "../bookings/booking.ts";
import { ask, forRust, now, run } from "../rust/engine.ts";

type Setup = { available: false } | { available: true; in_plan: boolean; connected: false }
  | { available: true; in_plan: boolean; connected: true; account: string; sender: string; countries: string[]; monthly_cap: number; sent_this_month: number; replies_url: string };
type Rows = Record<string, unknown>[];
/** What a guest sent with their booking about being texted. */
type Yes = { text_ok?: unknown; text_phone?: unknown };

/** The owner's connection, and whether this server can send texts at all. */
export const getSetup = (env: Env, user: User) => ask<Setup>((rust) => rust.text_setup(env, user, env.origin ?? ""));
export const connect = (env: Env, user: User, a: { account_sid?: unknown; auth_token?: unknown; sender?: unknown }) => ask<Setup>((rust) => rust.connect_texts(env, user, forRust(a)));
export const updateSetup = (env: Env, user: User, a: { countries?: unknown; monthly_cap?: unknown }) => ask<Setup>((rust) => rust.update_texts(env, user, forRust(a)));
export const disconnect = (env: Env, user: User, confirm: boolean) => ask<{ connected: false } | { disconnect: string; what_happens: string[] }>((rust) => rust.disconnect_texts(env, user, confirm));
/** The key goes, and with it any text still on its way. Numbers that said stop are kept, in case the owner connects again. */
export const forgetTexts = (env: Env, userId: string) => run((rust) => rust.forget_texts(env, userId));
/** Everything kept about an owner's texts, for their export. The key itself never leaves. */
export const textsOf = (env: Env, user: User) => ask<{ consents: Rows; messages: Rows; stops: Rows }>((rust) => rust.texts_of(env, user));

/** The calling codes a guest of this event type may give a number for. Null when they aren't asked at all. */
export const offered = async (env: Env, user: User, et: EventType) => (await run((rust) => rust.text_codes(env, user, et.id, Boolean(et.team_id)))) ?? null;
/** What the guest reads next to the box, kept with their yes. */
export const consentWords = (user: User) => now((rust) => rust.consent_words(user));
/** Refuses a booking whose number can't be right, before anything is booked. A guest who gave none, or didn't tick, books as usual. */
export const checkAsk = (a: Yes) => { if (a.text_ok === true) now((rust) => rust.check_phone(String(a.text_phone ?? ""))); };
/** Keeps a guest's yes for the meetings they just booked. Without the tick, or for a country that isn't on, nothing is kept and no text goes. */
export const keepYes = async (env: Env, user: User, et: EventType, bookingIds: string[], a: Yes, lang?: string | null) =>
  a.text_ok === true && run((rust) => rust.keep_yes(env, user, et.id, Boolean(et.team_id), bookingIds, String(a.text_phone ?? ""), lang));

/** Whether a text can go then: between 8 in the morning and 9 at night where the guest is. */
export const polite = (at: number, tz: string) => now((rust) => rust.polite(at, tz));
/** The moment a text goes. One that would land at night goes the evening before, never later. */
export const politeAt = (at: number, tz: string) => now((rust) => rust.polite_at(at, tz));
/** Sends the text reminders that are due. */
export const sendDue = (env: Env, at = Date.now()) => run((rust) => rust.send_texts(env, at));

/** A delivery report, or a guest's reply. Anything not signed with that owner's token is refused. */
export async function receive(env: Env, req: Request, hookKey: string) {
  const body = await req.text();
  const ours = await run((rust) => rust.receive_text(env, hookKey, req.url, body, req.headers.get("x-twilio-signature") ?? ""));
  // An empty answer, so Twilio sends the guest nothing more on our behalf.
  return ours ? new Response("<Response/>", { headers: { "content-type": "text/xml" } }) : new Response("Not found", { status: 404 });
}
