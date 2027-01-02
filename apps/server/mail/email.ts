// Booking emails. Built here, queued in the emails table, sent by a swappable sender.
// A failed send is logged and retried later; it never touches the booking.
import { CONFIRM_MAIL, guestSite, hashToken, matesOf, nameList, TIME_MAIL, TYPE_BY_ID, overLimit, planRelease, typeFor, type Booking, type Env, type EventType, type User } from "../bookings/booking.ts";
import { refusal } from "../calendar/connections.ts";
import { bookingNote, calendarWhere, guestDetail } from "../events/location.ts";
import { brandTokens } from "../pages/brand.ts";
import { limitWarning } from "../plan/plan.ts";
import { esc } from "../pages/theme.ts";
import { ampm, dated, inLang, isLang, now, say, withLang } from "../pages/words.ts";
import { PREFIX as OUTLOOK } from "../calendar/outlook.ts";
import { outOfCalls, queueHooks } from "../hooks/webhooks.ts";
import { movesUsed } from "../bookings/cutoff.ts";

export type Mail = {
  to: string; subject: string; text: string; html: string; replyTo?: string;
  /** Shown as the sender in place of the server's own name. The sending address stays the server's. */
  fromName?: string;
  ics?: { method: "REQUEST" | "CANCEL" | "PUBLISH"; body: string };
};
/** The one thing a provider has to do. Throws when the send failed. The key is the same on every try of one email, so the provider can drop a repeat.
 * Gives back the provider's id for the email, so a later delivery result can be matched to it. */
export type Sender = (m: Mail, key: string) => Promise<string | null | void>;

export const emailOn = (env: Env) => Boolean(env.EMAIL_FROM && (env.EMAIL || env.RESEND_API_KEY));
/** Whether delivery results come back, which freeing unconfirmed times relies on. Only Resend sends them. */
export const hearsBack = (env: Env) => !env.EMAIL && Boolean(env.RESEND_WEBHOOK_SECRET);
/** Google and Outlook invite the guest to the event themselves. A CalDAV event is only on the owner's calendar. */
export const calendarInvites = (b: Pick<Booking, "calendar_event_id">) => Boolean(b.calendar_event_id) && !b.calendar_event_id!.startsWith("caldav:");

const b64 = (s: string) => btoa(String.fromCharCode(...new TextEncoder().encode(s)));

/** The sender line with another name on the server's own address. Anything that could end the name early is dropped. */
export function senderLine(from: string, name?: string) {
  const clean = (name ?? "").replace(/[\x00-\x1f\x7f"\\<>]/g, "").trim();
  return clean ? `"${clean}" <${from.match(/<([^<>]+)>\s*$/)?.[1] ?? from.trim()}>` : from;
}

export const signup = (env: Env) => (env.SIGNUP ?? "").trim().toLowerCase();
/** Whether strangers can have an account here. */
export const strangersJoin = (env: Env) => Boolean(env.ACCOUNT_URL) || signup(env) === "open";
/** Where anyone can sign up, whether the email this owner signs in with is verified. Elsewhere they're trusted. */
export async function verifiedOwner(env: Env, user: User) {
  if (env.ACCOUNT_URL) return Boolean(user.account_verified);
  if (!strangersJoin(env)) return true;
  return Boolean(await env.DB.prepare("SELECT 1 FROM identities WHERE user_id = ? AND email_verified = 1").bind(user.id).first());
}
/** Whether guests see the owner's name as the sender. Only for a verified owner, so nobody can quickly pose as someone else. */
export const sendsAsOwner = async (env: Env, user: User) => Boolean(user.hide_app_name) && verifiedOwner(env, user);

/** The sender guests see on this owner's emails, or null when the server sends none. */
export const guestSender = async (env: Env, user: User) => emailOn(env) ? senderLine(env.EMAIL_FROM!, (await sendsAsOwner(env, user)) ? user.name : undefined) : null;

const DAY_MS = 86_400_000;
/** A mail the daily cap holds back. It waits without using up a try. */
export class Held extends Error {
  until: number;
  constructor(why: string, until: number) { super(why); this.until = until; }
}

/** The only way mail leaves: through the EMAIL binding when there is one, else Resend, and never past EMAIL_DAILY_CAP.
 * The cap counts tries in a UTC day, so a failed send uses one up too.
 * The last fifth, rounded down, is kept for sign-in links (keys "magic:"), so nobody is locked out by booking mail. A hosted copy sends none. */
export function mailer(env: Env): Sender {
  const send = env.EMAIL ? cloudflare(env, env.EMAIL) : resend(env);
  return async (m, key) => {
    const cap = env.EMAIL_DAILY_CAP;
    if (cap !== undefined) {
      // A cap that can't be read stops everything: it must never mean no cap.
      if (!/^[1-9]\d*$/.test(cap)) throw new Held("EMAIL_DAILY_CAP isn't a whole number above 0", Date.now() + 3_600_000);
      // Everything else is counted on its own first, so a mail turned away here takes nothing from the kept part.
      if ((!key.startsWith("magic:") && await overLimit(env.DB, "mail:other", Number(cap) - (env.ACCOUNT_URL ? 0 : Math.floor(Number(cap) / 5)), 1440))
        || await overLimit(env.DB, "mail", Number(cap), 1440)) throw new Held("Daily email cap", (Math.floor(Date.now() / DAY_MS) + 1) * DAY_MS);
    }
    return send(m, key);
  };
}

/** Refusals that trying again won't change. */
const FINAL = "E_RECIPIENT_NOT_ALLOWED|E_RECIPIENT_PLAN_RESTRICTED|E_RECIPIENT_SUPPRESSED|E_VALIDATION_ERROR";

function cloudflare(env: Env, binding: SendEmail): Sender {
  return async (m) => {
    const line = senderLine(env.EMAIL_FROM!, m.fromName), [, name, email] = line.match(/^\s*"?(.*?)"?\s*<([^<>]+)>\s*$/) ?? [];
    try {
      return (await binding.send({
        from: name ? { name, email: email! } : email ?? line.trim(), to: m.to, subject: m.subject, text: m.text, html: m.html,
        ...(m.replyTo ? { replyTo: m.replyTo } : {}),
        ...(m.ics ? { attachments: [{ filename: "invite.ics", content: b64(m.ics.body), type: `text/calendar; method=${m.ics.method}; charset=UTF-8`, disposition: "attachment" as const }] } : {}),
      })).messageId;
    } catch (e) {
      if (outOfCalls(e)) throw e;
      // Only the code is kept: Cloudflare's message can hold the address.
      const code = String((e as { code?: unknown } | null)?.code ?? "");
      throw new Error("Cloudflare " + (/^E_[A-Z_]{1,60}$/.test(code) ? code : "error"));
    }
  };
}

/** Only mailer sends with this: it's exported for its own test. */
export function resend(env: Env): Sender {
  return async (m, key) => {
    const res = await fetch((env.RESEND_API_URL || "https://api.resend.com") + "/emails", {
    signal: AbortSignal.timeout(10_000),
      method: "POST",
      headers: { authorization: `Bearer ${env.RESEND_API_KEY}`, "content-type": "application/json", "idempotency-key": key },
      body: JSON.stringify({
        from: senderLine(env.EMAIL_FROM!, m.fromName), to: [m.to], subject: m.subject, text: m.text, html: m.html,
        ...(m.replyTo ? { reply_to: m.replyTo } : {}),
        ...(m.ics ? { attachments: [{ filename: "invite.ics", content: b64(m.ics.body), content_type: `text/calendar; method=${m.ics.method}; charset=UTF-8` }] } : {}),
      }),
    });
    if (!res.ok) throw await refusal("Resend", res, (j) => j.name);
    return ((await res.json().catch(() => null)) as { id?: string } | null)?.id ?? null;
  };
}

/** Resend's delivery events, as we keep them. "blocked" never left Resend: the address is on its do-not-send list, or sending failed there. */
const RESULTS: Record<string, string> = { "email.delivered": "delivered", "email.delivery_delayed": "delayed", "email.bounced": "bounced",
  "email.suppressed": "blocked", "email.failed": "blocked", "email.complained": "complained" };

/** Whether Resend sent this body in the last 5 minutes. Its signature is base64 HMAC-SHA256 of "id.timestamp.body", and there can be several. */
async function fromResend(secret: string, h: Headers, body: string) {
  const id = h.get("svix-id"), ts = h.get("svix-timestamp");
  if (!id || !ts || !(Math.abs(Date.now() / 1000 - Number(ts)) <= 300)) return false;
  const bytes = (s: string) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
  const key = await crypto.subtle.importKey("raw", bytes(secret.replace(/^whsec_/, "")), { name: "HMAC", hash: "SHA-256" }, false, ["verify"]);
  for (const s of (h.get("svix-signature") ?? "").split(" ")) {
    if (!/^v1,[A-Za-z0-9+/]{43}=$/.test(s)) continue;
    if (await crypto.subtle.verify("HMAC", key, bytes(s.slice(3)), enc.encode(`${id}.${ts}.${body}`))) return true;
  }
  return false;
}

/** Takes one delivery event and gives the status to answer with. Anything but 2xx makes Resend try again later. */
export async function deliveryEvent(env: Env, h: Headers, body: string): Promise<number> {
  if (!(await fromResend(env.RESEND_WEBHOOK_SECRET!, h, body))) return 401;
  const e = JSON.parse(body) as { type: string; created_at: string; data?: { email_id?: string } };
  const result = Object.hasOwn(RESULTS, e.type) ? RESULTS[e.type] : null, id = e.data?.email_id;
  if (!result || !id) return 200;
  // Results only move forward, so a repeat or a late "delayed" changes nothing. A server can take an email and bounce it afterwards.
  const rank = result === "delayed" ? 1 : result === "delivered" ? 2 : 3;
  const m = await env.DB.prepare(`UPDATE emails SET delivery = ?, delivery_at = ? WHERE provider_id = ?
      AND CASE WHEN delivery IS NULL THEN 0 WHEN delivery = 'delayed' THEN 1 WHEN delivery = 'delivered' THEN 2 ELSE 3 END < ? RETURNING id, booking_id`)
    .bind(result, Date.now(), id, rank).first<{ id: string; booking_id: string }>();
  if (m) {
    if (result === "bounced" || result === "blocked") await warnOwner(env, m.id, m.booking_id);
    return 200;
  }
  if (await env.DB.prepare("SELECT 1 FROM emails WHERE provider_id = ?").bind(id).first()) return 200;
  // It can beat our own note of the email's id. After that it's not a booking email, such as a sign-in link.
  return Date.now() - Date.parse(e.created_at) < 120_000 ? 503 : 200;
}

/** Tells the owner their guest wasn't told about a booking's present time. Each email fails once, and only the first to fail for that time is told about. */
async function warnOwner(env: Env, mailId: string, bookingId: string) {
  const b = await env.DB.prepare(`SELECT 1 FROM bookings b WHERE b.id = ? AND b.status = 'confirmed' AND b.end_utc > ? AND ? IN (${TIME_MAIL}, ${CONFIRM_MAIL})
      AND NOT EXISTS (SELECT 1 FROM emails m WHERE m.id IN (${TIME_MAIL}, ${CONFIRM_MAIL}) AND m.id <> ? AND (m.status = 'failed' OR m.delivery IN ('bounced', 'blocked')))`).bind(bookingId, Date.now(), mailId, mailId).first();
  if (b) await notify(env, "email_failed", bookingId);
}

/* Manage links: derived from the booking id and the access key, so any email can carry one while the database keeps only a hash. */
const enc = new TextEncoder();
export const linkKey = (env: Env) => env.LINK_KEY || env.OWNER_TOKEN;
export const manageToken = (key: string, bookingId: string) => derive(key, "manage:" + bookingId);

/** The last line of a calendar invitation: the guest's own link. Null where anyone but the guest and the host reads the entry, since whoever has the link can cancel. */
export async function inviteLine(env: Env, user: User, et: EventType, b: Booking) {
  if (et.seats > 1 || b.poll_id || b.mates?.length) return null;
  const key = linkKey(env), home = env.origin ?? (env.APP_URL && new URL(env.APP_URL).origin);
  if (!key || !home) return null;
  const url = `${await guestSite(env, user.id, home)}/manage/${await manageToken(key, b.id)}`;
  return inLang(b.guest_lang, () => et.requires_approval || movesUsed(b) ? say("Cancel at {url}", { url }) : say("Move or cancel at {url}", { url }));
}
/** That line once the guest's moves are used up: only the words change, so the link stays as it was sent. */
export const dropMoveWords = (text: string, lang: string | null | undefined) => inLang(lang, () => {
  const words = (line: string) => line.split("\0")[0]!;
  const from = words(say("Move or cancel at {url}", { url: "\0" })), at = text.lastIndexOf(from);
  return at < 0 || !text.slice(at).includes("/manage/") ? text : text.slice(0, at) + words(say("Cancel at {url}", { url: "\0" })) + text.slice(at + from.length);
});
/** For an entry a second guest is about to read: the first one's link stops working there. */
export const dropInviteLink = (text: string) => text.replace(/\/manage\/[\w-]{32}/g, "/manage/");
/** The link that takes someone off a waitlist. */
export const waitToken = (key: string, entryId: string) => derive(key, "wait:" + entryId);
async function derive(key: string, what: string) {
  const k = await crypto.subtle.importKey("raw", enc.encode(key), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const mac = new Uint8Array(await crypto.subtle.sign("HMAC", k, enc.encode(what))).slice(0, 24);
  return btoa(String.fromCharCode(...mac)).replace(/[+]/g, "-").replace(/[/]/g, "_");
}
export const MANAGE = "%MANAGE_URL%";
export const LEAVE = "%LEAVE_URL%";

/* Calendar files */
export const icsText = (s: string) => s.replace(/[\\;,]/g, (c) => "\\" + c).replace(/\r\n|\r|\n/g, "\\n").replace(/[\x00-\x08\x0b-\x1f\x7f]/g, "");
/** A name inside CN="...": no quotes or control characters, so it can't end the line and add its own properties. */
const icsCn = (s: string) => s.replace(/["\x00-\x1f\x7f]/g, "");
export const icsTime = (ms: number) => new Date(ms).toISOString().replace(/[-:]/g, "").replace(/\.\d{3}/, "");
/** Lines over 75 octets continue on the next line after a space, as the format asks. */
export function fold(line: string) {
  const out: string[] = [];
  let cur = "", n = 0;
  for (const ch of line) {
    const len = enc.encode(ch).length;
    if (n + len > (out.length ? 74 : 75)) { out.push(cur); cur = ""; n = 0; }
    cur += ch; n += len;
  }
  out.push(cur);
  return out.join("\r\n ");
}
type IcsEvent = { uid: string; seq: number; start: number; end: number; summary: string; description: string; location?: string; organizer?: { name: string; email: string }; attendee?: { name: string; email: string } };
/** One meeting's invite or cancellation. */
export const ics = ({ method, app, ...e }: IcsEvent & { method: "REQUEST" | "CANCEL"; app: string }) => icsFile(method, app, [e]);
/** PUBLISH is a file of several meetings to add to a calendar. An invite is only ever about one. */
export function icsFile(method: "REQUEST" | "CANCEL" | "PUBLISH", app: string, events: IcsEvent[]) {
  const lines = ["BEGIN:VCALENDAR", "VERSION:2.0", `PRODID:-//${icsText(app)}//EN`, `METHOD:${method}`, ...events.flatMap((o) => [
    "BEGIN:VEVENT",
    `UID:${o.uid}`, `SEQUENCE:${o.seq}`, `DTSTAMP:${icsTime(Date.now())}`, `DTSTART:${icsTime(o.start)}`, `DTEND:${icsTime(o.end)}`,
    `SUMMARY:${icsText(o.summary)}`, `DESCRIPTION:${icsText(o.description)}`,
    ...(o.location ? [`LOCATION:${icsText(o.location)}`] : []),
    ...(o.organizer?.email ? [`ORGANIZER;CN="${icsCn(o.organizer.name)}":mailto:${o.organizer.email}`] : []),
    ...(o.attendee ? [`ATTENDEE;CN="${icsCn(o.attendee.name)}";ROLE=REQ-PARTICIPANT:mailto:${o.attendee.email}`] : []),
    `STATUS:${method === "CANCEL" ? "CANCELLED" : "CONFIRMED"}`, "END:VEVENT",
  ]), "END:VCALENDAR"];
  return lines.map(fold).join("\r\n") + "\r\n";
}

/* What happened, and who hears about it */
export type Kind = "booked" | "requested" | "declined" | "moved" | "cancelled" | "remind24" | "remind1" | "email_failed" | "confirm" | "release" | "kept" | "handed";
/** Emails about one meeting time, dropped if the booking has moved on by the time they'd go out. */
const timed = (id: string) => /^(remind|confirm|release|wf:)/.test(id);
type Ctx = { /** Colleagues the guest added. */ others?: string[]; /** Where the guest's links start: the owner's own web address while it's live. */ site?: string; env: Env; user: User; et: EventType; b: Booking & { guest_tz?: string | null; guest_lang?: string | null; origin?: string | null; ics_seq?: number }; by?: "owner" | "guest" | "unconfirmed"; reason?: string | null; closed?: boolean;
  /** The guest's emails carry the owner's name as the sender. */
  asOwner?: boolean;
  /** Everyone the guest meets, when that's more than user. */
  hosts?: string[];
  /** On a copy for someone who joins, the host who holds the booking. */
  lead?: string;
  /** Who on the team did it, when that isn't the person this email is for. */
  doer?: string;
  /** Another host took it over, so the guest meets someone new. */
  handed?: boolean;
  /** Every meeting this is about, when several were booked or cancelled together. b is the first of them. */
  run?: RunMeeting[] };
type RunMeeting = Pick<Booking, "id" | "start_utc" | "end_utc" | "calendar_event_id" | "meet_url" | "location"> & { ics_seq: number };
const isOutlook = (m: Pick<Booking, "calendar_event_id">) => Boolean(m.calendar_event_id?.startsWith(OUTLOOK));
/** What Google calls the event in calendar files, so adding ours doesn't make a second one. */
const uidOf = (m: Pick<Booking, "id" | "calendar_event_id">, origin: string) => calendarInvites(m) ? m.calendar_event_id!.split("/").at(-1) + "@google.com" : `${m.id}@${new URL(origin || "https://localhost").host}`;

function when(ms: number, end: number, tz: string, hour12: boolean | undefined) {
  const t = (at: number) => dated(at, { hour: "numeric", minute: "2-digit", hour12, timeZone: tz });
  return say("{day}, {start} to {end} ({zone} time)", { day: dated(ms, { weekday: "long", month: "long", day: "numeric", year: "numeric", timeZone: tz }), start: t(ms), end: t(end), zone: tz.replace(/_/g, " ") });
}

type Block = { heading: string; lines: string[]; link?: { label: string; url: string; /** Shown as a text link, not a button. */ quiet?: boolean } };
// Mail clients drop CSS variables, so these values copy apps/server/pages/tokens.css: --radius (12px), 8px buttons, a 4px spacing grid.
export function render(title: string, intro: string, blocks: Block[], footer: string, brand?: { logo?: string; name: string; button: string; text: string }) {
  const text = [intro, "", ...blocks.flatMap((b) => [b.heading, ...b.lines, ...(b.link ? [b.link.label + " " + b.link.url] : []), ""]), footer].join("\n");
  const html = `<!doctype html><html lang="${now().lang}"><head><meta charset="utf-8"><title>${esc(title)}</title></head><body style="margin:0;padding:24px;background:#ffffff;font-family:-apple-system,'Segoe UI',system-ui,sans-serif;color:#1b1b1b">
<div style="max-width:560px;margin:0 auto;background:#fff;padding:32px">
${brand?.logo ? `<p style="margin:0 0 20px"><img src="${esc(brand.logo)}" alt="${esc(brand.name)}" height="40" style="height:40px;width:auto;max-width:100%"></p>\n` : ""}<h1 style="font-size:22px;font-weight:600;letter-spacing:-0.01em;margin:0 0 12px">${esc(title)}</h1>
<p style="margin:0 0 20px;line-height:1.5;white-space:pre-wrap">${esc(intro)}</p>
${blocks.map((b) => `<h2 style="font-size:14px;margin:16px 0 8px;color:#5d5d5d">${esc(b.heading)}</h2>
${b.lines.map((l) => `<p style="margin:0 0 4px;line-height:1.5;white-space:pre-wrap">${esc(l)}</p>`).join("")}
${b.link ? `<p style="margin:12px 0 0"><a href="${esc(b.link.url)}" style="${b.link.quiet ? "color:#5d5d5d" : `display:inline-block;background:${brand?.button ?? "#036e74"};color:${brand?.text ?? "#fff"};text-decoration:none;padding:12px 20px;border-radius:6px;font-weight:500`}">${esc(b.link.label)}</a></p>` : ""}`).join("\n")}
<p style="margin:24px 0 0;font-size:13px;color:#5d5d5d">${esc(footer)}</p>
</div></body></html>`;
  return { text, html };
}

/** The owner's logo and button colours, as their emails show them. */
export function brandOf(user: User, origin: string, closed = false) {
  // A closed account's logo is already deleted.
  const { light } = brandTokens(user.brand_color), logo = user.logo_key && origin && !closed ? `${origin}/photos/${user.logo_key}` : undefined;
  return { logo, name: user.name, button: light["--primary"], text: light["--primary-foreground"] };
}

/** The emails for one thing that happened: to the guest, and to the owner when they have an address. */
export function buildMails(kind: Kind, c: Ctx): (Mail & { who: "guest" | "owner" | "with" })[] {
  const lang = c.b.guest_lang;
  if (!isLang(lang) || lang === "en") return inLang("en", () => mailsIn(kind, c));
  // The guest's in their language, the owner's in English.
  return [...inLang(lang, () => mailsIn(kind, c)).filter((m) => m.who !== "owner"), ...inLang("en", () => mailsIn(kind, c)).filter((m) => m.who === "owner")];
}

function mailsIn(kind: Kind, c: Ctx): (Mail & { who: "guest" | "owner" | "with" })[] {
  const { et, b } = c, user = c.hosts ? { ...c.user, name: nameList(c.hosts) } : c.user;
  const hour12 = ampm(user), origin = b.origin ?? "";
  const guestTz = b.guest_tz || user.timezone;
  const answers = b.answers.length ? [{ heading: say("Answers"), lines: b.answers.flatMap((a) => [a.question, "  " + a.answer]) }] : [];
  const site = c.site ?? origin, manageUrl = site + "/manage/" + MANAGE;
  // Guests can't move these themselves: the owner approves each time, others share it, or their moves are used up.
  const shared = Boolean(et.requires_approval) || et.seats > 1, fixed = shared || movesUsed(b);
  const change = fixed ? say("Cancel") : say("Move or cancel"), changeAt = () => fixed ? say("Cancel at {url}", { url: manageUrl }) : say("Move or cancel at {url}", { url: manageUrl });
  // A request isn't a meeting yet: the place and the link wait for the owner's approval.
  const guestWhere = kind === "requested" || kind === "handed" ? null : guestDetail(b.location ?? null, user.name) ?? (b.meet_url ? "Google Meet" : null);
  const run = c.run, alike = !run || run.every((m) => m.meet_url === b.meet_url);
  // Meetings with a link each have it on their own page and in the calendar file.
  const join = kind !== "requested" && kind !== "handed" && alike && b.meet_url && /^https:/.test(b.meet_url) ? { label: say("Join meeting"), url: b.meet_url } : undefined;
  const ownerWhere = kind === "handed" ? null : bookingNote(b.location ?? null, c.lead ?? user.name, b.guest_name);
  const mails: (Mail & { who: "guest" | "owner" | "with" })[] = [];
  // When the calendar already invited the guest, no file. A CalDAV event is only on the owner's calendar, so the guest still needs it.
  const invited = calendarInvites(b);
  const title = say("{event} with {name}", { event: et.title, name: user.name });
  // Outlook has invited the guest to each of its meetings by itself, so those stay out of the file.
  const files = run && kind === "booked" ? run.filter((m) => !isOutlook(m)) : [];
  const runFile = (forGuest: boolean): Mail["ics"] => files.length ? { method: "PUBLISH", body: icsFile("PUBLISH", c.env.APP_NAME, files.map((m) => ({
    uid: uidOf(m, origin), seq: m.ics_seq, start: m.start_utc, end: m.end_utc, summary: forGuest ? title : `${et.title} with ${b.guest_name}`,
    description: [forGuest ? guestDetail(m.location ?? null, user.name) : ownerWhere, forGuest ? changeAt() : ""].filter(Boolean).join("\n"),
    location: calendarWhere(m.location ?? null) ?? m.meet_url ?? undefined, organizer: user.email ? { name: user.name, email: user.email } : undefined })))} : undefined;
  const cal = (method: "REQUEST" | "CANCEL", forGuest: boolean): Mail["ics"] => run ? forGuest || !invited ? runFile(forGuest) : undefined : invited ? undefined : {
    method, body: ics({
      method, uid: `${b.id}@${new URL(origin || "https://localhost").host}`, seq: b.ics_seq ?? 0, start: b.start_utc, end: b.end_utc,
      summary: forGuest ? title : `${et.title} with ${b.guest_name}`,
      description: [forGuest ? guestWhere : ownerWhere, forGuest ? changeAt() : ""].filter(Boolean).join("\n"),
      location: calendarWhere(b.location ?? null) ?? b.meet_url ?? undefined,
      organizer: user.email ? { name: user.name, email: user.email } : undefined,
      attendee: { name: b.guest_name, email: b.guest_email }, app: c.env.APP_NAME,
    }),
  };

  const brand = brandOf(user, origin, c.closed);
  /** Each meeting's day and time, on a line of its own. */
  const times = (tz: string) => (run ?? [b]).map((m) => when(m.start_utc, m.end_utc, tz, hour12));
  const guest = (subject: string, title: string, intro: string, withManage: boolean, icsMethod?: "REQUEST" | "CANCEL", extra: Block[] = []) => {
    const ended = kind === "cancelled" || kind === "declined";
    const blocks: Block[] = [{ heading: et.title, lines: [...times(guestTz), ...(guestWhere ? [guestWhere] : [])], link: ended ? undefined : kind === "confirm" || kind === "release" ? { label: say("Confirm you're coming"), url: manageUrl } : join }, ...extra];
    if (!ended && !timed(kind)) blocks.push(...answers);
    if (kind === "declined") blocks.push(...reason);
    if (ended) blocks.push({ heading: say("Book again"), lines: [], link: { label: say("Book a new time"), url: withLang(site + "/" + (et.page ?? user.handle)) } });
    if (withManage) blocks.push({ heading: say("Need to change it?"), lines: [shared ? say("You can cancel from your booking page, then book another time.") : fixed ? say("You can cancel from the same page.") : say("You can move or cancel from your booking page.")], link: { label: change, url: manageUrl } });
    mails.push({ who: "guest", to: b.guest_email, subject, replyTo: user.email || undefined, ...render(title, intro, blocks, say("Sent for {name}. Reply to reach them.", { name: user.name }), brand), ...(c.asOwner ? { fromName: user.name } : {}), ics: icsMethod && cal(icsMethod, true) });
  };
  const owner = (subject: string, title: string, intro: string, icsMethod?: "REQUEST" | "CANCEL", extra: Block[] = []) => {
    if (!user.email) return;
    const blocks: Block[] = [{ heading: et.title, lines: [...times(user.timezone), ...(ownerWhere ? [ownerWhere] : [])], link: join },
      { heading: "Guest", lines: [b.guest_name, b.guest_email].filter(Boolean) }, ...(c.others?.length ? [{ heading: "Added by the guest", lines: c.others }] : []), ...extra, ...(kind === "cancelled" ? [] : answers)];
    const url = origin + "/dashboard#bookings";
    blocks.push(kind === "release" ? { heading: "Want to keep it?", lines: ["Choose Keep this meeting on the booking, or ask your guest."], link: { label: "Keep this meeting", url } }
      : { heading: "Your bookings", lines: [], link: { label: "Open your bookings", url } });
    mails.push({ who: "owner", to: user.email, subject, replyTo: b.guest_email || undefined, ...(kind === "email_failed" ? { replyTo: undefined, ...render(title, intro, blocks, "Replies to this email won't reach your guest.") } : render(title, intro, blocks, "Reply to reach your guest.")), ics: icsMethod && cal(icsMethod, false) });
  };

  const count = run?.length ?? 1, many = `${count} meetings`;
  const day = dated(b.start_utc, { weekday: "long", month: "long", day: "numeric", timeZone: guestTz }), host = { name: user.name }, both = { event: et.title, name: user.name };
  const deadline = (tz: string) => dated(b.release_at ?? 0, { weekday: "long", month: "long", day: "numeric", hour: "numeric", minute: "2-digit", hour12, timeZone: tz });
  const reason = c.reason ? [{ heading: say("Reason"), lines: [c.reason] }] : [];
  // Colleagues the guest added: their own mail and file, with no manage link or answers.
  if (kind === "booked" || kind === "moved" || kind === "cancelled") for (const to of c.others ?? []) {
    const off = kind === "cancelled", who = { guest: b.guest_name, name: user.name }, meetings = run ?? [b];
    const subject = kind === "moved" ? say("{event} with {name} has moved", both) : off ? say("{event} with {name} is cancelled", both) : say("{event} with {name} is booked", both);
    const heading = kind === "moved" ? say("Your meeting has moved") : off ? say("Your meeting is cancelled") : say("Your meeting is booked");
    const intro = kind === "moved" ? say("The meeting {guest} added you to is at its new time.", who) : off ? say("The meeting {guest} added you to is cancelled.", who) : say("{guest} added you to their meeting with {name}.", who);
    const method = off ? "CANCEL" as const : meetings.length > 1 ? "PUBLISH" as const : "REQUEST" as const;
    mails.push({ who: "with", to, subject, replyTo: user.email || undefined, ...(c.asOwner ? { fromName: user.name } : {}),
      ...render(heading, intro, [{ heading: et.title, lines: [...times(guestTz), ...(off || !guestWhere ? [] : [guestWhere])], link: off ? undefined : join }], say("Sent for {name}. Reply to reach them.", { name: user.name }), brand),
      ics: { method, body: icsFile(method, c.env.APP_NAME, meetings.map((m) => ({ uid: uidOf(m, origin), seq: m.ics_seq ?? 0, start: m.start_utc, end: m.end_utc, summary: title,
        description: guestDetail(m.location ?? null, user.name) ?? "", location: calendarWhere(m.location ?? null) ?? m.meet_url ?? undefined,
        organizer: user.email ? { name: user.name, email: user.email } : undefined, ...(method === "PUBLISH" ? {} : { attendee: { name: to, email: to } }) }))) } });
  }
  if (run && kind === "booked") {
    guest(say("{n} meetings of {event} with {name} are booked", { ...both, n: count }), say("Your meetings are booked"), `${say("You're booked with {name} for {n} meetings.", { ...host, n: count })}${files.length ? " " + say("Open the attached file to add them to your calendar.") : ""}`, true, "REQUEST");
    owner(`${many} booked by ${b.guest_name}`, "New bookings", `${b.guest_name} booked ${many} of ${et.title}.`, "REQUEST");
    return mails;
  }
  if (run && kind === "cancelled") {
    guest(say("{n} meetings of {event} with {name} are cancelled", { ...both, n: count }), say("Your meetings are cancelled"), c.by === "guest" ? say("These meetings are cancelled. You can book new times any time.") : say("{name} cancelled these meetings. You can book new times any time.", host), false, undefined,
      run.every(isOutlook) ? [] : [{ heading: say("Your calendar"), lines: [say("If you added these from our file, take them off your calendar too.")] }]);
    owner(`${b.guest_name} cancelled ${many}`, "Bookings cancelled", c.by === "guest" ? `${b.guest_name} cancelled ${many} of ${et.title}.` : `You cancelled ${many} of ${et.title} with ${b.guest_name}.`, undefined, reason);
    return mails;
  }
  switch (kind) {
    case "booked":
      guest(say("{event} with {name} is booked", both), say("Your meeting is booked"), say("You're booked with {name}.", host), true, "REQUEST");
      owner(`New booking from ${b.guest_name}`, "New booking", `${b.guest_name} booked ${et.title}.`, "REQUEST");
      break;
    case "requested":
      guest(say("You asked to book {event} with {name}", both), say("Your request is sent"), say("{name} will confirm it soon. You'll get an email either way.", host), true);
      owner(`${b.guest_name} asked to book ${et.title}`, "New request", `${b.guest_name} asked for ${et.title}. ${c.lead ? `${c.lead} can approve or decline it.` : "Approve or decline it in your bookings."}`);
      break;
    case "declined":
      guest(say("{event} with {name} wasn't confirmed", both), say("Your request was declined"), say("{name} can't make this time. You can ask for another time.", host), false);
      if (c.doer) owner(`${b.guest_name}'s request was declined`, "Request declined", `${c.doer} declined ${et.title} with ${b.guest_name}.`, undefined, reason);
      break;
    case "moved":
      guest(say("{event} with {name} has moved", both), say("Your meeting has moved"), c.handed ? say("Your meeting is at its new time, now with {name}.", host) : c.by === "guest" ? say("Your meeting is at its new time.") : say("{name} moved your meeting to a new time.", host), true, "REQUEST");
      owner(`${b.guest_name} moved their booking`, "Booking moved", c.by === "guest" ? `${b.guest_name} moved ${et.title} to a new time.` : `${c.doer ?? "You"} moved ${et.title} with ${b.guest_name}.`, "REQUEST");
      break;
    case "handed":
      owner(`${c.lead} has your meeting with ${b.guest_name} now`, "Someone else has this meeting", `${et.title} with ${b.guest_name} moved to a time you aren't free, so ${c.lead} has it now. Your old time is free again.`, "CANCEL");
      break;
    case "cancelled":
      // A closed account has no booking page left, and its owner gets no mail.
      if (c.closed) { guest(say("{event} with {name} is cancelled", both), say("Your meeting is cancelled"), say("{name} closed their booking account, so your meeting is cancelled.", host), false, "CANCEL");
        if (c.lead) owner(`${et.title} with ${b.guest_name} is cancelled`, "Booking cancelled", `${c.lead} closed their booking account, so ${et.title} with ${b.guest_name} is cancelled.`, "CANCEL");
        break; }
      guest(say("{event} with {name} is cancelled", both), say("Your meeting is cancelled"),
        c.by === "unconfirmed" ? say("We didn't hear from you, so your meeting is cancelled. You can book a new time any time.") : c.by === "guest" ? say("Your meeting is cancelled. You can book a new time any time.") : say("{name} cancelled your meeting. You can book a new time any time.", host), false, "CANCEL");
      if (c.by === "unconfirmed") owner(`${b.guest_name} didn't confirm`, "This time is free again", `${b.guest_name} didn't confirm ${et.title}, so the meeting is cancelled and people can book the time.`, "CANCEL");
      else owner(`${b.guest_name} cancelled`, "Booking cancelled", c.by === "guest" ? `${b.guest_name} cancelled ${et.title}.` : `${c.doer ?? "You"} cancelled ${et.title} with ${b.guest_name}.`, "CANCEL", reason);
      break;
    case "remind24":
      guest(say("Reminder, {event} with {name} is coming up", both), say("Your meeting is coming up"), say("A reminder of your meeting with {name} on {day}.", { ...host, day }), true);
      break;
    case "confirm":
      guest(say("Are you coming to {event} with {name}?", both), say("Are you coming?"), `${say("Let {name} know you'll be there on {day}.", { ...host, day })}${b.release_at ? " " + say("If we don't hear from you by {time}, your meeting may be cancelled.", { time: deadline(guestTz) }) : ""}`, false, undefined,
        [{ heading: say("Can't make it?"), lines: [fixed ? say("You can cancel from the same page.") : say("You can pick another time or cancel from the same page.")] }]);
      break;
    case "release":
      guest(say("Still coming to {event} with {name}?", both), say("Are you still coming?"), say("We haven't heard from you. Confirm by {time}, or your meeting will be cancelled.", { time: deadline(guestTz) }), false);
      owner(`${b.guest_name} hasn't confirmed`, "This time is about to be freed", `${b.guest_name} hasn't confirmed ${et.title}. If they don't by ${deadline(user.timezone)}, the meeting is cancelled and people can book the time.`);
      break;
    case "kept":
      owner(`${b.guest_name} hasn't confirmed`, "We kept your meeting", `${b.guest_name} hasn't confirmed ${et.title}. We couldn't be sure they were warned in time, so the meeting stays. Reach them another way, or cancel it yourself.`);
      break;
    case "email_failed":
      owner(`${b.guest_name}'s booking email didn't arrive`, "Your guest's email didn't arrive", `${b.guest_name} may not know when you're meeting. Check their address for a typo, or reach them another way.${invited ? " Your calendar sent its own invite, which may have reached them." : ""}`);
      break;
    case "remind1":
      guest(say("Reminder, {event} with {name} starts in an hour", both), say("Your meeting starts in an hour"), say("Your meeting with {name} starts soon.", host), true);
      break;
  }
  return mails;
}

/** Queues the emails for something that happened. The id makes a second call for the same thing do nothing. */
export async function notify(env: Env, kind: Kind, bookingId: string, extra: { by?: "owner" | "guest" | "unconfirmed"; reason?: string | null; origin?: string; closed?: boolean; scheduled?: number;
  /** Every booking it happened to at once, bookingId being the first. They share one email. */ run?: string[]; /** From the timer: the ics_seq of the change being told. */ of?: number; /** The admin who did it for the host. */ actor?: User; /** The host who had it, and their calendar event, when another took it over. */ from?: { user: User; event: string | null } } = {}) {
  // Webhooks hear about the same changes, whether or not emails are on. Reminders aren't changes. They all queue at once.
  const queued: unknown[] = [];
  if (extra.run) {
    // The email first: sent again it's dropped, so a run that's cut short here and finished later doesn't repeat it.
    queued.push(await queueMails(env, kind, bookingId, extra));
    for (const id of extra.run) queued.push(await tellHooks(env, kind, id, extra));
  } else queued.push(...await Promise.all([tellHooks(env, kind, bookingId, extra), queueMails(env, kind, bookingId, extra)]));
  // One that couldn't be queued keeps the booking's note, so the timer queues it again. What did get queued is not sent twice.
  if (queued.includes(false)) return;
  // A closing account marks its whole round at once: a query each would go over the free plan's count.
  const status = STATUS[kind];
  if (!status || extra.closed) return;
  // After the answer where there is one: nobody waits for this. The timer marks one meeting of a run and sees to the rest.
  const done = told(env, extra.of === undefined && extra.run ? extra.run : [bookingId], status, extra.of);
  if (env.waitUntil) env.waitUntil(done); else await done;
}

/** The status a booking has after each change that notes it's owed. */
const STATUS: Partial<Record<Kind, string>> = { booked: "confirmed", moved: "confirmed", requested: "pending", cancelled: "cancelled", declined: "declined" };

/** Both are queued, so nothing is owed, unless the booking has changed again since. One whose calendar change failed on the way (-2) gets its first retry. */
export const told = (env: Env, ids: string[], status: string, seq?: number) => env.DB.prepare(`UPDATE bookings SET calendar_retry_at = CASE WHEN calendar_tries = -2 THEN ?1 END, calendar_tries = CASE WHEN calendar_tries = -2 THEN 1 ELSE 0 END
  WHERE id IN (SELECT value FROM json_each(?2)) AND calendar_tries < 0 AND status = ?3 AND (?4 IS NULL OR ics_seq = ?4)`).bind(Date.now() + 300_000, JSON.stringify(ids), status, seq ?? null).run()
  .catch((e) => console.error("change not marked as told", ids[0], e));

/** The owner's webhooks. */
const tellHooks = (env: Env, kind: Kind, bookingId: string, extra: Parameters<typeof notify>[3] = {}) =>
  timed(kind) || kind === "kept" ? null : queueHooks(env, kind === "moved" ? "rescheduled" : kind as "booked", bookingId, extra.from?.user.id);

/** The "booked" mail once more, to the guest only and under its own key: for a join link made after they were told. */
export const mailLink = async (env: Env, ids: string[], mark: number) => { await queueMails(env, "booked", ids[0], ids.length > 1 ? { run: ids } : {}, mark); };

async function queueMails(env: Env, kind: Kind, bookingId: string, extra: Parameters<typeof notify>[3] = {}, linkOnly = 0) {
  try {
    // Kept even while emails are off, so reminders sent after they're turned on have full links.
    const keep = extra.origin ? [env.DB.prepare("UPDATE bookings SET origin = ? WHERE id = ? AND origin IS NULL").bind(extra.origin, bookingId)] : [];
    if (!emailOn(env)) return void (await keep[0]?.run());
    // One batch counts as one query, and a busy hour of reminders comes close to the limit on those.
    const of = (sql: string, ...more: string[]) => env.DB.prepare(sql).bind(bookingId, ...more);
    const [found, owners, types, guests] = (await env.DB.batch([
      ...keep,
      of("SELECT * FROM bookings WHERE id = ?"),
      of("SELECT * FROM users WHERE id = (SELECT user_id FROM bookings WHERE id = ?)"),
      of(TYPE_BY_ID.replace("e.id = ?", "e.id = (SELECT event_type_id FROM bookings WHERE id = ?)")),
      // A cancellation only goes to those who were told of the meeting.
      of(`SELECT g.email FROM booking_guests g WHERE g.booking_id = ?1 AND (?2 <> 'cancelled'
        OR EXISTS (SELECT 1 FROM emails e JOIN bookings x ON x.id = e.booking_id WHERE e.to_addr = g.email AND (x.id = ?1 OR x.series_id = (SELECT series_id FROM bookings WHERE id = ?1))))`, kind),
    ])).slice(keep.length);
    const b = found.results[0] as (Ctx["b"] & { answers: unknown; location: unknown; scheduled_at?: number | null; erased_at: number | null }) | undefined;
    // A deleted guest has nobody to write to.
    if (!b || b.erased_at) return;
    // Cancelled while the link was being made: no "booked" after the cancellation.
    if (linkOnly && (b as { status?: string }).status !== "confirmed") return;
    // The reminder was due for a time this booking has since moved from.
    if (extra.scheduled !== undefined && b.scheduled_at !== extra.scheduled) return;
    const user = owners.results[0] as User | undefined, et = types.results[0] as EventType | undefined;
    if (!user || !et) return;
    const booking = { ...b, answers: JSON.parse(String(b.answers ?? "[]")), location: JSON.parse(String(b.location ?? "null")) };
    // Each move bumps ics_seq and sets scheduled_at, so moving back to an earlier time still mails and reminds again.
    const key = kind === "moved" || kind === "email_failed" || kind === "kept" ? `${kind}:${b.id}:${b.ics_seq}` : timed(kind) ? `${kind}:${b.id}:${b.start_utc}:${b.scheduled_at}${kind === "release" ? ":" + b.release_at : ""}` : linkOnly ? `${kind}:${b.id}:${linkOnly}:link` : `${kind}:${b.id}`;
    const now = Date.now();
    const mates = et.mode === "collective" ? await matesOf(env.DB, b.id) : [];
    const { from, actor, run: ids, ...rest } = extra, did = actor ?? user, doer = (u: User) => did.id === u.id ? undefined : did.name;
    const run = ids && (await env.DB.prepare("SELECT id, start_utc, end_utc, calendar_event_id, meet_url, location, ics_seq FROM bookings WHERE id IN (SELECT value FROM json_each(?)) ORDER BY start_utc").bind(JSON.stringify(ids)).all<RunMeeting>()).results.map((m) => ({ ...m, location: JSON.parse(String(m.location ?? "null")) as RunMeeting["location"] }));
    const others = (guests.results as { email: string }[]).map((g) => g.email);
    const ctx = { others, site: await guestSite(env, user.id, b.origin ?? ""), run, env, et: typeFor(et, b), b: booking, ...rest, asOwner: await sendsAsOwner(env, user), handed: Boolean(from) };
    // Guests hear about everyone who joins. Each of the others gets the same news as the host who holds the booking, in their own time.
    const own = { ...ctx, user, doer: doer(user), hosts: extra.closed || !mates.length ? undefined : [user, ...mates].map((u) => u.name) }, theirs = (m: { who: string }) => m.who === "owner";
    // A host who takes a booking over reads it as a new one, and the one who had it hears where it went.
    const mails = [...(from ? [...buildMails(kind, own).filter((m) => !theirs(m)), ...buildMails("booked", own).filter(theirs)] : buildMails(kind, own)).map((m) => ({ ...m, id: m.who === "with" ? `${key}:with:${m.to}` : `${key}:${m.who}` })),
      ...(from ? buildMails("handed", { ...ctx, user: from.user, lead: user.name, b: { ...booking, calendar_event_id: from.event } }).filter(theirs).map((m) => ({ ...m, id: `${key}:${from.user.id}:owner` })) : []),
      ...(kind === "booked" || kind === "requested" || kind === "moved" || kind === "cancelled" || kind === "declined" ? mates.flatMap((u) => buildMails(kind, { ...ctx, user: u, lead: user.name, doer: doer(u) }).filter((m) => m.who === "owner").map((m) => ({ ...m, id: `${key}:${u.id}:owner` }))) : [])];
    await env.DB.batch(mails.filter((m) => !linkOnly || m.who === "guest").map(({ who, id, ...m }) =>
      env.DB.prepare("INSERT OR IGNORE INTO emails (id, booking_id, to_addr, mail, next_at, created_at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(id, b.id, m.to, JSON.stringify(m), now, now)));
    if (kind === "booked" || kind === "requested" || from) await warnLimit(env, user, b.id, b.origin ?? "");
    env.waitUntil?.(flush(env));
  } catch (e) {
    console.error("emails not queued", kind, bookingId, e);
    // A booking's own mails are queued again by queueMissed; a link mail has nobody to do that, so its caller hears of it.
    if (linkOnly) throw e;
    return false;
  }
}

/** Queues the emails of confirmed bookings that have none: the request died after booking, or queueing failed. Webhooks aren't sent again. */
export async function queueMissed(env: Env, now = Date.now()) {
  if (!emailOn(env)) return;
  // Only what was set in the last day, so turning emails on doesn't mail old bookings, and not in the last 2 minutes, while its request may still be working.
  // A repeating booking shares one email, held under whichever meeting was first.
  const rows = (await env.DB.prepare(`SELECT b.id, b.ics_seq, b.series_id FROM bookings b
    -- The + keeps it on the scheduled_at index: only the last day's rows, not every booking ahead.
    WHERE +b.status = 'confirmed' AND +b.start_utc > ?1 AND b.scheduled_at > ?1 - 86400000 AND b.scheduled_at <= ?1 - 120000 AND b.erased_at IS NULL
      AND NOT EXISTS (SELECT 1 FROM emails WHERE id = ${TIME_MAIL})
      AND (?2 OR b.origin IS NOT NULL) -- without either, the manage link would lead nowhere
      AND (b.series_id IS NULL OR b.ics_seq > 0 OR NOT EXISTS (SELECT 1 FROM emails m JOIN bookings x ON x.id = m.booking_id WHERE x.series_id = b.series_id AND m.id LIKE 'booked:%:guest'))
    ORDER BY b.scheduled_at, b.start_utc LIMIT 25`).bind(now, env.APP_URL ? 1 : 0).all<{ id: string; ics_seq: number; series_id: string | null }>()).results;
  const runs = new Set<string>();
  for (const r of rows) {
    const run = r.series_id && !r.ics_seq ? r.series_id : null;
    if (run && runs.has(run)) continue;
    const ids = run ? (await env.DB.prepare("SELECT id FROM bookings WHERE series_id = ? AND status = 'confirmed' ORDER BY start_utc").bind(run).all<{ id: string }>()).results.map((x) => x.id) : undefined;
    if (run) runs.add(run);
    await queueMails(env, r.ics_seq ? "moved" : "booked", ids?.[0] ?? r.id, { origin: env.APP_URL && new URL(env.APP_URL).origin, ...(ids && ids.length > 1 ? { run: ids } : {}) });
  }
}

/** Emails the owner when a new booking brings the month near its limit, and again when it's full. */
async function warnLimit(env: Env, user: User, bookingId: string, origin: string) {
  const w = user.email ? await limitWarning(env, user) : null;
  if (!w) return;
  const link = w.upgrade_url ? { label: "See plans", url: w.upgrade_url } : origin ? { label: "Open Settings", url: origin + "/dashboard#settings" } : undefined;
  const mail: Mail = { to: user.email, subject: w.title, ...render(w.title, w.text, link ? [{ heading: w.upgrade_url ? "Need more bookings?" : "Your plan", lines: [], link }] : [], "Bookings you already have aren't affected.") };
  // It belongs to the booking that set it off, as the outbox drops sent mail that has no booking.
  await env.DB.prepare("INSERT OR IGNORE INTO emails (id, booking_id, to_addr, mail, next_at, created_at) VALUES (?, ?, ?, ?, ?, ?)")
    .bind(w.key, bookingId, mail.to, JSON.stringify(mail), Date.now(), Date.now()).run();
}

// Waits double from 2 minutes up to an hour, so MAX_TRIES covers about a day of the provider being down.
// Mail it refuses outright (a bad address, say) won't get better, so that stops early and the owner hears sooner.
const MAX_TRIES = 30, MAX_REFUSED = 6, MAX_WAIT_MIN = 60;

/** A colleague's id ends in their address, which stays out of the log. */
const logged = (id: string) => id.replace(/:with:.*/, ":with");
/** The last mails of a closed account or a deleted guest leave no copy behind. */
const cleanUp = (env: Env, id: string) => env.DB.prepare("DELETE FROM emails WHERE id = ? AND status IN ('sent', 'failed') AND NOT EXISTS (SELECT 1 FROM bookings WHERE id = emails.booking_id AND erased_at IS NULL)").bind(id);

/** After this long, nothing newer goes ahead of a waiting mail. */
const OLDEST = 3 * DAY_MS;
/** What goes first when more is due than gets out, as after a day at the cap: the mail about the soonest meeting that hasn't
 * started. A mail with no meeting keeps its place by age, ahead of those, and so does a "moved" one: the old time may be
 * sooner than the new. The rest count as 3 days after they were made. */
const turn = (now: number) => `CASE WHEN emails.id LIKE 'moved:%' THEN created_at ELSE COALESCE((SELECT MIN(CASE WHEN b.start_utc > ${now} THEN b.start_utc ELSE emails.created_at + ${OLDEST} END, emails.created_at + ${OLDEST})
  FROM bookings b WHERE b.id = emails.booking_id), created_at) END`;

/** Sends what's due. Rows are claimed first, so two runs at once never send the same email.
 * stands: offerStands from waitlist.ts, which the scheduled run passes in. Offers are left waiting without it, since they're checked right before they go. */
export async function flush(env: Env, send: Sender = mailer(env), limit = 20, stands?: (env: Env, id: string, start: number) => Promise<boolean>) {
  const key = linkKey(env);
  if (!emailOn(env) || !key) return 0;
  const now = Date.now();
  const rows = (await env.DB.prepare(`UPDATE emails SET status = 'sending', next_at = ? WHERE id IN
      (SELECT id FROM emails WHERE status IN ('pending', 'sending') AND next_at <= ?${stands ? "" : " AND id NOT LIKE 'wait:%'"} ORDER BY ${turn(now)}, next_at LIMIT ?) RETURNING id, booking_id, mail, attempts, ${turn(now)} AS turn`)
    .bind(now + 10 * 60_000, now, limit).all<{ id: string; booking_id: string; mail: string; attempts: number; turn: number }>()).results
    // The database gives claimed rows back in any order, and the cap can stop a run halfway.
    .sort((a, b) => a.turn - b.turn);
  // Rows dealt with, refused ones too: the timer asks for another batch after a full one. Those held back for later don't count.
  let done = rows.length;
  for (const [i, r] of rows.entries()) {
    try {
      // A reminder is for one meeting time; skip it if the booking was cancelled or moved after it was queued.
      if (timed(r.id)) {
        const b = await env.DB.prepare("SELECT status, start_utc, scheduled_at, confirmed_for, release_at FROM bookings WHERE id = ?").bind(r.booking_id).first<{ release_at: number | null; status: string; start_utc: number; scheduled_at: number; confirmed_for: number | null }>();
        const last = r.id.startsWith("release"), asks = last || r.id.startsWith("confirm");
        // A meeting that has started needs no reminder. An owner's follow-up is meant for afterwards.
        const gone = b?.status !== "confirmed" || !r.id.replace(/:(guest|owner)$/, "").endsWith(`:${b.start_utc}:${b.scheduled_at}${last ? ":" + b.release_at : ""}`) || (asks && b.confirmed_for === b.start_utc);
        const late = !gone && (!r.id.startsWith("wf:") || r.id.split(":")[2] === "before_start") && b.start_utc <= now;
        if (gone || late) {
          // A confirm email that wasn't needed goes, so it can't read as one that failed.
          const why = late ? "Not sent: the meeting had already started" : "Not sent: the booking was cancelled or moved";
          await (asks ? env.DB.prepare("DELETE FROM emails WHERE id = ?").bind(r.id) : env.DB.prepare("UPDATE emails SET status = 'failed', error = ? WHERE id = ?").bind(why, r.id)).run();
          continue;
        }
      }
      // Only the guest's own mails get the link: owner-written text could hold the placeholder too.
      let m = JSON.parse(r.mail) as Mail;
      if (r.id.startsWith("wait:")) {
        const [, id, start] = r.id.split(":");
        if (!(await stands!(env, id, Number(start)))) {
          await env.DB.prepare("DELETE FROM emails WHERE id = ?").bind(r.id).run();
          continue;
        }
        m = JSON.parse(r.mail.replaceAll(LEAVE, await waitToken(key, id))) as Mail;
      } else
      if (r.id.endsWith(":guest")) {
        const token = await manageToken(key, r.booking_id), ics = m.ics;
        m = JSON.parse(r.mail.replaceAll(MANAGE, token)) as Mail;
        // A calendar file's folds can fall inside the placeholder, so it's unfolded, filled in and folded again.
        if (ics) m.ics = { ...ics, body: ics.body.replace(/\r\n /g, "").replaceAll(MANAGE, token).split("\r\n").map(fold).join("\r\n") };
      }
      // shortcut: the EMAIL binding takes no key against double sends, so a run that dies after send() and before the row is marked sends this again.
      const providerId = await send(m, r.id);
      // It went out: a failed mark leaves the row claimed, never pending, and a later retry reuses the key so the provider drops it.
      await env.DB.batch([env.DB.prepare("UPDATE emails SET status = 'sent', sent_at = ?, error = NULL, provider_id = ? WHERE id = ?").bind(Date.now(), providerId ?? null, r.id), cleanUp(env, r.id)])
        .catch((e) => console.error("email sent but not marked", logged(r.id), e));
      continue;
    } catch (e) {
      if (outOfCalls(e)) {
        // The rest would be refused too, so they all go back for the next run.
        await env.DB.prepare("UPDATE emails SET status = 'pending', next_at = ? WHERE status = 'sending' AND id IN (SELECT value FROM json_each(?))")
          .bind(now, JSON.stringify(rows.slice(i).map((x) => x.id))).run();
        done -= rows.length - i;
        break;
      }
      if (e instanceof Held) {
        done--;
        await env.DB.prepare("UPDATE emails SET status = 'pending', next_at = ?, error = ? WHERE id = ?").bind(e.until, e.message, r.id).run();
        continue;
      }
      const tries = r.attempts + 1, over = tries >= (new RegExp(`Resend (400|422)|Cloudflare (${FINAL})`).test(String(e)) ? MAX_REFUSED : MAX_TRIES);
      console.error("email not sent", logged(r.id), "try", tries, e);
      await env.DB.prepare("UPDATE emails SET status = ?, attempts = ?, next_at = ?, error = ? WHERE id = ?")
        .bind(over ? "failed" : "pending", tries, Date.now() + Math.min(2 ** tries, MAX_WAIT_MIN) * 60_000, String(e).slice(0, 300), r.id).run();
      if (over) await warnOwner(env, r.id, r.booking_id);
    }
    await cleanUp(env, r.id).run();
  }
  return done;
}

const PAGE = 25;
/** Reminders queued in one run. Each takes several queries, and a run that hits the database's limit would stop before sending; the rest go next run. */
const MAX_REMINDERS = 100;

/** Queues guest reminders and confirm emails that are due. Each reminder has its own id, so it goes out at most once per meeting time and move. */
export async function queueReminders(env: Env) {
  if (!emailOn(env)) return;
  const now = Date.now(), H = 3_600_000;
  // The confirm email stands in for the 24 hour reminder when both fall within an hour, whether it's gone out or is about to.
  const confirmDue = "e.confirm_hours IS NOT NULL AND b.confirmed_for IS NOT b.start_utc AND b.scheduled_at < b.start_utc - e.confirm_hours * 3600000";
  const replaced = `COALESCE(e.confirm_hours, 0) BETWEEN 23 AND 25 AND ((${confirmDue}) OR EXISTS (SELECT 1 FROM emails WHERE id = ${CONFIRM_MAIL}))`;
  // Only bookings whose reminder isn't queued yet, so each run does new work only. The email's id is its key.
  const due = (kind: "remind24" | "remind1", flag: string, lead: number, from: number) => env.DB.prepare(`SELECT b.id, b.scheduled_at FROM bookings b JOIN users u ON u.id = b.user_id JOIN event_types e ON e.id = b.event_type_id
      WHERE b.status = 'confirmed' AND b.start_utc > ? AND b.start_utc <= ? AND u.${flag} = 1 AND b.scheduled_at < b.start_utc - ?${kind === "remind24" ? ` AND NOT (${replaced})` : ""}
        AND NOT EXISTS (SELECT 1 FROM emails WHERE id = '${kind}:' || b.id || ':' || b.start_utc || ':' || b.scheduled_at || ':guest') ORDER BY b.start_utc LIMIT ${PAGE}`)
    .bind(from, now + lead, lead).all<{ id: string; scheduled_at: number }>().then((r) => r.results);
  const ask = () => env.DB.prepare(`SELECT b.id, b.scheduled_at FROM bookings b JOIN event_types e ON e.id = b.event_type_id
      WHERE b.status = 'confirmed' AND b.start_utc > ? AND b.start_utc <= ? AND b.start_utc <= ? + e.confirm_hours * 3600000 AND ${confirmDue}
        AND NOT EXISTS (SELECT 1 FROM emails WHERE id = ${CONFIRM_MAIL}) ORDER BY b.start_utc LIMIT ${PAGE}`)
    .bind(now + H, now + 72 * H, now).all<{ id: string; scheduled_at: number }>().then((r) => r.results);
  // Page until all come back short, so a busy hour reminds every guest, soonest first. The cap also stops a row that never queues from looping.
  for (let done = 0; done < MAX_REMINDERS;) {
    // 24 hours: due within the day ahead but not in the last hour, and only if booked more than a day before.
    const [day, hour, asks] = await Promise.all([due("remind24", "remind_24h", 24 * H, now + H), due("remind1", "remind_1h", H, now), ask()]);
    for (const r of hour) await notify(env, "remind1", r.id, { scheduled: r.scheduled_at });
    for (const r of asks) {
      // Without delivery results nothing can be freed, so no deadline is given.
      if (hearsBack(env)) await planRelease(env.DB, r.id, r.scheduled_at);
      await notify(env, "confirm", r.id, { scheduled: r.scheduled_at });
    }
    for (const r of day) await notify(env, "remind24", r.id, { scheduled: r.scheduled_at });
    if (Math.max(day.length, hour.length, asks.length) < PAGE) break;
    done += day.length + hour.length + asks.length;
  }
}
