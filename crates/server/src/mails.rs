//! What booking emails say, and the calendar files that go with them.

use js_sys::{JsString, Object};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use wasm_bindgen::prelude::*;

use crate::http::Url;
use crate::words::{User, am_pm, booking_note, calendar_where, dated, guest_detail, in_lang, is_lang, language, say, with_lang};
use crate::{Env, esc, from_js, iso, json, now, object, parse, to_js};

/// Stands for the guest's private link until the email goes out.
pub const MANAGE: &str = "%MANAGE_URL%";

#[wasm_bindgen(raw_module = "../pages/brand.ts")]
extern "C" {
    #[wasm_bindgen(js_name = brandTokens)]
    fn brand_tokens(button: &JsValue) -> JsValue;
}
#[wasm_bindgen(raw_module = "../bookings/booking.ts")]
extern "C" {
    /// Names as a sentence has them.
    #[wasm_bindgen(js_name = nameList)]
    fn name_list(names: Vec<String>) -> String;
}
#[wasm_bindgen(raw_module = "../calendar/outlook.ts")]
extern "C" {
    /// What an Outlook event's id starts with.
    #[wasm_bindgen(thread_local_v2, js_name = PREFIX)]
    static OUTLOOK: JsString;
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
pub struct Mail {
    pub to: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    pub text: String,
    pub html: String,
    /// Shown as the sender in place of the server's own name. The sending address stays the server's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ics: Option<File>,
}
#[derive(Serialize, Deserialize)]
pub struct File {
    pub method: String,
    pub body: String,
}

/* Calendar files */

#[wasm_bindgen]
pub fn ics_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut after_return = false;
    for c in s.chars() {
        match c {
            '\n' if after_return => {}
            '\r' | '\n' => out.push_str("\\n"),
            '\\' | ';' | ',' => out.extend(['\\', c]),
            '\0'..='\x08' | '\x0b'..='\x1f' | '\x7f' => {}
            c => out.push(c),
        }
        after_return = c == '\r';
    }
    out
}

/// A name inside CN="...": no quotes or control characters, so it can't end the line and add its own properties.
fn ics_name(s: &str) -> String {
    s.replace(|c: char| c == '"' || c.is_ascii_control(), "")
}

#[wasm_bindgen]
pub fn ics_time(ms: f64) -> String {
    let at = iso(ms).replace(['-', ':'], "");
    at.split_once('.').map_or(at.clone(), |(whole, _)| format!("{whole}Z"))
}

/// Lines over 75 octets continue on the next line after a space, as the format asks.
#[wasm_bindgen]
pub fn fold(line: &str) -> String {
    let (mut out, mut n, mut most) = (String::with_capacity(line.len() + line.len() / 24), 0, 75);
    for c in line.chars() {
        if n + c.len_utf8() > most {
            out.push_str("\r\n ");
            (n, most) = (0, 74);
        }
        out.push(c);
        n += c.len_utf8();
    }
    out
}

#[derive(Deserialize)]
struct Person {
    name: String,
    email: String,
}
#[derive(Deserialize)]
struct Event {
    uid: String,
    seq: i64,
    start: f64,
    end: f64,
    summary: String,
    description: String,
    location: Option<String>,
    organizer: Option<Person>,
    attendee: Option<Person>,
}

/// PUBLISH is a file of several meetings to add to a calendar. An invite, REQUEST or CANCEL, is only ever about one.
fn file(method: &str, app: &str, events: &[Event]) -> String {
    let mut lines = vec!["BEGIN:VCALENDAR".into(), "VERSION:2.0".into(), format!("PRODID:-//{}//EN", ics_text(app)), format!("METHOD:{method}")];
    for o in events {
        lines.extend([
            "BEGIN:VEVENT".into(),
            format!("UID:{}", o.uid),
            format!("SEQUENCE:{}", o.seq),
            format!("DTSTAMP:{}", ics_time(now() as f64)),
            format!("DTSTART:{}", ics_time(o.start)),
            format!("DTEND:{}", ics_time(o.end)),
            format!("SUMMARY:{}", ics_text(&o.summary)),
            format!("DESCRIPTION:{}", ics_text(&o.description)),
        ]);
        lines.extend(o.location.iter().filter(|l| !l.is_empty()).map(|l| format!("LOCATION:{}", ics_text(l))));
        lines.extend(o.organizer.iter().filter(|p| !p.email.is_empty()).map(|p| format!("ORGANIZER;CN=\"{}\":mailto:{}", ics_name(&p.name), p.email)));
        lines.extend(o.attendee.iter().map(|p| format!("ATTENDEE;CN=\"{}\";ROLE=REQ-PARTICIPANT:mailto:{}", ics_name(&p.name), p.email)));
        lines.extend([format!("STATUS:{}", if method == "CANCEL" { "CANCELLED" } else { "CONFIRMED" }), "END:VEVENT".into()]);
    }
    lines.push("END:VCALENDAR".into());
    lines.iter().map(|l| fold(l) + "\r\n").collect()
}

/// events: JSON of them.
#[wasm_bindgen]
pub fn ics_file(method: &str, app: &str, events: &str) -> Result<String, JsValue> {
    Ok(file(method, app, &parse::<Vec<Event>>(events)?))
}

/* How an email looks */

#[derive(Clone, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
    /// Shown as a text link, not a button.
    #[serde(default)]
    pub quiet: bool,
}
#[derive(Deserialize)]
pub struct Block {
    pub heading: String,
    pub lines: Vec<String>,
    pub link: Option<Link>,
}
impl Block {
    pub fn new(heading: impl Into<String>, lines: Vec<String>, link: Option<Link>) -> Self {
        Self { heading: heading.into(), lines, link }
    }
}
/// The owner's logo and button colours, as their emails show them. No colour: the app's own.
#[derive(Serialize, Deserialize)]
pub struct Brand {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    logo: Option<String>,
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    button: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

/// Fills in an email's text and page.
// Mail clients drop CSS variables, so these values copy apps/server/pages/tokens.css: --radius (12px), 8px buttons, a 4px spacing grid.
pub fn render(title: &str, intro: &str, blocks: &[Block], footer: &str, brand: Option<&Brand>) -> Mail {
    let mut text = format!("{intro}\n\n");
    let mut shown = Vec::with_capacity(blocks.len());
    let button = brand.and_then(|b| b.button.as_deref()).unwrap_or("#036e74");
    let colour = brand.and_then(|b| b.text.as_deref()).unwrap_or("#fff");
    for b in blocks {
        for line in std::iter::once(&b.heading).chain(&b.lines) {
            text.extend([line, "\n"]);
        }
        let lines = b.lines.iter().map(|l| format!("<p style=\"margin:0 0 4px;line-height:1.5;white-space:pre-wrap\">{}</p>", esc(l)));
        let lines = lines.collect::<Vec<_>>().concat();
        let link = b.link.as_ref().map_or_default(|l| {
            text.extend([&l.label, " ", &l.url, "\n"]);
            let style = if l.quiet {
                "color:#5d5d5d".into()
            } else {
                format!("display:inline-block;background:{button};color:{colour};text-decoration:none;padding:12px 20px;border-radius:6px;font-weight:500")
            };
            format!("<p style=\"margin:12px 0 0\"><a href=\"{}\" style=\"{style}\">{}</a></p>", esc(&l.url), esc(&l.label))
        });
        text.push('\n');
        shown.push(format!("<h2 style=\"font-size:14px;margin:16px 0 8px;color:#5d5d5d\">{}</h2>\n{lines}\n{link}", esc(&b.heading)));
    }
    text.push_str(footer);
    let logo = brand.and_then(|b| b.logo.as_ref().filter(|l| !l.is_empty()).map(|l| (l, &b.name))).map_or_default(|(logo, name)| {
        format!(
            "<p style=\"margin:0 0 20px\"><img src=\"{}\" alt=\"{}\" height=\"40\" style=\"height:40px;width:auto;max-width:100%\"></p>\n",
            esc(logo),
            esc(name)
        )
    });
    let html = format!(
        r#"<!doctype html><html lang="{}"><head><meta charset="utf-8"><title>{title}</title></head><body style="margin:0;padding:24px;background:#ffffff;font-family:-apple-system,'Segoe UI',system-ui,sans-serif;color:#1b1b1b">
<div style="max-width:560px;margin:0 auto;background:#fff;padding:32px">
{logo}<h1 style="font-size:22px;font-weight:600;letter-spacing:-0.01em;margin:0 0 12px">{title}</h1>
<p style="margin:0 0 20px;line-height:1.5;white-space:pre-wrap">{}</p>
{}
<p style="margin:24px 0 0;font-size:13px;color:#5d5d5d">{}</p>
</div></body></html>"#,
        language().lang(),
        esc(intro),
        shown.join("\n"),
        esc(footer),
        title = esc(title),
    );
    Mail { text, html, ..Mail::default() }
}

/// For the areas still in TypeScript. blocks and brand: JSON of them.
#[wasm_bindgen]
pub fn render_mail(title: &str, intro: &str, blocks: &str, footer: &str, brand: Option<String>) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct Shown {
        text: String,
        html: String,
    }
    let brand: Option<Brand> = brand.map(|b| parse(&b)).transpose()?;
    let m = render(title, intro, &parse::<Vec<Block>>(blocks)?, footer, brand.as_ref());
    json(&Shown { text: m.text, html: m.html })
}

/// closed: the account is, so its logo is already deleted.
pub fn brand_of(user: &User, name: String, origin: &str, closed: bool) -> Result<Brand, JsValue> {
    #[derive(Deserialize)]
    struct Tokens {
        light: Light,
    }
    #[derive(Deserialize)]
    struct Light {
        #[serde(rename = "--primary")]
        button: Option<String>,
        #[serde(rename = "--primary-foreground")]
        text: Option<String>,
    }
    let Light { button, text } = parse::<Tokens>(&from_js(&brand_tokens(&user.brand_color()))?)?.light;
    let logo = user.logo_key().filter(|key| !key.is_empty() && !origin.is_empty() && !closed).map(|key| format!("{origin}/photos/{key}"));
    Ok(Brand { logo, name, button, text })
}

#[wasm_bindgen]
pub fn mail_brand(user: &User, origin: &str) -> Result<String, JsValue> {
    json(&brand_of(user, user.name(), origin, false)?)
}

/* What happened, and who hears about it */

/// One meeting of a booking, or of several made together.
#[derive(Clone, Deserialize)]
pub struct Meeting {
    pub id: String,
    pub start_utc: f64,
    pub end_utc: f64,
    pub calendar_event_id: Option<String>,
    pub meet_url: Option<String>,
    #[serde(default)]
    pub location: Value,
    #[serde(default)]
    pub ics_seq: i64,
}
impl Meeting {
    fn place(&self) -> Result<JsValue, JsValue> {
        to_js(&self.location.to_string())
    }
    /// For a calendar.
    fn spot(&self) -> Result<Option<String>, JsValue> {
        Ok(calendar_where(&self.place()?).or_else(|| self.meet_url.clone()))
    }
    fn is_outlook(&self) -> bool {
        self.calendar_event_id.as_deref().is_some_and(|id| OUTLOOK.with(|o| id.starts_with(&String::from(o))))
    }
    /// What Google calls the event in calendar files, so adding ours doesn't make a second one.
    fn uid(&self, origin: &str) -> Result<String, JsValue> {
        match &self.calendar_event_id {
            Some(id) if calendar_invites(Some(id.clone())) => Ok(format!("{}@google.com", id.rsplit('/').next().unwrap_or_default())),
            _ => self.own_uid(origin),
        }
    }
    fn own_uid(&self, origin: &str) -> Result<String, JsValue> {
        Ok(format!("{}@{}", self.id, Url::new(if origin.is_empty() { "https://localhost" } else { origin })?.host()))
    }
}

/// Google and Outlook invite the guest to the event themselves. A `CalDAV` event is only on the owner's calendar.
#[wasm_bindgen]
pub fn calendar_invites(event: Option<String>) -> bool {
    event.is_some_and(|id| !id.is_empty() && !id.starts_with("caldav:"))
}

#[derive(Clone, Deserialize)]
pub struct Answer {
    question: String,
    answer: String,
}
#[derive(Clone, Deserialize)]
pub struct Booking {
    #[serde(flatten)]
    pub meeting: Meeting,
    pub guest_name: String,
    pub guest_email: String,
    #[serde(default)]
    pub answers: Vec<Answer>,
    pub guest_tz: Option<String>,
    pub guest_lang: Option<String>,
    pub origin: Option<String>,
    pub release_at: Option<f64>,
    pub moves_left: Option<i64>,
}
#[derive(Deserialize)]
pub struct EventType {
    pub title: String,
    #[serde(default)]
    pub seats: i64,
    #[serde(default)]
    pub requires_approval: i64,
    pub mode: Option<String>,
    /// Where to book it again. None: the owner's own page.
    pub page: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Context {
    /// Colleagues the guest added.
    pub others: Vec<String>,
    /// Where the guest's links start: the owner's own web address while it's live.
    pub site: Option<String>,
    pub by: Option<String>,
    pub reason: Option<String>,
    pub closed: bool,
    /// The guest's emails carry the owner's name as the sender.
    #[serde(rename = "asOwner")]
    pub as_owner: bool,
    /// Another host took it over, so the guest meets someone new.
    pub handed: bool,
    /// Every meeting this is about, when several were booked or cancelled together. The booking is the first of them.
    pub run: Option<Vec<Meeting>>,
}
/// Who an email is for, and how they stand to the booking.
pub struct Host<'a> {
    pub user: &'a User,
    /// Everyone the guest meets, when that's more than this one.
    pub hosts: Option<Vec<String>>,
    /// On a copy for someone who joins, the host who holds the booking.
    pub lead: Option<String>,
    /// Who on the team did it, when that isn't the person this email is for.
    pub doer: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    Guest,
    Owner,
    With,
}
#[derive(Serialize)]
pub struct Made {
    pub who: Who,
    #[serde(flatten)]
    pub mail: Mail,
}

/// Emails about one meeting time, dropped if the booking has moved on by the time they'd go out.
pub fn timed(id: &str) -> bool {
    ["remind", "confirm", "release", "wf:"].iter().any(|k| id.starts_with(k))
}

fn day_in(tz: &str, more: &[(&str, JsValue)]) -> Result<Object, JsValue> {
    let day = [("weekday", "long".into()), ("month", "long".into()), ("day", "numeric".into()), ("timeZone", tz.into())];
    object(&[&day, more].concat())
}
fn when(ms: f64, end: f64, tz: &str, hour12: &JsValue) -> Result<String, JsValue> {
    let clock = object(&[("hour", "numeric".into()), ("minute", "2-digit".into()), ("hour12", hour12.clone()), ("timeZone", tz.into())])?;
    let day = dated(ms, &day_in(tz, &[("year", "numeric".into())])?)?;
    say(
        "{day}, {start} to {end} ({zone} time)",
        &[("day", &day), ("start", &dated(ms, &clock)?), ("end", &dated(end, &clock)?), ("zone", &tz.replace('_', " "))],
    )
}

/// What one line says after another, leaving out the empty ones.
fn lines(all: [Option<String>; 2]) -> String {
    all.into_iter().flatten().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

/// The emails for one thing that happened: to the guest, and to the owner when they have an address.
pub fn build(app: &str, kind: &str, c: &Context, host: &Host, et: &EventType, b: &Booking) -> Result<Vec<Made>, JsValue> {
    let all = |lang: &str| in_lang(Some(lang), || Maker::new(app, kind, c, host, et, b)?.make());
    let Some(lang) = b.guest_lang.as_deref().filter(|l| *l != "en" && is_lang(l)) else { return all("en") };
    // The guest's in their language, the owner's in English.
    let (theirs, own) = (all(lang)?, all("en")?);
    Ok(theirs.into_iter().filter(|m| m.who != Who::Owner).chain(own.into_iter().filter(|m| m.who == Who::Owner)).collect())
}

/// The same from TypeScript's own objects, in JSON.
#[wasm_bindgen]
pub fn build_mails(env: &Env, kind: &str, context: &str, user: &User, et: &str, b: &str) -> Result<String, JsValue> {
    let host = Host { user, hosts: None, lead: None, doer: None };
    json(&build(&env.get("APP_NAME").unwrap_or_default(), kind, &parse(context)?, &host, &parse(et)?, &parse(b)?)?)
}

struct Maker<'a> {
    app: &'a str,
    kind: &'a str,
    c: &'a Context,
    host: &'a Host<'a>,
    et: &'a EventType,
    b: &'a Booking,
    /// Who the guest meets.
    name: String,
    /// Empty: none.
    email: String,
    zone: String,
    guest_zone: String,
    hour12: JsValue,
    origin: &'a str,
    site: &'a str,
    manage_url: String,
    /// The guest can't move it: the owner approves each time, or others share it.
    shared: bool,
    /// The same, or their moves are used up.
    fixed: bool,
    guest_where: Option<String>,
    owner_where: Option<String>,
    join: Option<Link>,
    invited: bool,
    title: String,
    brand: Brand,
    answers: Option<(String, Vec<String>)>,
    /// The meeting's day, as the guest reads it.
    day: String,
    mails: Vec<Made>,
}

impl<'a> Maker<'a> {
    fn new(app: &'a str, kind: &'a str, c: &'a Context, host: &'a Host<'a>, et: &'a EventType, b: &'a Booking) -> Result<Self, JsValue> {
        let (user, m) = (host.user, &b.meeting);
        let name = host.hosts.as_ref().map_or_else(|| user.name(), |all| name_list(all.clone()));
        let (zone, origin) = (user.timezone(), b.origin.as_deref().unwrap_or_default());
        let guest_zone = b.guest_tz.clone().filter(|tz| !tz.is_empty()).unwrap_or_else(|| zone.clone());
        let site = c.site.as_deref().unwrap_or(origin);
        let shared = et.requires_approval != 0 || et.seats > 1;
        // A request isn't a meeting yet: the place and the link wait for the owner's approval.
        let settled = kind != "requested" && kind != "handed";
        let guest_where = if settled {
            guest_detail(&m.place()?, &name)?.or_else(|| m.meet_url.as_ref().filter(|url| !url.is_empty()).map(|_| "Google Meet".into()))
        } else {
            None
        };
        // Meetings with a link each have it on their own page and in the calendar file.
        let alike = c.run.as_ref().is_none_or(|run| run.iter().all(|r| r.meet_url == m.meet_url));
        let join = m.meet_url.as_ref().filter(|url| settled && alike && url.starts_with("https:"));
        let join = join.map(|url| Ok::<_, JsValue>(Link { label: say("Join meeting", &[])?, url: url.clone(), quiet: false })).transpose()?;
        let owner_where = if kind == "handed" { None } else { booking_note(&m.place()?, host.lead.as_deref().unwrap_or(&name), &b.guest_name)? };
        let answers = b.answers.iter().flat_map(|a| [a.question.clone(), format!("  {}", a.answer)]).collect::<Vec<_>>();
        Ok(Self {
            title: say("{event} with {name}", &[("event", &et.title), ("name", &name)])?,
            brand: brand_of(user, name.clone(), origin, c.closed)?,
            answers: if answers.is_empty() { None } else { Some((say("Answers", &[])?, answers)) },
            day: dated(m.start_utc, &day_in(&guest_zone, &[])?)?,
            email: user.email().unwrap_or_default(),
            hour12: am_pm(user),
            manage_url: format!("{site}/manage/{MANAGE}"),
            fixed: shared || slots::moves_used(b.moves_left),
            // When the calendar already invited the guest, no file. A CalDAV event is only on the owner's calendar, so the guest still needs it.
            invited: calendar_invites(m.calendar_event_id.clone()),
            mails: Vec::new(),
            app,
            kind,
            c,
            host,
            et,
            b,
            name,
            zone,
            guest_zone,
            origin,
            site,
            shared,
            guest_where,
            owner_where,
            join,
        })
    }

    fn change_at(&self) -> Result<String, JsValue> {
        say(if self.fixed { "Cancel at {url}" } else { "Move or cancel at {url}" }, &[("url", &self.manage_url)])
    }
    fn organizer(&self) -> Option<Person> {
        (!self.email.is_empty()).then(|| Person { name: self.name.clone(), email: self.email.clone() })
    }
    fn meetings(&self) -> &[Meeting] {
        self.c.run.as_deref().unwrap_or(std::slice::from_ref(&self.b.meeting))
    }
    /// Outlook has invited the guest to each of its meetings by itself, so those stay out of the file.
    fn in_file(&self) -> impl Iterator<Item = &Meeting> {
        self.c.run.iter().flatten().filter(|m| self.kind == "booked" && !m.is_outlook())
    }

    /// About one meeting, for its guest or its owner.
    fn event(&self, m: &Meeting, uid: String, guest: bool, detail: Option<String>) -> Result<Event, JsValue> {
        Ok(Event {
            uid,
            seq: m.ics_seq,
            start: m.start_utc,
            end: m.end_utc,
            summary: if guest { self.title.clone() } else { format!("{} with {}", self.et.title, self.b.guest_name) },
            description: lines([detail, if guest { Some(self.change_at()?) } else { None }]),
            location: m.spot()?,
            organizer: self.organizer(),
            attendee: None,
        })
    }
    fn calendar(&self, method: &str, guest: bool) -> Result<Option<File>, JsValue> {
        if self.c.run.is_some() {
            if !guest && self.invited {
                return Ok(None);
            }
            let one = |m: &Meeting| {
                let detail = if guest { guest_detail(&m.place()?, &self.name)? } else { self.owner_where.clone() };
                self.event(m, m.uid(self.origin)?, guest, detail)
            };
            let all = self.in_file().map(one).collect::<Result<Vec<_>, _>>()?;
            return Ok((!all.is_empty()).then(|| File { method: "PUBLISH".into(), body: file("PUBLISH", self.app, &all) }));
        }
        if self.invited {
            return Ok(None);
        }
        let (m, detail) = (&self.b.meeting, if guest { &self.guest_where } else { &self.owner_where });
        let attendee = Some(Person { name: self.b.guest_name.clone(), email: self.b.guest_email.clone() });
        let event = Event { attendee, ..self.event(m, m.own_uid(self.origin)?, guest, detail.clone())? };
        Ok(Some(File { method: method.into(), body: file(method, self.app, &[event]) }))
    }

    /// Each meeting's day and time, on a line of its own.
    fn times(&self, tz: &str, place: Option<&String>) -> Result<Vec<String>, JsValue> {
        let times = self.meetings().iter().map(|m| when(m.start_utc, m.end_utc, tz, &self.hour12));
        times.chain(place.filter(|p| !p.is_empty()).cloned().map(Ok)).collect()
    }
    fn answers(&self) -> Option<Block> {
        self.answers.as_ref().map(|(heading, lines)| Block::new(heading, lines.clone(), None))
    }
    fn reason(&self) -> Result<Option<Block>, JsValue> {
        self.c.reason.as_ref().filter(|r| !r.is_empty()).map(|r| Ok(Block::new(say("Reason", &[])?, vec![r.clone()], None))).transpose()
    }
    fn sent_for(&self) -> Result<String, JsValue> {
        say("Sent for {name}. Reply to reach them.", &[("name", &self.name)])
    }
    fn reply_to(&self) -> Option<String> {
        Some(self.email.clone()).filter(|e| !e.is_empty())
    }

    /// manage: with a button to change it.
    fn guest(&mut self, subject: String, title: &str, intro: &str, manage: bool, ics: Option<&str>, extra: Option<Block>) -> Result<(), JsValue> {
        let ended = matches!(self.kind, "cancelled" | "declined");
        let link = if ended {
            None
        } else if matches!(self.kind, "confirm" | "release") {
            Some(Link { label: say("Confirm you're coming", &[])?, url: self.manage_url.clone(), quiet: false })
        } else {
            self.join.clone()
        };
        let mut blocks = vec![Block::new(&self.et.title, self.times(&self.guest_zone, self.guest_where.as_ref())?, link)];
        blocks.extend(extra);
        if !ended && !timed(self.kind) {
            blocks.extend(self.answers());
        }
        if self.kind == "declined" {
            blocks.extend(self.reason()?);
        }
        if ended {
            let page = self.et.page.clone().unwrap_or_else(|| self.host.user.handle());
            let link = Link { label: say("Book a new time", &[])?, url: with_lang(&format!("{}/{page}", self.site)), quiet: false };
            blocks.push(Block::new(say("Book again", &[])?, Vec::new(), Some(link)));
        }
        if manage {
            let how = if self.shared {
                "You can cancel from your booking page, then book another time."
            } else if self.fixed {
                "You can cancel from the same page."
            } else {
                "You can move or cancel from your booking page."
            };
            let link = Link { label: say(if self.fixed { "Cancel" } else { "Move or cancel" }, &[])?, url: self.manage_url.clone(), quiet: false };
            blocks.push(Block::new(say("Need to change it?", &[])?, vec![say(how, &[])?], Some(link)));
        }
        let mail = Mail {
            to: self.b.guest_email.clone(),
            subject,
            reply_to: self.reply_to(),
            from_name: self.c.as_owner.then(|| self.name.clone()),
            ics: ics.map(|method| self.calendar(method, true)).transpose()?.flatten(),
            ..render(title, intro, &blocks, &self.sent_for()?, Some(&self.brand))
        };
        self.mails.push(Made { who: Who::Guest, mail });
        Ok(())
    }

    fn owner(&mut self, subject: String, title: &str, intro: &str, ics: Option<&str>, extra: Option<Block>) -> Result<(), JsValue> {
        if self.email.is_empty() {
            return Ok(());
        }
        let b = self.b;
        let mut blocks = vec![
            Block::new(&self.et.title, self.times(&self.zone, self.owner_where.as_ref())?, self.join.clone()),
            Block::new("Guest", [&b.guest_name, &b.guest_email].into_iter().filter(|l| !l.is_empty()).cloned().collect(), None),
        ];
        if !self.c.others.is_empty() {
            blocks.push(Block::new("Added by the guest", self.c.others.clone(), None));
        }
        blocks.extend(extra);
        if self.kind != "cancelled" {
            blocks.extend(self.answers());
        }
        let open = |label: &str| Some(Link { label: label.into(), url: format!("{}/dashboard#bookings", self.origin), quiet: false });
        blocks.push(if self.kind == "release" {
            Block::new("Want to keep it?", vec!["Choose Keep this meeting on the booking, or ask your guest.".into()], open("Keep this meeting"))
        } else {
            Block::new("Your bookings", Vec::new(), open("Open your bookings"))
        });
        let failed = self.kind == "email_failed";
        let footer = if failed { "Replies to this email won't reach your guest." } else { "Reply to reach your guest." };
        let mail = Mail {
            to: self.email.clone(),
            subject,
            reply_to: Some(b.guest_email.clone()).filter(|e| !failed && !e.is_empty()),
            ics: ics.map(|method| self.calendar(method, false)).transpose()?.flatten(),
            ..render(title, intro, &blocks, footer, None)
        };
        self.mails.push(Made { who: Who::Owner, mail });
        Ok(())
    }

    /// For colleagues the guest added: their own mail and file, with no manage link or answers.
    fn others(&mut self) -> Result<(), JsValue> {
        let both = [("event", self.et.title.as_str()), ("name", &self.name)];
        let who = [("guest", self.b.guest_name.as_str()), ("name", &self.name)];
        let (off, several) = (self.kind == "cancelled", self.meetings().len() > 1);
        let (subject, heading, intro) = match self.kind {
            "moved" => ("{event} with {name} has moved", "Your meeting has moved", "The meeting {guest} added you to is at its new time."),
            "cancelled" => ("{event} with {name} is cancelled", "Your meeting is cancelled", "The meeting {guest} added you to is cancelled."),
            _ => ("{event} with {name} is booked", "Your meeting is booked", "{guest} added you to their meeting with {name}."),
        };
        let method = if off {
            "CANCEL"
        } else if several {
            "PUBLISH"
        } else {
            "REQUEST"
        };
        let mut made = Vec::with_capacity(self.c.others.len());
        for to in &self.c.others {
            let event = |m: &Meeting| {
                Ok(Event {
                    description: guest_detail(&m.place()?, &self.name)?.unwrap_or_default(),
                    attendee: (method != "PUBLISH").then(|| Person { name: to.clone(), email: to.clone() }),
                    ..self.event(m, m.uid(self.origin)?, true, None)?
                })
            };
            let events = self.meetings().iter().map(event).collect::<Result<Vec<_>, JsValue>>()?;
            let place = self.guest_where.as_ref().filter(|_| !off);
            let block = Block::new(&self.et.title, self.times(&self.guest_zone, place)?, self.join.clone().filter(|_| !off));
            let mail = Mail {
                to: to.clone(),
                subject: say(subject, &both)?,
                reply_to: self.reply_to(),
                from_name: self.c.as_owner.then(|| self.name.clone()),
                ics: Some(File { method: method.into(), body: file(method, self.app, &events) }),
                ..render(&say(heading, &[])?, &say(intro, &who)?, &[block], &self.sent_for()?, Some(&self.brand))
            };
            made.push(Made { who: Who::With, mail });
        }
        self.mails.extend(made);
        Ok(())
    }

    /// Several booked or cancelled together.
    fn about_run(&mut self, count: usize) -> Result<(), JsValue> {
        let (guest, title, n, name) = (&self.b.guest_name, &self.et.title, count.to_string(), self.name.clone());
        let (host, both) = ([("name", name.as_str()), ("n", &n)], [("event", title.as_str()), ("name", &name), ("n", &n)]);
        let by_guest = self.c.by.as_deref() == Some("guest");
        if self.kind == "booked" {
            let mut intro = say("You're booked with {name} for {n} meetings.", &host)?;
            if self.in_file().next().is_some() {
                intro = format!("{intro} {}", say("Open the attached file to add them to your calendar.", &[])?);
            }
            let subject = say("{n} meetings of {event} with {name} are booked", &both)?;
            self.guest(subject, &say("Your meetings are booked", &[])?, &intro, true, Some("REQUEST"), None)?;
            return self.owner(
                format!("{count} meetings booked by {guest}"),
                "New bookings",
                &format!("{guest} booked {count} meetings of {title}."),
                Some("REQUEST"),
                None,
            );
        }
        let intro = if by_guest {
            say("These meetings are cancelled. You can book new times any time.", &[])?
        } else {
            say("{name} cancelled these meetings. You can book new times any time.", &host)?
        };
        let extra = if self.meetings().iter().all(Meeting::is_outlook) {
            None
        } else {
            Some(Block::new(say("Your calendar", &[])?, vec![say("If you added these from our file, take them off your calendar too.", &[])?], None))
        };
        let subject = say("{n} meetings of {event} with {name} are cancelled", &both)?;
        self.guest(subject, &say("Your meetings are cancelled", &[])?, &intro, false, None, extra)?;
        let intro = if by_guest {
            format!("{guest} cancelled {count} meetings of {title}.")
        } else {
            format!("You cancelled {count} meetings of {title} with {guest}.")
        };
        let reason = self.reason()?;
        self.owner(format!("{guest} cancelled {count} meetings"), "Bookings cancelled", &intro, None, reason)
    }

    #[allow(clippy::too_many_lines)] // One match, with what each email says.
    fn make(mut self) -> Result<Vec<Made>, JsValue> {
        if matches!(self.kind, "booked" | "moved" | "cancelled") {
            self.others()?;
        }
        if let Some(run) = &self.c.run
            && matches!(self.kind, "booked" | "cancelled")
        {
            self.about_run(run.len())?;
            return Ok(self.mails);
        }
        let (guest, title, name) = (&self.b.guest_name, &self.et.title, self.name.clone());
        let (by, doer) = (self.c.by.as_deref(), self.host.doer.as_deref().unwrap_or("You"));
        let lead = self.host.lead.as_deref().filter(|l| !l.is_empty());
        let day = self.day.clone();
        let (host, both) = ([("name", name.as_str()), ("day", &day)], [("event", title.as_str()), ("name", &name)]);
        let plain = |key: &str| say(key, &[]);
        let hour12 = self.hour12.clone();
        let release_at = self.b.release_at.unwrap_or_default();
        let deadline = |tz: &str| dated(release_at, &day_in(tz, &[("hour", "numeric".into()), ("minute", "2-digit".into()), ("hour12", hour12.clone())])?);
        match self.kind {
            "booked" => {
                let intro = say("You're booked with {name}.", &host)?;
                self.guest(say("{event} with {name} is booked", &both)?, &plain("Your meeting is booked")?, &intro, true, Some("REQUEST"), None)?;
                self.owner(format!("New booking from {guest}"), "New booking", &format!("{guest} booked {title}."), Some("REQUEST"), None)?;
            }
            "requested" => {
                let intro = say("{name} will confirm it soon. You'll get an email either way.", &host)?;
                self.guest(say("You asked to book {event} with {name}", &both)?, &plain("Your request is sent")?, &intro, true, None, None)?;
                let next = lead.map_or("Approve or decline it in your bookings.".into(), |lead| format!("{lead} can approve or decline it."));
                self.owner(format!("{guest} asked to book {title}"), "New request", &format!("{guest} asked for {title}. {next}"), None, None)?;
            }
            "declined" => {
                let intro = say("{name} can't make this time. You can ask for another time.", &host)?;
                self.guest(say("{event} with {name} wasn't confirmed", &both)?, &plain("Your request was declined")?, &intro, false, None, None)?;
                if let Some(doer) = self.host.doer.as_deref().filter(|d| !d.is_empty()) {
                    let reason = self.reason()?;
                    self.owner(format!("{guest}'s request was declined"), "Request declined", &format!("{doer} declined {title} with {guest}."), None, reason)?;
                }
            }
            "moved" => {
                let intro = if self.c.handed {
                    say("Your meeting is at its new time, now with {name}.", &host)?
                } else if by == Some("guest") {
                    plain("Your meeting is at its new time.")?
                } else {
                    say("{name} moved your meeting to a new time.", &host)?
                };
                self.guest(say("{event} with {name} has moved", &both)?, &plain("Your meeting has moved")?, &intro, true, Some("REQUEST"), None)?;
                let intro = if by == Some("guest") { format!("{guest} moved {title} to a new time.") } else { format!("{doer} moved {title} with {guest}.") };
                self.owner(format!("{guest} moved their booking"), "Booking moved", &intro, Some("REQUEST"), None)?;
            }
            "handed" => {
                let lead = self.host.lead.as_deref().unwrap_or("undefined");
                let intro = format!("{title} with {guest} moved to a time you aren't free, so {lead} has it now. Your old time is free again.");
                self.owner(format!("{lead} has your meeting with {guest} now"), "Someone else has this meeting", &intro, Some("CANCEL"), None)?;
            }
            "cancelled" => {
                let (subject, heading) = (say("{event} with {name} is cancelled", &both)?, plain("Your meeting is cancelled")?);
                // A closed account has no booking page left, and its owner gets no mail.
                if self.c.closed {
                    let intro = say("{name} closed their booking account, so your meeting is cancelled.", &host)?;
                    self.guest(subject, &heading, &intro, false, Some("CANCEL"), None)?;
                    if let Some(lead) = lead {
                        let intro = format!("{lead} closed their booking account, so {title} with {guest} is cancelled.");
                        self.owner(format!("{title} with {guest} is cancelled"), "Booking cancelled", &intro, Some("CANCEL"), None)?;
                    }
                    return Ok(self.mails);
                }
                let intro = match by {
                    Some("unconfirmed") => plain("We didn't hear from you, so your meeting is cancelled. You can book a new time any time.")?,
                    Some("guest") => plain("Your meeting is cancelled. You can book a new time any time.")?,
                    _ => say("{name} cancelled your meeting. You can book a new time any time.", &host)?,
                };
                self.guest(subject, &heading, &intro, false, Some("CANCEL"), None)?;
                if by == Some("unconfirmed") {
                    let intro = format!("{guest} didn't confirm {title}, so the meeting is cancelled and people can book the time.");
                    self.owner(format!("{guest} didn't confirm"), "This time is free again", &intro, Some("CANCEL"), None)?;
                } else {
                    let intro = if by == Some("guest") { format!("{guest} cancelled {title}.") } else { format!("{doer} cancelled {title} with {guest}.") };
                    let reason = self.reason()?;
                    self.owner(format!("{guest} cancelled"), "Booking cancelled", &intro, Some("CANCEL"), reason)?;
                }
            }
            "remind24" => {
                let intro = say("A reminder of your meeting with {name} on {day}.", &host)?;
                self.guest(say("Reminder, {event} with {name} is coming up", &both)?, &plain("Your meeting is coming up")?, &intro, true, None, None)?;
            }
            "confirm" => {
                let mut intro = say("Let {name} know you'll be there on {day}.", &host)?;
                if release_at != 0.0 {
                    let time = deadline(&self.guest_zone)?;
                    intro = format!("{intro} {}", say("If we don't hear from you by {time}, your meeting may be cancelled.", &[("time", &time)])?);
                }
                let how = plain(if self.fixed { "You can cancel from the same page." } else { "You can pick another time or cancel from the same page." })?;
                let extra = Block::new(plain("Can't make it?")?, vec![how], None);
                self.guest(say("Are you coming to {event} with {name}?", &both)?, &plain("Are you coming?")?, &intro, false, None, Some(extra))?;
            }
            "release" => {
                let time = deadline(&self.guest_zone)?;
                let intro = say("We haven't heard from you. Confirm by {time}, or your meeting will be cancelled.", &[("time", &time)])?;
                self.guest(say("Still coming to {event} with {name}?", &both)?, &plain("Are you still coming?")?, &intro, false, None, None)?;
                let time = deadline(&self.zone)?;
                let intro = format!("{guest} hasn't confirmed {title}. If they don't by {time}, the meeting is cancelled and people can book the time.");
                self.owner(format!("{guest} hasn't confirmed"), "This time is about to be freed", &intro, None, None)?;
            }
            "kept" => {
                let intro = format!(
                    "{guest} hasn't confirmed {title}. We couldn't be sure they were warned in time, so the meeting stays. Reach them another way, or cancel it yourself."
                );
                self.owner(format!("{guest} hasn't confirmed"), "We kept your meeting", &intro, None, None)?;
            }
            "email_failed" => {
                let sent = if self.invited { " Your calendar sent its own invite, which may have reached them." } else { "" };
                let intro = format!("{guest} may not know when you're meeting. Check their address for a typo, or reach them another way.{sent}");
                self.owner(format!("{guest}'s booking email didn't arrive"), "Your guest's email didn't arrive", &intro, None, None)?;
            }
            "remind1" => {
                let intro = say("Your meeting with {name} starts soon.", &host)?;
                self.guest(
                    say("Reminder, {event} with {name} starts in an hour", &both)?,
                    &plain("Your meeting starts in an hour")?,
                    &intro,
                    true,
                    None,
                    None,
                )?;
            }
            _ => {}
        }
        Ok(self.mails)
    }
}

#[cfg(test)]
mod tests {
    use super::{fold, ics_text, ics_time};

    #[test]
    fn a_line_is_folded_by_its_octets() {
        assert_eq!(fold(&"a".repeat(75)), "a".repeat(75));
        assert_eq!(fold(&"a".repeat(150)), format!("{}\r\n {}\r\n a", "a".repeat(75), "a".repeat(74)));
        assert_eq!(fold(&"é".repeat(40)), format!("{}\r\n {}", "é".repeat(37), "é".repeat(3)));
    }

    #[test]
    fn a_text_cannot_end_its_line() {
        assert_eq!(ics_text("a\r\nb\rc\n\r\nd\\;,\t\u{7}"), "a\\nb\\nc\\n\\nd\\\\\\;\\,\t");
        assert_eq!(ics_time(1_798_794_061_007.0), "20270101T090101Z");
    }
}
