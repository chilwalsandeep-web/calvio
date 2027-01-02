import { changed } from "../test/d1.fake.ts";
import { test } from "node:test";
import { platformFake } from "../test/platform.fake.ts";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import worker from "../index.ts";
import { deleteAccount, exportData } from "../account/account.ts";
import { eraseGuest, findGuest } from "../account/erase.ts";
import { tidyForms } from "./forms.ts";
import { runTool } from "../assistant/mcp.ts";
import { csv } from "../../web/ui/csv.ts";

const DAY = 86_400_000, OK = { confirm: true };
const FORM = {
  slug: "start", title: "Tell us <b>more</b>",
  fields: [
    { id: "q_name", kind: "short", label: "Name", required: true }, { id: "q_mail", kind: "email", label: "Work email", required: true },
    { id: "q_size", kind: "number", label: "Team size", required: true, min: 1 }, { id: "q_goal", kind: "long", label: "Goal" }, { id: "q_plan", kind: "choice", label: "Plan", options: ["Starter", "Pro"] },
  ],
  rules: [
    { when: [{ field: "q_mail", op: "free_email" }], then: { kind: "disqualify", text: "We only work with companies." } },
    { when: [{ field: "q_size", op: "between", min: 50 }], then: { kind: "event", event_type_id: "ava_a" } },
    { match: "any", when: [{ field: "q_plan", op: "is", value: "pro" }], then: { kind: "url", url: "https://owner.example/pro?x=1#top" } },
  ],
  fallback: { kind: "message", text: "Thanks, read our guide." },
};
const BIG = { q_name: "Gia Rossi", q_mail: "Gia@Acme.example", q_size: "80", q_goal: "Less <script>admin" };

function setup(over: Record<string, unknown> = {}) {
  const raw = new DatabaseSync(":memory:"), dir = join(import.meta.dirname, "../migrations");
  for (const f of readdirSync(dir).sort()) raw.exec(readFileSync(join(dir, f), "utf8"));
  const stmt = (sql: string, args: unknown[] = []): any => ({
    bind: (...a: unknown[]) => stmt(sql, a),
    first: async () => (raw.prepare(sql).get as Function)(...args) ?? null,
    all: async () => ({ results: (raw.prepare(sql).all as Function)(...args) }),
    run: async () => ({ meta: { changes: changed(raw, sql, args) } }),
    inBatch() { return /^\s*SELECT/i.test(sql) ? this.all() : this.run(); },
  });
  // No email key: forms work with emails off.
  const env: any = { DB: { prepare: (sql: string) => stmt(sql), batch: async (s: any[]) => { const out = []; for (const x of s) out.push(await x.inBatch()); return out; } },
    APP_NAME: "booking", LINK_KEY: "link-key", origin: "https://book.test", ...over };
  const insert = (table: string, row: Record<string, any>) => raw.prepare(`INSERT INTO ${table} (${Object.keys(row)}) VALUES (${Object.keys(row).map(() => "?")})`).run(...Object.values(row));
  const owner = (id: string) => {
    insert("users", { id, handle: id, name: "Ava Lee", email: id + "@example.com", timezone: "UTC" });
    insert("event_types", { id: id + "_a", user_id: id, slug: "a", title: "Intro", minutes: 30, questions: JSON.stringify([{ id: "q_g", kind: "long", label: "goal", required: true }]) });
    for (let d = 0; d < 7; d++) insert("availability", { user_id: id, weekday: d, start_min: 0, end_min: 1440 });
    return raw.prepare("SELECT * FROM users WHERE id = ?").get(id) as any;
  };
  const call = (u: any, tool: string, args: Record<string, unknown> = {}) => runTool(env, u, tool, /^(create|update)_form$/.test(tool) ? { confirm: true, ...args } : args, false) as Promise<any>;
  let n = 0;
  const http = (path: string, body?: unknown, ip = "2.2.2." + ++n) => worker.fetch!(new Request("https://book.test" + path, { headers: { "cf-connecting-ip": ip, "content-type": "application/json" }, ...(body === undefined ? {} : { method: "POST", body: typeof body === "string" ? body : JSON.stringify(body) }) }) as any, env, { waitUntil() {}, passThroughOnException() {} } as any) as Promise<Response>;
  const send = async (answers: object, more: object = {}, ip?: string) => { const r = await http("/api/form", { handle: "ava", slug: "start", answers, ...more }, ip); return { status: r.status, body: (await r.json()) as any }; };
  const start = (d: number) => Math.floor(Date.now() / DAY) * DAY + d * DAY + 10 * 3_600_000;
  const book = async (r: string | undefined, d = 2, email = "gia@acme.example") => { const res = await http("/api/book", { handle: "ava", slug: "a", start: start(d), name: "Gia Rossi", email, answers: { q_g: "My own words" }, form_response: r }); return { status: res.status, body: (await res.json()) as any }; };
  const row = (sql: string, ...a: any[]) => raw.prepare(sql).get(...a) as any;
  return { raw, env, insert, owner, call, http, send, book, row };
}
const refused = (p: Promise<unknown>, message: RegExp, status = 400) => assert.rejects(p, (e: any) => { assert.match(e.message, message); assert.equal(e.status, status); return true; });
const rid = (url: string) => new URL(url, "https://book.test").searchParams.get("r")!;

test("a form is made, changed and deleted, only by its owner", async () => {
  const s = setup(), ava = s.owner("ava"), bo = s.owner("bo");
  const f = await s.call(ava, "create_form", FORM);
  assert.deepEqual([f.url, f.active, f.rules[0].match, f.fields.length], ["https://book.test/ava/form/start", true, "all", 5]);
  await refused(s.call(ava, "create_form", FORM), /already used/);
  await refused(s.call(bo, "create_form", FORM), /event type that isn't there/);
  for (const [tool, args] of [["update_form", { title: "x" }], ["delete_form", OK], ["test_form", { answers: BIG }]] as const) await refused(s.call(bo, tool, { id: f.id, ...args }), /No such form/, 404);
  await refused(s.call(bo, "list_form_responses", { form_id: f.id }), /No such form/, 404);
  assert.equal((await s.call(ava, "get_embed_code", { form_id: f.id })).path, "/ava/form/start");

  await s.send(BIG);
  const ask = await s.call(ava, "delete_form", { id: f.id });
  assert.equal(ask.delete_form.responses, 1);
  assert.equal(s.row("SELECT COUNT(*) AS n FROM form_responses").n, 1, "nothing goes without a yes");
  assert.equal((await s.call(ava, "delete_form", { id: f.id, ...OK })).deleted, true);
  assert.equal(s.row("SELECT (SELECT COUNT(*) FROM forms) + (SELECT COUNT(*) FROM form_responses) AS n").n, 0);
});

test("a form that can't work is refused", async () => {
  const s = setup(), ava = s.owner("ava");
  const bad = async (over: object, why: RegExp) => refused(s.call(ava, "create_form", { ...FORM, ...over }), why);
  const rule = (c: object, then: object = FORM.fallback) => ({ rules: [{ when: [c], then }] });
  await bad({ fields: Array(11).fill({ kind: "short", label: "x" }) }, /up to 10/);
  await bad({ fields: [], rules: [] }, /at least one question/);
  await bad({ fields: [{ kind: "toString", label: "x" }] }, /kind must be/);
  await bad({ fields: [{ kind: "short", label: "x".repeat(201) }], rules: [] }, /up to 200/);
  await bad({ fields: [{ kind: "number", label: "n", min: 5, max: 1 }], rules: [] }, /above the largest/);
  await bad({ rules: Array(31).fill(FORM.rules[0]) }, /up to 30/);
  await bad({ rules: [{ when: Array(11).fill(FORM.rules[0].when[0]), then: FORM.fallback }] }, /1 to 10 checks/);
  await bad({ rules: [{ when: [], then: FORM.fallback }] }, /1 to 10 checks/);
  await bad(rule({ field: "q_none", op: "is", value: "x" }), /isn't on the form/);
  await bad(rule({ field: "q_size", op: "contains", value: "1" }), /can be checked with/);
  await bad(rule({ field: "q_plan", op: "is", value: "Gold" }), /isn't one of the choices/);
  await bad(rule({ field: "q_size", op: "between" }), /smallest number, a largest or both/);
  await bad(rule({ field: "q_mail", op: "email_domain", value: ["not a domain"] }), /isn't an email domain/);
  for (const [url, why] of [["http://owner.example", /https/], ["https://10.0.0.1/", /IP address/], ["https://localhost/", /public internet/], ["https://book.test/x", /this service/], ["javascript:alert(1)", /https/]] as const) await bad({ fallback: { kind: "url", url } }, why);
  await bad({ fallback: { kind: "message", text: " " } }, /Write the message/);
  await bad({ fallback: undefined }, /must go to/);
  // An event type still can't ask for the kinds only forms have.
  await refused(s.call(ava, "update_event_type", { id: "ava_a", questions: [{ kind: "email", label: "x" }] }), /short, long, phone, choice or many/);
});

test("a number too large to hold is refused, not taken for no limit", async () => {
  const s = setup(), ava = s.owner("ava"), huge = JSON.parse("1e999");
  await refused(s.call(ava, "create_form", { ...FORM, rules: [{ when: [{ field: "q_size", op: "between", min: 1, max: huge }], then: FORM.fallback }] }), /smallest number, a largest or both/);
});

test("answers lead to an event type, a page, a message or a polite no, and Try it says the same", async () => {
  const s = setup(), ava = s.owner("ava"), f = await s.call(ava, "create_form", FORM);
  const to = async (answers: object) => [(await s.send(answers)).body, (await s.call(ava, "test_form", { id: f.id, answers }))];
  const [big, tried] = await to(BIG);
  assert.match(big.url, /^\/ava\/a\?r=fr_/);
  assert.deepEqual([tried.matched_rule, tried.goes_to.event_title], [2, "Intro"]);
  assert.deepEqual(await to({ ...BIG, q_mail: "sample-guest-q7x@gmail.com" }), [{ message: "We only work with companies." }, { matched_rule: 1, goes_to: { kind: "disqualify", text: "We only work with companies." } }]);
  assert.deepEqual((await to({ ...BIG, q_size: "3", q_plan: "Pro" }))[0], { url: "https://owner.example/pro?x=1#top", outside: true });
  assert.deepEqual(await to({ ...BIG, q_size: "3" }), [{ message: "Thanks, read our guide." }, { matched_rule: null, goes_to: FORM.fallback }]);
  assert.equal(s.row("SELECT COUNT(*) AS n FROM form_responses").n, 4, "Try it stores nothing");

  // Answers join an outside address only when the owner asked for it, and long ones never do.
  const rules = structuredClone(FORM.rules) as any; rules[2].then.pass_answers = true;
  await s.call(ava, "update_form", { id: f.id, rules });
  assert.equal((await s.send({ ...BIG, q_size: "3", q_plan: "Pro" })).body.url, "https://owner.example/pro?x=1&Name=Gia+Rossi&Work+email=Gia%40Acme.example&Team+size=3&Plan=Pro#top");

  for (const [a, why] of [[{ ...BIG, q_name: "" }, /answer "Name"/], [{ ...BIG, q_mail: "nope" }, /valid email/], [{ ...BIG, q_size: "0" }, /at least 1/], [{ ...BIG, q_size: "1e3" }, /Enter a number/], [{ ...BIG, q_plan: "Gold" }, /choices/]] as const) {
    const r = await s.send(a);
    assert.equal(r.status, 400); assert.match(r.body.error, why);
  }
  // A deleted event type sends its visitors to the last step, and the owner is told.
  await s.call(ava, "delete_event_type", { id: "ava_a", ...OK });
  assert.deepEqual((await s.send(BIG)).body, { message: "Thanks, read our guide." });
  assert.equal((await s.call(ava, "list_forms"))[0].deleted_event_types, 1);
  assert.equal((await s.call(ava, "update_form", { id: f.id, title: "New" })).title, "New", "it can still be renamed");
  await s.call(ava, "update_form", { id: f.id, active: false });
  assert.equal((await s.send(BIG)).status, 404);
  assert.equal((await s.http("/ava/form/start")).status, 404);
});

test("the answers go into the booking once, and only where the form led", async () => {
  const s = setup(), ava = s.owner("ava"); s.owner("bo");
  await s.call(ava, "create_form", FORM);
  const { url } = (await s.send(BIG)).body, r = rid(url);
  const page = await s.http(url), html = await page.text();
  assert.deepEqual([page.headers.get("cache-control"), page.headers.get("referrer-policy")], ["no-store", "no-referrer"]);
  assert.match(html, /name="name" [^>]*value="Gia Rossi"/); assert.match(html, /value="Gia@Acme.example"/);
  assert.ok(html.includes('"given":{"q_g":"Less \\u003cscript>admin"}'), "the question with the same words is filled in, safely");
  assert.ok(!(await (await s.http("/bo/a?r=" + r)).text()).includes("Gia"), "nobody else's page shows them");

  const done = await s.book(r);
  assert.equal(done.status, 201);
  const [b] = await s.call(ava, "list_bookings");
  assert.equal(b.form, FORM.title);
  // The guest's last word on a question both asked, then what only the form asked. The name and email aren't said twice.
  assert.deepEqual(b.answers, [{ question: "goal", answer: "My own words" }, { question: "Team size", answer: "80" }]);
  assert.equal(s.row("SELECT booking_id AS b FROM form_responses").b, done.body.id);

  const plain = async (id: string | undefined, d: number) => { const x = await s.book(id, d); assert.equal(x.status, 201, "the booking itself always goes through"); return JSON.parse(s.row("SELECT answers FROM bookings WHERE id = ?", x.body.id).answers).length; };
  assert.equal(await plain(r, 3), 1, "used already");
  const old = rid((await s.send(BIG)).body.url);
  s.raw.prepare("UPDATE form_responses SET created_at = ? WHERE id = ?").run(Date.now() - 25 * 3_600_000, old);
  assert.equal(await plain(old, 4), 1, "over a day old");
  const theirs = rid((await s.send(BIG)).body.url);
  s.raw.prepare("UPDATE form_responses SET user_id = 'bo' WHERE id = ?").run(theirs);
  assert.equal(await plain(theirs, 5), 1, "another owner's");
  assert.equal(s.row("SELECT COUNT(*) AS n FROM form_responses WHERE booking_id IS NOT NULL").n, 1);
});

test("the owner sees who answered, who booked and who didn't", async () => {
  const s = setup(), ava = s.owner("ava"), f = await s.call(ava, "create_form", FORM);
  await s.book(rid((await s.send(BIG)).body.url));
  await s.send({ ...BIG, q_mail: "sample-guest-q7x@gmail.com" }); await s.send({ ...BIG, q_size: "3" });
  const list = async (show?: string) => (await s.call(ava, "list_form_responses", { form_id: f.id, show })).map((r: any) => r.outcome).sort();
  assert.deepEqual([await list(), await list("booked"), await list("not_booked"), await list("disqualified")], [["disqualified", "event", "message"], ["event"], ["message"], ["disqualified"]]);
  await refused(s.call(ava, "list_form_responses", { form_id: f.id, show: "constructor" }), /show must be/);
  assert.deepEqual((await s.call(ava, "list_forms"))[0].this_month, { responses: 3, booked: 1 });
  for (let i = 0; i < 49; i++) s.insert("form_responses", { id: "fr_" + i, form_id: f.id, user_id: "ava", answers: "[]", outcome: "message", created_at: i });
  assert.deepEqual([(await list()).length, (await s.call(ava, "list_form_responses", { form_id: f.id, offset: 50 })).length], [50, 2]);
});

test("scripts are held back, and the page shows nothing as HTML", async (t) => {
  // The limits count by the clock's minute, so the clock stands still.
  const at = Date.now();
  t.mock.method(Date, "now", () => at);
  const s = setup(), ava = s.owner("ava"); await s.call(ava, "create_form", FORM);
  const html = await (await s.http("/ava/form/start?embed=1")).text();
  assert.ok(html.includes("Tell us &#60;b&#62;more") && !html.includes("<b>more"));
  assert.ok(!html.includes("We only work with companies"), "the page doesn't give the rules away");
  assert.deepEqual(await s.send(BIG, { leave_empty: "https://spam.example" }), { status: 200, body: { message: "Thanks for your answers." } });
  assert.equal(s.row("SELECT COUNT(*) AS n FROM form_responses").n, 0);
  assert.equal((await s.http("/api/form", JSON.stringify({ x: "y".repeat(70_000) }))).status, 413);
  // 21, since the minute may turn over once in between: ten of either side pass, never eleven.
  const codes: number[] = [];
  for (let i = 0; i < 21; i++) codes.push((await s.send({}, {}, "9.9.9.9")).status);
  assert.ok(codes.slice(0, 10).every((c) => c === 400) && codes.includes(429), codes.join());
  s.env.TURNSTILE_SITE_KEY = "site"; s.env.TURNSTILE_SECRET = "secret";
  const real = globalThis.fetch;
  globalThis.fetch = (async () => Response.json({ success: false })) as any;
  try { assert.equal((await s.send(BIG)).status, 403); } finally { globalThis.fetch = real; }
});

test("past the monthly cap visitors are still sent on, with nothing kept", async () => {
  const s = setup(), ava = s.owner("ava"), f = await s.call(ava, "create_form", FORM);
  s.raw.prepare(`WITH RECURSIVE c(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM c WHERE i < 5000) INSERT INTO form_responses (id, form_id, user_id, answers, outcome, created_at) SELECT 'x' || i, ?, 'ava', '[]', 'message', ? FROM c`).run(f.id, Date.now());
  assert.deepEqual((await s.send(BIG)).body, { url: "/ava/a" });
  assert.equal(s.row("SELECT COUNT(*) AS n FROM form_responses").n, 5000);
});

test("webhooks hear about a form only when they asked to, and a booking names its answers", async () => {
  const s = setup(), ava = s.owner("ava"); await s.call(ava, "create_form", FORM);
  s.insert("webhooks", { id: "w1", user_id: "ava", url: "https://a.example", events: '["form_submitted","booked"]', secret: "s", created_at: 0 });
  s.insert("webhooks", { id: "w2", user_id: "ava", url: "https://b.example", events: '["cancelled"]', secret: "s", created_at: 0 });
  const r = rid((await s.send(BIG)).body.url), done = await s.book(r);
  const got = (s.raw.prepare("SELECT webhook_id, event, payload FROM webhook_deliveries ORDER BY rowid").all() as any[]).map((d) => ({ ...d, payload: JSON.parse(d.payload) }));
  assert.deepEqual(got.map((d) => [d.webhook_id, d.event]), [["w1", "form_submitted"], ["w1", "booked"]]);
  assert.deepEqual([got[0].payload.form.slug, got[0].payload.response.id, got[0].payload.response.outcome, got[0].payload.response.answers[0].answer], ["start", r, "event", "Gia Rossi"]);
  assert.equal(got[1].payload.booking.form_response_id, r);
  assert.ok(!JSON.stringify(got).includes(new URL(done.body.manage_url).pathname));
});

test("the plan's limit stops one more open form, and nothing already open", async () => {
  const s = setup({ ACCOUNT_URL: "https://account.test", PLATFORM: platformFake("https://account.test") });
  s.owner("ava");
  s.raw.prepare("UPDATE users SET plan_json = ?, plan_at = ? WHERE id = 'ava'").run(JSON.stringify({ name: "Test", limits: { routing_forms: 1 }, upgrade_url: null }), Date.now());
  const ava = s.row("SELECT * FROM users WHERE id = 'ava'"), one = await s.call(ava, "create_form", FORM);
  await refused(s.call(ava, "create_form", { ...FORM, slug: "two" }), /allows 1 routing form/, 402);
  await s.call(ava, "update_form", { id: one.id, active: false });
  await s.call(ava, "create_form", { ...FORM, slug: "two" });
  await refused(s.call(ava, "update_form", { id: one.id, active: true }), /allows 1 routing form/, 402);
  assert.equal((await s.call(ava, "update_form", { id: one.id, title: "Renamed" })).title, "Renamed");
});

test("answers leave with the guest, the account and age, and the export has them all", async () => {
  const s = setup(), ava = s.owner("ava"), f = await s.call(ava, "create_form", FORM);
  s.insert("webhooks", { id: "w1", user_id: "ava", url: "https://a.example", events: '["form_submitted"]', secret: "s", created_at: 0 });
  // One booked under another email, one that never booked, and somebody else's.
  await s.book(rid((await s.send({ ...BIG, q_mail: "desk@acme.example" })).body.url));
  await s.send({ ...BIG, q_size: "3" }); await s.send({ ...BIG, q_mail: "other@acme.example" });
  const data = await exportData(s.env, ava);
  assert.deepEqual([data.forms.length, data.form_responses.length, data.forms[0].fields.length], [1, 3, 5]);
  assert.equal((await findGuest(s.env, ava, "gia@acme.example")).form_answers, 2);
  assert.equal((await eraseGuest(s.env, ava, { email: "gia@acme.example", bookings: 1 }) as any).form_answers, 2);
  assert.deepEqual(s.raw.prepare("SELECT answers FROM form_responses").all().map((r: any) => JSON.parse(r.answers)[1].answer), ["other@acme.example"]);
  assert.ok(!(s.raw.prepare("SELECT payload FROM webhook_deliveries").all() as any[]).some((d) => /gia@|desk@/i.test(d.payload)), "waiting webhooks don't carry them either");

  const now = Date.now(), add = (id: string, age: number, booking_id: string | null = null) => s.insert("form_responses", { id, form_id: f.id, user_id: "ava", answers: "[]", outcome: "event", booking_id, created_at: now - age * DAY });
  add("old", 181); add("new", 179); add("kept", 400, s.row("SELECT id FROM bookings").id);
  const left = () => (s.raw.prepare("SELECT id FROM form_responses WHERE answers = '[]' ORDER BY id").all() as any[]).map((r) => r.id);
  await tidyForms(s.env); assert.deepEqual(left(), ["kept", "new"]);
  await tidyForms({ ...s.env, FORM_RETENTION_DAYS: "30" }); assert.deepEqual(left(), ["kept"]);
  for (let i = 0; i < 501; i++) add("m" + i, 200);
  await tidyForms(s.env); assert.equal(left().length, 2, "500 at a time");

  await deleteAccount(s.env, ava);
  assert.equal(s.row("SELECT (SELECT COUNT(*) FROM forms) + (SELECT COUNT(*) FROM form_responses) AS n").n, 0);
});

test("a spreadsheet of answers can't run anything, and keeps phone numbers and commas", () => {
  assert.equal(csv([["Name", "Phone"], ["=HYPERLINK(\"x\")", "+1 415 555 0123"], ["@a", "-5"], ["Lee, Ava\nPune", "+1+cmd"]]),
    '\ufeffName,Phone\r\n"\'=HYPERLINK(""x"")",+1 415 555 0123\r\n\'@a,-5\r\n"Lee, Ava\nPune",\'+1+cmd\r\n');
});
