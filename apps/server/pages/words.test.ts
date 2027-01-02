import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { flush, queueReminders } from "../mail/email.ts";
import { bookingPage, joinPage, managePage } from "./page.ts";
import { DAY, HOUR, refused, setup } from "../test/owner.fake.ts";
import { fromHeader, inLang, isLang, langsOn, LANGS, LISTS, READ, resay, say, scriptWords, voiceFor, type Lang } from "./words.ts";
import { ERRORS, SENTENCES } from "./words/en.ts";

const ALL = { GUEST_LANGS: "es,fr,de,pt" }, OTHERS = Object.keys(LISTS) as (keyof typeof LISTS)[], gaps = (s: string) => [...new Set(s.match(/\{\w+\}/g))].sort();
// The Rust says some of them too. Its tests are at the end of each file, and don't count.
const crate = join(import.meta.dirname, "../../../crates/server/src"), rust = readdirSync(crate).map((f) => "\n" + readFileSync(join(crate, f), "utf8").split("\n#[cfg(test)]")[0]).join("");
const source = readdirSync(join(import.meta.dirname, ".."), { recursive: true, encoding: "utf8" }).map((f) => f.replaceAll("\\", "/")).filter((f) => f.endsWith(".ts") && !/\.(test|fake)\.ts$|^pages\/words(\.ts|\/)/.test(f)).map((f) => readFileSync(join(import.meta.dirname, "..", f), "utf8")).join("\n") + rust;

test("every language has every sentence, with the same gaps and nothing that breaks a page", () => {
  for (const l of OTHERS) {
    const list = LISTS[l] as Record<string, string>;
    assert.deepEqual(Object.keys(list).sort(), [...SENTENCES, ...ERRORS].sort(), l);
    for (const [en, text] of Object.entries(list)) {
      assert.deepEqual(gaps(text), gaps(en), `${l}: ${en}`);
      assert.ok(text.trim() === text && text !== "", `${l}: ${en}`);
      // Sentences go into HTML and attributes as they are.
      if (!(ERRORS as readonly string[]).includes(en)) assert.doesNotMatch(text, /[<>"&\\:]/, `${l}: ${en}`);
    }
  }
});

test("a language is on for guests once it's read, or where the server turns the draft on", () => {
  assert.deepEqual(langsOn({}), READ);
  assert.deepEqual(langsOn({ GUEST_LANGS: " DE, fr xx" }), ["en", "fr", "de"]);
  for (const l of OTHERS) {
    const draft = /^\/\/.*\bdraft\b/i.test(readFileSync(join(import.meta.dirname, "words", l + ".ts"), "utf8"));
    assert.equal(READ.includes(l), !draft, l + " is either a draft or read");
    assert.match(readFileSync(join(import.meta.dirname, "../../../docs/languages.md"), "utf8"), new RegExp("`" + l + "` \\| " + (draft ? "Draft" : "On")));
  }
});

test("a browser's languages are read in its order, and one that's unknown or broken gives English", () => {
  const on: Lang[] = ["en", "es", "fr", "de"];
  for (const [header, lang] of [["de-AT,de;q=0.9,en;q=0.8", "de"], ["ja, fr;q=0.4, es;q=0.7", "es"], ["en-GB,de;q=0.5", "en"], ["de;q=0, fr", "fr"], ["pt-BR", null], ["", null], [null, null], [";;;q=,,=", null], ["constructor", null], ["de;q=abc", null], ["x".repeat(99999), null]] as const)
    assert.equal(fromHeader(header, on), lang, String(header).slice(0, 40));
  const req = (q: string, h = "de") => new Request("https://book.test/ava" + q, { headers: { "accept-language": h } }), env = ALL as any;
  assert.equal(voiceFor(req(""), env).lang, "de");
  assert.deepEqual([voiceFor(req("?lang=fr"), env).lang, voiceFor(req("?lang=fr"), env).picked], ["fr", "fr"]);
  assert.equal(voiceFor(req("?lang=__proto__"), env).lang, "de");
  assert.equal(voiceFor(req("", "de"), env, null, "es").lang, "es", "what the booking has comes before the browser");
  const fixed = voiceFor(req("?lang=fr"), env, { guest_lang: "pt" } as any);
  assert.deepEqual([fixed.lang, fixed.menu], ["pt", []], "the owner's one for everyone comes first");
  assert.equal(voiceFor(req(""), {} as any).lang, "en", "a draft stays off");
});

test("a language never leaks into what's made next", () => {
  assert.equal(inLang("de", () => inLang("en", () => say("Cancel")) + say("Cancel")), "CancelAbsagen");
  assert.throws(() => inLang("de", () => { throw new Error("x"); }));
  assert.throws(() => inLang("de", async () => 1), /can't wait/);
  assert.equal(say("Cancel"), "Cancel");
});

test("errors made in English reach the guest in their language, and each one is still in the code", () => {
  const de = (s: string) => inLang("de", () => resay(s));
  assert.equal(de("That time was just taken"), LISTS.de["That time was just taken"]);
  for (const s of ["You've joined many times today. Try again tomorrow.", "You've tried to book many times today. Try again tomorrow."]) assert.notEqual(de(s), s);
  assert.match(de("Ava {n} Lee can't take new bookings right now. Try again later."), /^Ava \{n\} Lee kann /, "a name is never read as a gap");
  assert.match(de("That time is too soon. Book at least 4 hours ahead."), /4 Stunden/);
  assert.match(de("That time is too soon. Book at least 1 hour ahead."), /1 Stunde\./);
  assert.match(de("That time is too soon. Book at least 90 minutes ahead."), /90 Minuten/);
  assert.equal(de("Something nobody wrote a line for"), "Something nobody wrote a line for");
  for (const e of ERRORS) for (const piece of e.split(/\{\w+\}/).map((p) => p.trim()).filter((p) => p.length > 5))
    assert.ok([piece, JSON.stringify(piece).slice(1, -1), piece.replace(/^[^ ]* |[^ ]*$/g, "").trim()].some((p) => source.includes(p)), `nothing says "${e}" any more`);
});

/** An owner whose guests write in German, and every email that goes out. */
async function german(over: Record<string, unknown> = {}, type: Record<string, unknown> = {}) {
  const s = setup({ RESEND_API_KEY: "re_test", EMAIL_FROM: "Booking <hi@example.com>", ...ALL, ...over }), ava = s.owner("ava"), sent: { to: string[]; subject: string; text: string; html: string }[] = [], before = globalThis.fetch;
  globalThis.fetch = (async (u: any, init?: RequestInit) => { if (String(u) === "https://api.resend.com/emails") sent.push(JSON.parse(String(init!.body))); return before(u, init); }) as typeof fetch;
  await s.call(ava, "create_event_type", { slug: "coach", title: "Coaching", minutes: 60, questions: [{ label: "Why <b>now</b>?", kind: "short", required: true }], ...type });
  const { questions } = (await s.call(ava, "list_event_types")).find((e: any) => e.slug === "coach");
  let ip = 0;
  const post = (path: string, body: unknown, lang = "de") => s.req(path, { method: "POST", headers: { "content-type": "application/json", "accept-language": lang, "cf-connecting-ip": "10.1.0." + ++ip }, body: JSON.stringify(body) });
  const from = new Date(Date.now() + 2 * DAY).toISOString(), { slots } = await (await s.req(`/api/slots?handle=ava&slug=coach&from=${from}&days=3`)).json() as any;
  const book = (more: Record<string, unknown> = {}, lang = "de") => post("/api/book", { handle: "ava", slug: "coach", start: slots[0], name: "Gia <i>", email: "gia@example.com", timezone: "Europe/Berlin", answers: { [questions[0].id]: "<img src=x>" }, ...more }, lang);
  /** What went out since the last look. */
  const mail = async () => { for (let i = 0; i < 50 && sent.length < 2; i++) await new Promise((r) => setTimeout(r, 10)); const all = sent.splice(0), to = (who: string) => all.find((m) => m.to[0] === who)!; return { guest: to("gia@example.com"), owner: to("ava@example.com") }; };
  return { ...s, ava, post, book, mail, slots };
}

test("a booking made in German sends German emails for its whole life, and the owner's stay English", async () => {
  const s = await german(), res = await s.book(), { id, manage_url, ...b } = await res.json() as any;
  assert.equal(res.status, 201, JSON.stringify(b));
  assert.equal((s.raw.prepare("SELECT guest_lang FROM bookings WHERE id = ?").get(id) as any).guest_lang, "de");
  let m = await s.mail();
  assert.equal(m.guest.subject, "Coaching mit Ava Lee ist gebucht");
  assert.match(m.guest.text, /Uhr \(Zeitzone Europe\/Berlin\)/);
  assert.match(m.guest.html!, /<html lang="de">/);
  assert.doesNotMatch(m.guest.html!, /<img src=x>|<b>now/);
  assert.match(m.owner.text, /\(UTC time\)/);
  assert.match(m.owner.html!, /<html lang="en">/);
  const token = /\/manage\/([\w-]+)/.exec(m.guest.text)![1];
  const page = await (await s.req("/manage/" + token)).text();
  assert.match(page, /<html lang="de">/);
  assert.match(page, /Verschieben/);
  assert.doesNotMatch(page, /Cancel booking|>Move</);
  const moved = await s.post(`/api/manage/${token}/reschedule`, { start: s.slots[3] });
  assert.equal(moved.status, 200, await moved.clone().text());
  m = await s.mail();
  assert.match(m.guest.subject, /wurde verschoben$/);
  assert.match(m.owner.subject, /moved/i);
  const again = await s.post(`/api/manage/${token}/reschedule`, { start: s.slots[3] });
  assert.equal(((await again.json()) as any).error, LISTS.de["That's the time it's already booked for"]);
  assert.equal((await s.post(`/api/manage/${token}/cancel`, {}, "fr")).status, 200);
  m = await s.mail();
  assert.match(m.guest.subject, /est annulé$/, "changing the language on the page changes the emails after it");
  assert.match(m.owner.subject, /cancelled/i);
});

test("a booking without a language takes the one its guest reads when they change it", async () => {
  const s = await german();
  assert.equal((await s.book({}, "en")).status, 201);
  s.raw.exec("UPDATE bookings SET guest_lang = NULL");
  const { guest } = await s.mail(), token = /\/manage\/([\w-]+)/.exec(guest.text)![1];
  assert.match(guest.subject, / is booked$/);
  assert.equal((await s.post(`/api/manage/${token}/cancel`, {}, "pt-BR")).status, 200);
  assert.match((await s.mail()).guest.subject, /reunião cancelada$/);
});

test("a reminder is in the guest's language too", async () => {
  const s = await german(), { id } = await (await s.book()).json() as any;
  await s.mail();
  s.raw.prepare("UPDATE bookings SET start_utc = ?, end_utc = ?, created_at = 0, scheduled_at = 0 WHERE id = ?").run(Date.now() + 23.95 * HOUR, Date.now() + 24.95 * HOUR, id);
  await queueReminders(s.env);
  await flush(s.env);
  assert.match((await s.mail()).guest.subject, /^Erinnerung, Coaching mit Ava Lee/);
});

test("the owner can set one language for everyone, and their AI can choose one for a booking", async () => {
  const s = await german();
  await refused(s.call(s.ava, "update_profile", { guest_lang: "xx" }), /must be one of en, es, fr, de, pt/, 400);
  await s.call(s.ava, "update_profile", { guest_lang: "es" });
  const page = await (await s.req("/ava/coach?lang=fr", { headers: { "accept-language": "de" } })).text();
  assert.match(page, /<html lang="es">/);
  assert.doesNotMatch(page, /<select aria-label="Idioma"/);
  const { id } = await (await s.book()).json() as any;
  assert.equal((s.raw.prepare("SELECT guest_lang FROM bookings WHERE id = ?").get(id) as any).guest_lang, "es");
  await s.call(s.ava, "update_profile", { guest_lang: null });
  const p = await s.call(s.ava, "get_profile");
  assert.deepEqual([p.guest_lang, p.guest_langs.length], [null, 5]);
  const { questions } = (await s.call(s.ava, "list_event_types"))[0];
  const made = await s.call(s.ava, "book", { slug: "coach", start: s.slots[5], name: "Bo", email: "bo@example.com", guest_lang: "fr", answers: { [questions[0].id]: "x" }, confirm: true });
  assert.equal((s.raw.prepare("SELECT guest_lang FROM bookings WHERE id = ?").get(made.id) as any).guest_lang, "fr");
  const off = setup(), bo = off.owner("bo");
  await refused(off.call(bo, "update_profile", { guest_lang: "de" }), /must be one of en/, 400);
  assert.match(await (await off.req("/bo", { headers: { "accept-language": "de" } })).text(), /<html lang="en">/);
});

const words = (html: string) => html.replace(/<(style|script)[\s\S]*?<\/\1>/g, " ").replace(/<[^>]+>/g, "\n");
test("no page a guest books on leaves English words, and what they typed stays escaped", async () => {
  const s = await german({}, { description: "" }), user = { ...s.ava, name: "Zoë <script>x</script>" }, et = s.raw.prepare("SELECT * FROM event_types").get() as any;
  const type = { ...et, title: "Zzz", questions: [], location: null }, b = { id: "b", start_utc: Date.now() + DAY, end_utc: Date.now() + DAY + HOUR, status: "confirmed", guest_name: "G", guest_email: "g@example.com", answers: [], location: null } as any;
  for (const l of OTHERS) for (const [name, make] of [["book", () => bookingPage(user, type, "https://book.test")], ["move", () => bookingPage(user, type, "https://book.test", null, { token: "t", start: 1 })], ["manage", () => managePage(user, type, b, "t", null)]] as const) {
    const html = inLang({ lang: l, picked: null, menu: ["en", l] }, make);
    assert.doesNotMatch(html, /Zoë <script>/);
    // The menu's own handler, with document in its scope as browsers have it, where URL is the address and not the class.
    const place = { search: "?embed=1" };
    new Function("document", "location", `with (document) { ${/ onchange="([^"]+)"/.exec(html)![1]} }`).call({ value: "es" }, { URL: "https://book.test" }, place);
    assert.equal(String(place.search), "?embed=1&lang=es".slice(1));
    const seen = words(html), text = LISTS[l] as Record<string, string>;
    for (const en of SENTENCES) if (!en.includes("{") && en.length > 6 && text[en] !== en) assert.ok(!seen.split("\n").some((x) => x.trim() === en), `${l} ${name}: ${en}`);
    for (const js of html.matchAll(/<script>\n([\s\S]*?)<\/script>/g)) {
      new Function(js[1]);
      const known = JSON.parse(/ words = (\{.*\});\n/.exec(js[1])![1]);
      for (const [, key] of js[1].matchAll(/\bsay\("([^"]+)"/g)) assert.ok(known[key] && /^[^{]*(\{[a-z]+\}[^{]*)*$/.test(key), `${l}: ${key}`);
    }
  }
  assert.ok(isLang("de") && !isLang("toString"));
});

test("a picked language goes before a link's #, on the page and in its scripts", () => {
  const picked = { lang: "es" as Lang, picked: "es" as Lang, menu: [] };
  const by = { id: "ava", name: "Ava", handle: "ava" } as any, me = { name: "Bo", email: "bo@example.com" } as any;
  const page = inLang(picked, () => joinPage("App", { team: "T", by } as any, "x".repeat(43), me, true));
  assert.match(page, /href="\/dashboard\?lang=es#team"/);
  const keep = new Function("navigator", inLang(picked, () => scriptWords("")) + "return keep;")({ languages: [] });
  assert.equal(keep("https://elsewhere.test/p?a=1#/x?y#z"), "https://elsewhere.test/p?a=1&lang=es#/x?y#z");
  assert.equal(keep("/ava/chat"), "/ava/chat?lang=es");
});
