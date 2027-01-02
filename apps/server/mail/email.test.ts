import { test } from "node:test";
import assert from "node:assert/strict";
import { buildMails, flush, ics, icsText, manageToken, notify, queueMissed, type Mail } from "./email.ts";
import { crashed } from "../rust/engine.ts";
import { setup } from "../test/owner.fake.ts";
import { readFileSync } from "node:fs";
import worker from "../index.ts";

const env = { APP_NAME: "booking" } as never;
const user = { id: "u1", handle: "sam", name: "Sam <Lee>", email: "sam@example.com", timezone: "Asia/Kolkata", welcome: "", hour12: 1, photo_key: null, remind_24h: 1, remind_1h: 1 };
const et = { id: "et1", user_id: "u1", slug: "chat", title: "Chat", minutes: 30, description: "", questions: [], location: null,
  buffer_before: 0, buffer_after: 0, min_notice: 0, max_days_ahead: 0, daily_cap: 0 };
const b = {
  id: "bk_1", event_type_id: "et1", user_id: "u1", start_utc: Date.UTC(2026, 11, 14, 5, 30), end_utc: Date.UTC(2026, 11, 14, 6, 0),
  guest_name: "Ana", guest_email: "ana@example.com", status: "confirmed", created_at: 0, guest_tz: "America/New_York", origin: "https://book.example.com",
  answers: [{ question: "Company", answer: "<script>alert(1)</script>" }], location: { kind: "in_person" as const, address: "1 Main St" }, ics_seq: 0,
};

test("booking emails go to both sides, in each one's timezone, with escaped answers and a text version", () => {
  const [g, o] = buildMails("booked", { env, user, et, b });
  assert.equal(g.to, "ana@example.com");
  assert.equal(o.to, "sam@example.com");
  assert.match(g.text, /December 14, 2026, 12:30 AM to 1:00 AM \(America\/New York time\)/);
  assert.match(o.text, /December 14, 2026, 11:00 AM to 11:30 AM \(Asia\/Kolkata time\)/);
  assert.match(g.text, /Meet at 1 Main St/);
  assert.match(g.text, /https:\/\/book\.example\.com\/manage\/%MANAGE_URL%/);
  assert.doesNotMatch(o.text, /manage\//);
  assert.match(g.html, /&#60;script&#62;alert\(1\)/);
  assert.doesNotMatch(g.html + o.html, /<script>/);
  assert.match(g.html, /Sam &#60;Lee&#62;/);
  assert.match(g.html, /^<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Your meeting is booked<\/title><\/head>/);
  assert.equal(g.replyTo, "sam@example.com");
  assert.equal(o.replyTo, "ana@example.com");
  for (const m of [g, o]) assert.doesNotMatch(m.subject, /:/);
  assert.equal(g.ics?.method, "REQUEST");
});

test("no calendar file when Google already sent the invite, and none for the owner without an email", () => {
  const mails = buildMails("booked", { env, user: { ...user, email: "" }, et, b: { ...b, calendar_event_id: "g1" } });
  assert.equal(mails.length, 1);
  assert.equal(mails[0].ics, undefined);
});

test("cancelling sends a cancel file with the reason to the owner, and reminders only go to the guest", () => {
  const [g, o] = buildMails("cancelled", { env, user, et, b: { ...b, ics_seq: 2 }, by: "guest", reason: "Ill" });
  assert.equal(g.ics?.method, "CANCEL");
  assert.match(g.ics!.body, /SEQUENCE:2/);
  assert.match(g.ics!.body, /STATUS:CANCELLED/);
  assert.match(o.text, /Reason\nIll/);
  assert.match(g.text, /Book a new time https:\/\/book\.example\.com\/sam/);
  const r = buildMails("remind1", { env, user, et, b });
  assert.equal(r.length, 1);
  assert.equal(r[0].to, "ana@example.com");
  assert.equal(r[0].ics, undefined);
});

test("calendar files escape text, use CRLF and fold long lines", () => {
  const body = ics({ method: "REQUEST", uid: "x@h", seq: 1, start: 0, end: 60_000, summary: "A, B; C", description: "line1\nline2 " + "é".repeat(60),
    attendee: { name: "Ana", email: "ana@example.com" }, app: "booking" });
  assert.match(body, /SUMMARY:A\\, B\\; C\r\n/);
  assert.match(body, /DTSTART:19700101T000000Z/);
  for (const line of body.split("\r\n")) assert.ok(new TextEncoder().encode(line).length <= 75, line);
  assert.match(body, /\r\n /);
});

test("a name with line breaks or quotes can't add lines to a calendar file", () => {
  const body = ics({ method: "REQUEST", uid: "x@h", seq: 1, start: 0, end: 60_000, summary: "s", description: "d",
    organizer: { name: 'Own\r\nURL:https://evil.example', email: "o@example.com" },
    attendee: { name: 'Bob"\r\nATTENDEE;CN=Boss:mailto:ceo@victim.example\r\nURL:https://evil.example', email: "bob@example.com" }, app: "booking" });
  const lines = body.replace(/\r\n /g, "").split("\r\n");
  assert.equal(lines.filter((l) => l.startsWith("ATTENDEE")).length, 1);
  assert.ok(!lines.some((l) => l.startsWith("URL")));
  assert.ok(lines.includes('ATTENDEE;CN="BobATTENDEE;CN=Boss:mailto:ceo@victim.exampleURL:https://evil.example";ROLE=REQ-PARTICIPANT:mailto:bob@example.com'));
});

test("manage tokens are stable per booking and different across bookings and keys", async () => {
  const a = await manageToken("key", "bk_1");
  assert.equal(a, await manageToken("key", "bk_1"));
  assert.notEqual(a, await manageToken("key", "bk_2"));
  assert.notEqual(a, await manageToken("other", "bk_1"));
  assert.match(a, /^[A-Za-z0-9_-]{32}$/);
});

test("a request tells both sides it waits for approval, with no invite yet, and a decline gives the reason and a way to book again", () => {
  const [g, o] = buildMails("requested", { env, user, et, b });
  assert.equal(g.subject, "You asked to book Chat with Sam <Lee>");
  assert.match(g.text, /will confirm it soon/);
  assert.equal(g.ics, undefined, "no calendar file until it's approved");
  assert.match(o.text, /Approve or decline it/);
  const [gm, om] = buildMails("requested", { env, user, et, b: { ...b, meet_url: "https://meet.google.com/abc-defg-hij" } });
  assert.doesNotMatch(gm.text + gm.html + om.html, /meet\.google\.com|Join meeting/, "no meeting link until it's approved");
  assert.doesNotMatch(gm.text, /1 Main St/, "no place until it's approved");
  const [d, ...rest] = buildMails("declined", { env, user, et, b, by: "owner", reason: "Away that week" });
  assert.equal(rest.length, 0, "the owner declined it, so only the guest hears");
  assert.match(d.text, /Away that week/);
  assert.match(d.text, /Book a new time/);
  assert.doesNotMatch(d.text, /Move or cancel/);
});

test("the manage link is filled in only for the guest, even when owner text holds the placeholder", async () => {
  const [g, o] = buildMails("booked", { env, user, et: { ...et, title: "%MANAGE_URL%" }, b });
  const rows = [{ id: "booked:bk_1:guest", booking_id: "bk_1", mail: JSON.stringify(g), attempts: 0 },
    { id: "booked:bk_1:owner", booking_id: "bk_1", mail: JSON.stringify(o), attempts: 0 }];
  const stmt = { bind: () => stmt, all: async () => ({ results: rows }), run: async () => ({}) };
  const sent: Mail[] = [];
  const n = await flush({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c", LINK_KEY: "secret", DB: { prepare: () => stmt, batch: async (all: any[]) => { for (const x of all) await x.run(); } } } as never, async (m) => { sent.push(m); });
  assert.equal(n, 2);
  const token = await manageToken("secret", "bk_1");
  assert.ok(sent[0].text.includes("/manage/" + token));
  assert.ok(!JSON.stringify(sent[1]).includes(token));
});

test("a sent email is never put back to pending when marking it sent fails, and each send carries the row id as its key", async () => {
  const [g] = buildMails("booked", { env, user, et, b });
  const runs: string[] = [];
  const DB = { prepare: (sql: string) => {
    const stmt = { bind: () => stmt, all: async () => ({ results: [{ id: "booked:bk_1:guest", booking_id: "bk_1", mail: JSON.stringify(g), attempts: 0 }] }),
      run: async () => { runs.push(sql); if (sql.includes("'sent'") && !sql.includes("DELETE")) throw new Error("D1 down"); return {}; } };
    return stmt;
  }, batch: async (all: any[]) => { for (const x of all) await x.run(); } };
  const keys: string[] = [];
  const n = await flush({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c", LINK_KEY: "secret", DB } as never, async (_m, key) => { keys.push(key); });
  assert.equal(n, 1);
  assert.deepEqual(keys, ["booked:bk_1:guest"]);
  assert.ok(!runs.some((q) => q.includes("attempts = ?")), "no retry is scheduled for a mail that went out");
});

test("a manage link is filled in even where the calendar file folds inside its placeholder", async () => {
  const { fold } = await import("./email.ts");
  for (let pad = 40; pad < 75; pad++) {
    const body = fold("DESCRIPTION:" + "x".repeat(pad) + " %MANAGE_URL% end") + "\r\n";
    let sent: any;
    const row = { id: "booked:b1:guest", booking_id: "b1", mail: JSON.stringify({ to: "g@example.com", subject: "s", text: "t", html: "h", ics: { method: "REQUEST", body } }), attempts: 0 };
    const db = { prepare: (sql: string) => ({ bind: () => ({ all: async () => ({ results: sql.startsWith("UPDATE emails SET status = 'sending'") ? [row] : [] }), run: async () => ({}), first: async () => null }) }), batch: async (all: any[]) => { for (const x of all) await x.run(); } };
    await flush({ DB: db, RESEND_API_KEY: "k", EMAIL_FROM: "a@example.com", LINK_KEY: "key" } as any, async (m) => { sent = m; });
    const flat = sent.ics.body.replace(/\r\n /g, "");
    assert.ok(flat.includes(await manageToken("key", "b1")) && !flat.includes("MANAGE_URL"), "pad " + pad);
    assert.ok(sent.ics.body.split("\r\n").every((l: string) => l.length <= 75));
  }
});

test("a lone carriage return in calendar text can't start a new line", () => {
  assert.equal(icsText("x\rATTENDEE:mailto:a@example.com\r\ny\nz\u0007"), "x\\nATTENDEE:mailto:a@example.com\\ny\\nz");
});

test("guest emails carry the owner's logo and button colour, and the owner's own email stays plain", () => {
  const me = { ...user, logo_key: "logo-u1/abc", brand_color: "#ffd400" };
  for (const kind of ["booked", "cancelled", "remind24", "confirm", "release"] as const) {
    const [g, o] = buildMails(kind, { env, user: me, et, b });
    assert.match(g.html, /<img src="https:\/\/book\.example\.com\/photos\/logo-u1\/abc" alt="Sam &#60;Lee&#62;"/, kind);
    if (o) assert.doesNotMatch(o.html, /<img|ffd400/, kind);
    assert.equal(g.fromName, undefined);
  }
  const plain = buildMails("booked", { env, user, et, b })[0].html, mine = buildMails("booked", { env, user: me, et, b })[0].html;
  assert.match(plain, /background:#036e74;color:#fff;/);
  assert.match(mine, /background:#[0-9a-f]{6};color:#ffffff;/);
  assert.doesNotMatch(mine, /background:#(036e74|ffd400)/, "yellow is darkened so the words show");
  assert.doesNotMatch(buildMails("cancelled", { env, user: me, et, b, closed: true })[0].html, /<img/, "a closed account's logo is gone");
  const [g, o] = buildMails("booked", { env, user: me, et, b, asOwner: true });
  assert.equal(g.fromName, "Sam <Lee>");
  assert.equal(o.fromName, undefined);
});

test("the sender's name can't change the address or add a header", async () => {
  const { senderLine } = await import("./email.ts");
  const from = "Booking <hi@book.example>";
  assert.equal(senderLine(from), from);
  assert.equal(senderLine(from, "Sam Lee"), '"Sam Lee" <hi@book.example>');
  assert.equal(senderLine("hi@book.example", "Sam"), '"Sam" <hi@book.example>');
  assert.equal(senderLine(from, 'Sam" <evil@example.com>\r\nBcc: x@example.com\\'), '"Sam evil@example.comBcc: x@example.com" <hi@book.example>');
  assert.equal(senderLine(from, '"<>\r\n'), from, "nothing left keeps the server's name");
});

test("a confirmed booking whose emails weren't queued gets them on the next run, once", async () => {
  const s = setup({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c", APP_URL: "https://book.test" }), ava = s.owner("ava");
  await s.call(ava, "create_event_type", { slug: "free", title: "Chat", minutes: 30 });
  const real = s.env.DB.prepare;
  s.env.DB.prepare = (sql: string) => { if (sql.startsWith("INSERT OR IGNORE INTO emails")) throw new Error("cut off"); return real(sql); };
  const b = await s.req("/api/book", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ handle: "ava", slug: "free", start: Math.ceil(Date.now() / 3_600_000) * 3_600_000 + 86_400_000, name: "Gia", email: "gia@example.com" }) });
  const { id } = (await b.json()) as { id: string };
  s.env.DB.prepare = real;
  assert.equal(s.mails(id, "booked").length, 0);
  // The background job, as the schedule runs it.
  const run = async () => { const jobs: Promise<unknown>[] = []; await worker.scheduled({} as never, s.env, { waitUntil: (p: Promise<unknown>) => jobs.push(p) } as never); await Promise.all(jobs); };
  await run();
  assert.equal(s.mails(id, "booked").length, 0, "the request that made it may still be working");
  s.raw.prepare("UPDATE bookings SET scheduled_at = scheduled_at - 300000").run();
  await run();
  await run();
  const mails = s.mails(id, "booked");
  assert.deepEqual(mails.map(([to]) => to), ["ava@example.com", "gia@example.com"]);
  assert.match(mails[1][1], /https:\/\/book\.test\/manage\//);
});

test("a guest who books as Rust stops still hears it's booked, and the emails go out later", async (t) => {
  t.mock.method(console, "error", () => {});
  const s = setup({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c", APP_URL: "https://book.test" }), ava = s.owner("ava");
  await s.call(ava, "create_event_type", { slug: "free", title: "Chat", minutes: 30 });
  const { prepare, batch } = s.env.DB;
  let queueing = false;
  s.env.DB.prepare = (sql: string) => { queueing ||= sql.startsWith("UPDATE bookings SET origin"); return prepare(sql); };
  s.env.DB.batch = (all: unknown[]) => { if (!queueing) return batch(all); setTimeout(crashed, 0, "for the test"); return new Promise(() => {}); };
  const start = Math.ceil(Date.now() / 3_600_000) * 3_600_000 + 86_400_000;
  const res = await s.req("/api/book", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ handle: "ava", slug: "free", start, name: "Gia", email: "gia@example.com" }) });
  Object.assign(s.env.DB, { prepare, batch });
  assert.equal(res.status, 201);
  const { id } = (await res.json()) as { id: string };
  assert.ok(queueing);
  assert.equal(s.mails(id, "booked").length, 0);
  s.raw.prepare("UPDATE bookings SET scheduled_at = scheduled_at - 300000").run();
  await queueMissed(s.env);
  assert.deepEqual(s.mails(id, "booked").map(([to]) => to), ["ava@example.com", "gia@example.com"]);
});

test("a busy hour's reminders all go out in time, not 100 every 5 minutes", async () => {
  const s = setup({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c", RESEND_API_URL: "https://mail.test" }), ava = s.owner("ava");
  await s.call(ava, "create_event_type", { slug: "free", title: "Chat", minutes: 30 });
  const type = s.raw.prepare("SELECT id FROM event_types WHERE slug = 'free'").get()!.id as string, start = Date.now() + 30 * 60_000;
  for (let i = 0; i < 250; i++) s.insert("bookings", { id: "bk_" + i, event_type_id: type, user_id: "ava", start_utc: start, end_utc: start + 1, guest_name: "Gia", guest_email: `g${i}@example.com`, created_at: 0, scheduled_at: 0 });
  // Every run the deployed schedule fires in one 5 minute stretch.
  const crons = [...readFileSync(new URL("../../../wrangler.toml", import.meta.url), "utf8").match(/^crons = (.*)$/m)![1].matchAll(/"([^"]+)"/g)].map((m) => m[1]);
  const realFetch = globalThis.fetch;
  globalThis.fetch = async () => Response.json({ id: "x" });
  try {
    for (let minute = 0; minute < 5; minute++) for (const cron of crons) {
      if (cron.startsWith("*/5") && minute) continue;
      const jobs: Promise<unknown>[] = [];
      await worker.scheduled({ cron } as never, s.env, { waitUntil: (p: Promise<unknown>) => jobs.push(p) } as never);
      await Promise.all(jobs);
    }
  } finally { globalThis.fetch = realFetch; }
  assert.equal(s.raw.prepare("SELECT COUNT(*) AS n FROM emails WHERE id LIKE 'remind1:%' AND status = 'sent'").get()!.n, 250);
});

test("mail waits out a long email outage, and a reminder isn't sent once its meeting started", async () => {
  const s = setup({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c" }), ava = s.owner("ava");
  await s.call(ava, "create_event_type", { slug: "free", title: "Chat", minutes: 30 });
  const type = s.raw.prepare("SELECT id FROM event_types WHERE slug = 'free'").get()!.id as string, t0 = Date.now(), H = 3_600_000;
  s.insert("bookings", { id: "bk_1", event_type_id: type, user_id: "ava", start_utc: t0 + H, end_utc: t0 + 2 * H, guest_name: "Gia", guest_email: "g@example.com", created_at: 0, scheduled_at: 0 });
  await notify(s.env, "booked", "bk_1");
  await notify(s.env, "remind1", "bk_1", { scheduled: 0 });
  const realNow = Date.now, sent: string[] = [];
  let now = t0, down = true;
  Date.now = () => now;
  try {
    // The provider is down for 6 hours; the job runs every 5 minutes.
    for (; now < t0 + 8 * H; now += 300_000) {
      down = now < t0 + 6 * H;
      await flush(s.env, async (_m, key) => { if (down) throw new Error("Resend 503"); sent.push(key); });
    }
  } finally { Date.now = realNow; }
  assert.deepEqual(sent.sort(), ["booked:bk_1:guest", "booked:bk_1:owner"]);
});

test("an email the provider refuses outright is given up on after a few tries", async () => {
  const s = setup({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c" });
  s.insert("emails", { id: "x:1:owner", booking_id: "bk_none", to_addr: "a@b.c", mail: "{}", next_at: 0, created_at: 0 });
  let tries = 0;
  for (let i = 0; i < 12; i++) { s.raw.prepare("UPDATE emails SET next_at = 0").run(); await flush(s.env, async () => { tries++; throw new Error("Resend 422 bad address"); }); }
  assert.equal(tries, 6);
});

test("one failing background step doesn't stop the ones after it", async () => {
  const s = setup({ RESEND_API_KEY: "k", EMAIL_FROM: "a@b.c" }), ava = s.owner("ava");
  await s.call(ava, "create_event_type", { slug: "free", title: "Chat", minutes: 30 });
  const type = s.raw.prepare("SELECT id FROM event_types WHERE slug = 'free'").get()!.id as string, start = Date.now() + 30 * 60_000;
  s.insert("bookings", { id: "bk_1", event_type_id: type, user_id: "ava", start_utc: start, end_utc: start + 1, guest_name: "Gia", guest_email: "g@example.com", created_at: 0, scheduled_at: 0 });
  // An early step, declining requests nobody answered, fails.
  const real = s.env.DB.prepare, realFetch = globalThis.fetch;
  s.env.DB.prepare = (sql: string) => { if (sql.startsWith("UPDATE bookings SET status = 'declined'")) throw new Error("broken step"); return real(sql); };
  globalThis.fetch = async () => Response.json({ id: "x" });
  try {
    const jobs: Promise<unknown>[] = [];
    await worker.scheduled({} as never, s.env, { waitUntil: (p: Promise<unknown>) => jobs.push(p) } as never);
    await Promise.all(jobs);
  } finally { globalThis.fetch = realFetch; }
  assert.deepEqual(s.mails("bk_1", "remind1").map(([to]) => to), ["g@example.com"]);
});

test("a guest with no moves left is offered cancelling only", () => {
  for (const kind of ["moved", "confirm"] as const) {
    const [g] = buildMails(kind, { env, user, et: { ...et, seats: 1 }, b: { ...b, moves_left: 0 }, by: "guest" });
    assert.match(g.text, /You can cancel from the same page\./, kind);
    assert.doesNotMatch(g.text + (g.ics?.body ?? ""), /Move or cancel|pick another time|You can move/, kind);
  }
  const [g] = buildMails("moved", { env, user, et: { ...et, seats: 1 }, b: { ...b, moves_left: 1 }, by: "guest" });
  assert.match(g.text, /You can move or cancel from your booking page\./);
});
