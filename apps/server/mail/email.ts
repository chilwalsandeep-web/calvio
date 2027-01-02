// Booking emails. Queued in the emails table, sent by a swappable sender.
// Rust does the work: crates/server/src/mails.rs says what they say, and mail.rs queues and sends them.
import { type Booking, type Env, type EventType, type User } from "../bookings/booking.ts";
import { movesUsed } from "../bookings/cutoff.ts";
import { forRust, now, run } from "../rust/engine.ts";

export type Mail = {
  to: string; subject: string; text: string; html: string; replyTo?: string;
  /** Shown as the sender in place of the server's own name. The sending address stays the server's. */
  fromName?: string;
  ics?: { method: "REQUEST" | "CANCEL" | "PUBLISH"; body: string };
};
/** The one thing a provider has to do. Throws when the send failed. The key is the same on every try of one email, so the provider can drop a repeat.
 * Gives back the provider's id for the email, so a later delivery result can be matched to it. */
export type Sender = (m: Mail, key: string) => Promise<string | null | void>;

export const emailOn = (env: Env) => now((rust) => rust.email_on(env));
/** Whether delivery results come back, which freeing unconfirmed times relies on. Only Resend sends them. */
export const hearsBack = (env: Env) => now((rust) => rust.hears_back(env));
/** Google and Outlook invite the guest to the event themselves. A CalDAV event is only on the owner's calendar. */
export const calendarInvites = (b: Pick<Booking, "calendar_event_id">) => now((rust) => rust.calendar_invites(b.calendar_event_id));
export const signup = (env: Env) => now((rust) => rust.signup(env));
/** Whether strangers can have an account here. */
export const strangersJoin = (env: Env) => now((rust) => rust.strangers_join(env));
/** The sender line with another name on the server's own address. Anything that could end the name early is dropped. */
export const senderLine = (from: string, name?: string) => now((rust) => rust.sender_line(from, name));
/** Whether guests see the owner's name as the sender. Only for a verified owner, so nobody can quickly pose as someone else. */
export const sendsAsOwner = (env: Env, user: User) => run((rust) => rust.sends_as_owner(env, user));
/** The sender guests see on this owner's emails, or null when the server sends none. */
export const guestSender = async (env: Env, user: User) => emailOn(env) ? senderLine(env.EMAIL_FROM!, (await sendsAsOwner(env, user)) ? user.name : undefined) : null;

/** A mail the daily cap holds back. It waits without using up a try. */
export class Held extends Error {
  until: number;
  constructor(why: string, until: number) { super(why); this.until = until; }
}

/** The only way mail leaves: through the EMAIL binding when there is one, else Resend, and never past EMAIL_DAILY_CAP. */
export const mailer = (env: Env): Sender => (m, key) => run((rust) => rust.send_mail(env, forRust(m), key));
/** Resend alone, past any cap. For its own test. */
export const resend = (env: Env): Sender => (m, key) => run((rust) => rust.send_by_resend(env, forRust(m), key));

/** Takes one delivery event and gives the status to answer with. Anything but 2xx makes Resend try again later. */
export const deliveryEvent = (env: Env, h: Headers, body: string) =>
  run((rust) => rust.delivery_event(env, h.get("svix-id") ?? "", h.get("svix-timestamp") ?? "", h.get("svix-signature") ?? "", body));

/* Manage links: derived from the booking id and the access key, so any email can carry one while the database keeps only a hash. */
export const linkKey = (env: Env) => now((rust) => rust.link_key(env));
export const manageToken = (key: string, bookingId: string) => run((rust) => rust.manage_token(key, bookingId));
/** The link that takes someone off a waitlist. */
export const waitToken = (key: string, entryId: string) => run((rust) => rust.wait_token(key, entryId));
/** Stands for that link until the email goes out. */
export const LEAVE = "%LEAVE_URL%";

/** The last line of a calendar invitation: the guest's own link. Null where anyone but the guest and the host reads the entry, since whoever has the link can cancel. */
export const inviteLine = async (env: Env, user: User, et: EventType, b: Booking) => et.seats > 1 || b.poll_id || b.mates?.length ? null
  : (await run((rust) => rust.invite_line(env, user, b.id, b.guest_lang, Boolean(et.requires_approval) || movesUsed(b)))) ?? null;
/** That line once the guest's moves are used up: only the words change, so the link stays as it was sent. */
export const dropMoveWords = (text: string, lang: string | null | undefined) => now((rust) => rust.drop_move_words(text, lang));
/** For an entry a second guest is about to read: the first one's link stops working there. */
export const dropInviteLink = (text: string) => now((rust) => rust.drop_invite_link(text));

/* Calendar files */
export const icsText = (s: string) => now((rust) => rust.ics_text(s));
export const icsTime = (ms: number) => now((rust) => rust.ics_time(ms));
/** Lines over 75 octets continue on the next line after a space, as the format asks. */
export const fold = (line: string) => now((rust) => rust.fold(line));
type IcsEvent = { uid: string; seq: number; start: number; end: number; summary: string; description: string; location?: string; organizer?: { name: string; email: string }; attendee?: { name: string; email: string } };
/** PUBLISH is a file of several meetings to add to a calendar. An invite is only ever about one. */
export const icsFile = (method: "REQUEST" | "CANCEL" | "PUBLISH", app: string, events: IcsEvent[]) => now((rust) => rust.ics_file(method, app, forRust(events)));
/** One meeting's invite or cancellation. */
export const ics = ({ method, app, ...e }: IcsEvent & { method: "REQUEST" | "CANCEL"; app: string }) => icsFile(method, app, [e]);

/* What they say */
type Block = { heading: string; lines: string[]; link?: { label: string; url: string; /** Shown as a text link, not a button. */ quiet?: boolean } };
type Brand = { logo?: string; name: string; button: string; text: string };
export const render = (title: string, intro: string, blocks: Block[], footer: string, brand?: Brand): { text: string; html: string } =>
  JSON.parse(now((rust) => rust.render_mail(title, intro, forRust(blocks), footer, brand && forRust(brand))));
/** The owner's logo and button colours, as their emails show them. */
export const brandOf = (user: User, origin: string): Brand => JSON.parse(now((rust) => rust.mail_brand(user, origin)));

export type Kind = "booked" | "requested" | "declined" | "moved" | "cancelled" | "remind24" | "remind1" | "email_failed" | "confirm" | "release" | "kept" | "handed";
type By = "owner" | "guest" | "unconfirmed";
/** The emails for one thing that happened: to the guest, and to the owner when they have an address. */
export const buildMails = (kind: Kind, { env, user, et, b, ...c }: { env: Env; user: User; et: EventType; b: Booking; by?: By; reason?: string | null; closed?: boolean; asOwner?: boolean }): (Mail & { who: "guest" | "owner" | "with" })[] =>
  JSON.parse(now((rust) => rust.build_mails(env, kind, forRust(c), user, forRust(et), forRust(b))));

/* The outbox */

/** Queues the emails for something that happened, and tells the webhooks. The id makes a second call for the same thing do nothing.
 * Never fails what the guest or owner was doing: what couldn't be queued is the timer's. */
export const notify = (env: Env, kind: Kind, bookingId: string, { actor, from, ...extra }: { by?: By; reason?: string | null; origin?: string; closed?: boolean; scheduled?: number;
  /** Every booking it happened to at once, bookingId being the first. They share one email. */ run?: string[]; /** From the timer: the ics_seq of the change being told. */ of?: number; /** The admin who did it for the host. */ actor?: User; /** The host who had it, and their calendar event, when another took it over. */ from?: { user: User; event: string | null } } = {}) =>
  run((rust) => rust.notify(env, kind, bookingId, forRust({ ...extra, event: from?.event }), actor, from?.user))
    .catch((e) => console.error("change not told", kind, bookingId, e));

/** Both are queued, so nothing is owed, unless the booking has changed again since. */
export const told = (env: Env, ids: string[], status: string, seq?: number) => run((rust) => rust.told(env.DB, JSON.stringify(ids), status, seq))
  .catch((e) => console.error("change not marked as told", ids[0], e));

/** The "booked" mail once more, to the guest only and under its own key: for a join link made after they were told. */
export const mailLink = (env: Env, ids: string[], mark: number) => run((rust) => rust.mail_link(env, ids, mark));

/** Queues the emails of confirmed bookings that have none: the request died after booking, or queueing failed. Webhooks aren't sent again. */
export const queueMissed = (env: Env, at = Date.now()) => run((rust) => rust.queue_missed(env, at));

/** Sends what's due, through `send` in place of the server's own way when it's given.
 * stands: offerStands from waitlist.ts, which the scheduled run passes in. Offers are left waiting without it, since they're checked right before they go. */
export const flush = (env: Env, send?: Sender, limit = 20, stands?: (env: Env, id: string, start: number) => Promise<boolean>) => run((rust) => rust.flush(env, send, limit, stands));

/** Queues guest reminders and confirm emails that are due. */
export const queueReminders = (env: Env) => run((rust) => rust.queue_reminders(env));
