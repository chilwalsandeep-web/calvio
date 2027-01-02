//! What people change in a team, for its admins. Which tools count, and who may read it, is decided in TypeScript.

use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use serde_json::value::RawValue;
use serde_json::{Map, Value};
use slots::DAY;
use wasm_bindgen::prelude::*;

use crate::d1::{D1Database, Statement, first, num, opt, rows, run, statement};
use crate::{failed, iso, json, parse, text_of, trim, truthy};

const KEEP_DAYS: i64 = 365;
const PAGE: usize = 50;
const SETTINGS: &str = "SELECT e.*, (SELECT json_group_array(user_id) FROM (SELECT user_id FROM event_type_hosts WHERE event_type_id = e.id ORDER BY position)) AS hosts FROM event_types e WHERE id = ?";
const SHARED: &str = "SELECT fields, locked, (SELECT json_group_array(user_id) FROM (SELECT user_id FROM event_types WHERE managed_id = m.id AND active = 1 ORDER BY user_id)) AS members FROM managed_types m WHERE id = ?";
const TO_BOOK: &str = "SELECT e.team_id AS team, e.title AS target FROM team_pages p JOIN event_types e ON e.team_id = p.team_id AND e.slug = ?2 || '~' || p.team_id WHERE p.handle = ?1";
const BOOKED: &str = "SELECT e.team_id AS team, e.title AS target, b.user_id AS member, b.start_utc AS start FROM bookings b JOIN event_types e ON e.id = b.event_type_id WHERE b.id = ? AND e.team_id IS NOT NULL";
const TYPE: &str = "SELECT team_id AS team, title AS target FROM event_types WHERE id = ?1 AND active = 1 AND team_id IS NOT NULL UNION ALL SELECT team_id, json_extract(fields, '$.title') FROM managed_types WHERE id = ?1";

/// An event type's settings in the database's order, each as its own JSON, so a change is told by comparing text.
#[derive(Default)]
struct Settings(Vec<(String, Box<RawValue>)>);
impl<'de> Deserialize<'de> for Settings {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct InOrder;
        impl<'de> de::Visitor<'de> for InOrder {
            type Value = Settings;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Settings, A::Error> {
                let mut all = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    all.push(entry);
                }
                Ok(Settings(all))
            }
        }
        d.deserialize_map(InOrder)
    }
}
impl Serialize for Settings {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut map = s.serialize_map(Some(self.0.len()))?;
        for (k, v) in &self.0 {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}
impl Settings {
    fn get(&self, key: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.get())
    }
}

/// Before a change, to tell what's different after.
#[derive(Serialize, Deserialize)]
struct Was {
    id: String,
    now: Settings,
}

#[derive(Default, Serialize, Deserialize)]
struct Entry {
    team: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    target: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    member: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    was: Option<Was>,
}

/// An event type's settings and who has it. The dashboard sends every setting on each save, so only comparing says what changed.
async fn settings(db: &D1Database, id: &str) -> Result<Settings, JsValue> {
    #[derive(Deserialize)]
    struct Shared {
        fields: String,
        locked: Value,
        members: Value,
    }
    if let Some(own) = first(db, SETTINGS, &[id.into()]).await? {
        return Ok(own);
    }
    let Some(m) = first::<Shared>(db, SHARED, &[id.into()]).await? else { return Ok(Settings::default()) };
    // Through JavaScript's own JSON, so the same settings are always the same text.
    let mut all: Settings = parse(&String::from(js_sys::JSON::stringify(&js_sys::JSON::parse(&m.fields)?)?))?;
    for (k, v) in [("locked", m.locked), ("members", m.members)] {
        let v = serde_json::value::to_raw_value(&v).map_err(|e| failed(&e))?;
        // One that's there keeps its place.
        match all.0.iter_mut().find(|(had, _)| had == k) {
            Some((_, was)) => *was = v,
            None => all.0.push((k.into(), v)),
        }
    }
    Ok(all)
}

fn differs(before: &Settings, after: &Settings) -> String {
    let changed = after.0.iter().filter(|(k, v)| !matches!(k.as_str(), "kept_at" | "release_since") && before.get(k) != Some(v.get()));
    let said: Vec<_> = changed
        .map(|(k, _)| match k.as_str() {
            "slug" => "link".into(),
            "minutes" => "length".into(),
            "locked" => "what's locked".into(),
            k => k.replace('_', " "),
        })
        .collect();
    said.join(", ")
}

fn text<'a>(a: &'a Map<String, Value>, key: &str) -> &'a str {
    a.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// What a change is about, looked up first, as the change can delete it. null when it's not team work.
/// `kind` is what the tool changes, and `team` the team, where it's already known.
#[wasm_bindgen]
pub async fn about_team(db: D1Database, kind: String, tool: String, args: String, team: String) -> Result<String, JsValue> {
    let a: Map<String, Value> = parse(&args)?;
    let about = match kind.as_str() {
        "booking" => about_booking(&db, &tool, &a).await?,
        "type" if tool == "create_event_type" => {
            a.contains_key("team_id").then(|| Entry { team: text(&a, "team_id").into(), target: Some(text(&a, "title").into()), ..Entry::default() })
        }
        "type" => {
            let id = text(&a, "id");
            match first::<Entry>(&db, TYPE, &[id.into()]).await? {
                Some(e) if tool != "delete_event_type" => Some(Entry { was: Some(Was { id: id.into(), now: settings(&db, id).await? }), ..e }),
                e => e,
            }
        }
        _ => Some(about_the_team(&tool, &a, team)),
    };
    json(&about)
}

async fn about_booking(db: &D1Database, tool: &str, a: &Map<String, Value>) -> Result<Option<Entry>, JsValue> {
    #[derive(Deserialize)]
    struct Found {
        #[serde(flatten)]
        entry: Entry,
        start: Option<f64>,
    }
    let found: Option<Found> = if tool == "book" {
        match text(a, "team") {
            "" => None,
            team => first(db, TO_BOOK, &[team.into(), text(a, "slug").into()]).await?,
        }
    } else {
        let id = Some(text(a, "id")).filter(|id| !id.is_empty()).unwrap_or(text(a, "booking_id"));
        first(db, BOOKED, &[id.into()]).await?
    };
    Ok(found.map(|Found { entry, start }| {
        let at = if matches!(tool, "book" | "reschedule_booking") { js_sys::Date::parse(&text_of(a.get("start"))) } else { start.unwrap_or(0.0) };
        Entry { detail: (at != 0.0 && !at.is_nan()).then(|| iso(at)), ..entry }
    }))
}

fn about_the_team(tool: &str, a: &Map<String, Value>, team: String) -> Entry {
    let detail = match tool {
        "set_team_rules" => {
            let places = a.contains_key("places").then(|| "meeting places".to_owned());
            let kept =
                a.get("keep_days").map(|d| if d.is_null() { "guest details kept".into() } else { format!("guest details kept {} days", text_of(Some(d))) });
            [places, kept].into_iter().flatten().collect::<Vec<_>>().join(", ")
        }
        "invite_member" => Some(text(a, "role")).filter(|r| !r.is_empty()).unwrap_or("member").into(),
        _ => {
            let given = ["role", "handle", "name"].iter().filter_map(|k| a.get(*k)).find(|v| !v.is_null());
            trim(given.and_then(Value::as_str).unwrap_or_default()).into()
        }
    };
    let member = a.get("member_id").filter(|m| truthy(m)).map(|m| m.as_str().unwrap_or_default().into());
    Entry { team, member, detail: Some(detail).filter(|d| !d.is_empty()), ..Entry::default() }
}

#[derive(Deserialize)]
struct Done {
    tool: String,
    actor: String,
    via: Option<String>,
    entry: Entry,
    /// The team's id from the change's own answer, for one that's new.
    team: Option<String>,
}

/// Writes the change down once it's done. One that changed nothing isn't.
#[wasm_bindgen]
pub async fn log_team(db: D1Database, done: String) -> Result<(), JsValue> {
    let Done { tool, actor, via, entry: e, team } = parse(&done)?;
    let Some(team) = Some(e.team).filter(|t| !t.is_empty()).or(team).filter(|t| !t.is_empty()) else { return Ok(()) };
    let detail = match e.was {
        Some(was) => match differs(&was.now, &settings(&db, &was.id).await?) {
            none if none.is_empty() => return Ok(()),
            changed => Some(changed),
        },
        None => e.detail,
    };
    let bind = [team.into(), actor.into(), opt(via), tool.into(), opt(e.target), opt(e.member), opt(detail), js_sys::Date::now().into()];
    run(&db, "INSERT INTO team_log (team_id, actor_id, via, action, target, member, detail, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)", &bind).await?;
    Ok(())
}

#[derive(Deserialize)]
struct Row {
    id: i64,
    at: f64,
    via: Option<String>,
    action: String,
    target: Option<String>,
    detail: Option<String>,
    actor: Option<String>,
    #[serde(rename = "self")]
    own: Option<i64>,
    name: Option<String>,
}
impl Row {
    fn who(&self) -> &str {
        self.name.as_deref().unwrap_or("someone")
    }
    fn target(&self) -> &str {
        self.target.as_deref().unwrap_or("an event type")
    }
    fn own(&self) -> bool {
        self.own.is_some_and(|n| n != 0)
    }
    /// Words after the sentence, when there's anything to add.
    fn more(&self, before: &str, after: &str) -> String {
        self.detail.as_deref().filter(|d| !d.is_empty()).map_or_default(|d| format!("{before}{d}{after}"))
    }
    fn role(&self) -> &str {
        match self.detail.as_deref() {
            Some("admin") => "an admin",
            Some("member") => "a member",
            Some("read_only") => "view only",
            // What an older line without a role has always said.
            _ => "undefined",
        }
    }
    fn theirs(&self) -> String {
        match &self.name {
            Some(name) if !name.is_empty() && !self.own() => format!("{name}'s booking of {}", self.target()),
            _ => format!("a booking of {}", self.target()),
        }
    }
    /// How the log says it, and whether it's about a meeting.
    fn said(&self) -> (String, bool) {
        let team = |s: String| (s, false);
        let meeting = |did: &str| (format!("{did} {}", self.theirs()), true);
        match self.action.as_str() {
            "create_team" => team("Made the team".into()),
            "rename_team" => team(format!("Renamed the team{}", self.more(" to ", ""))),
            "set_team_address" => team(format!("Changed the team's address{}", self.more(" to ", ""))),
            "invite_member" if self.detail.as_deref() == Some("read_only") => team("Invited someone to view".into()),
            "invite_member" => team(format!("Invited someone as {}", self.role())),
            "revoke_invite" => team("Stopped an invite".into()),
            "join_team" => team("Joined the team".into()),
            "set_member_role" => team(format!("Made {} {}", self.who(), self.role())),
            "remove_member" if self.own() => team("Left the team".into()),
            "remove_member" => team(format!("Removed {}", self.who())),
            // "null" is what a line without a detail has always said.
            "set_team_rules" => team(format!("Changed the team's rules ({})", self.detail.as_deref().unwrap_or("null"))),
            "suspend_member" => team(format!("Suspended {}", self.who())),
            "reactivate_member" => team(format!("Brought {} back", self.who())),
            "create_event_type" => team(format!("Added {}", self.target())),
            "update_event_type" => team(format!("Changed {}{}", self.target(), self.more(" (", ")"))),
            "delete_event_type" => team(format!("Deleted {}", self.target())),
            "book" => (format!("Booked {} for a guest", self.target()), true),
            "mark_coming" => meeting("Marked the guest as coming for"),
            "keep_booking" => meeting("Kept"),
            "mark_no_show" => meeting("Marked a no-show for"),
            "approve_booking" => meeting("Approved"),
            "decline_booking" => meeting("Declined"),
            "reschedule_booking" => meeting("Moved"),
            "cancel_booking" => meeting("Cancelled"),
            other => team(other.into()),
        }
    }
}

/// What changed in a team, newest first.
#[wasm_bindgen]
pub async fn list_team_log(db: D1Database, team: String, before: f64, member: Option<String>) -> Result<String, JsValue> {
    #[derive(Serialize)]
    struct Line {
        id: i64,
        at: String,
        who: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        with_ai: Option<String>,
        what: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        meeting: Option<String>,
    }
    #[derive(Serialize)]
    struct Page {
        entries: Vec<Line>,
        /// `before` for the next page.
        #[serde(skip_serializing_if = "Option::is_none")]
        older: Option<i64>,
    }
    let sql = format!(
        "SELECT l.id, l.at, l.via, l.action, l.target, l.member, l.detail, u.name AS actor, l.member IS NOT NULL AND l.member IN (u.id, u.account_sub) AS self,
      (SELECT name FROM users m WHERE m.id = l.member OR m.account_sub = l.member LIMIT 1) AS name
    FROM team_log l LEFT JOIN users u ON u.id = l.actor_id WHERE l.team_id = ?1 AND l.id < ?2 AND (?3 IS NULL OR ?3 IN (u.id, u.account_sub)) ORDER BY l.id DESC LIMIT {}",
        PAGE + 1
    );
    let list: Vec<Row> = rows(&db, &sql, &[team.into(), before.into(), opt(member)]).await?;
    let older = (list.len() > PAGE).then(|| list[PAGE - 1].id);
    let entries = list.into_iter().take(PAGE).map(|r| {
        let (what, meeting) = r.said();
        let some = |v: Option<String>| v.filter(|v| !v.is_empty());
        Line {
            id: r.id,
            at: iso(r.at),
            who: r.actor.unwrap_or_else(|| "A deleted account".into()),
            with_ai: some(r.via),
            what,
            meeting: some(r.detail).filter(|_| meeting),
        }
    });
    json(&Page { entries: entries.collect(), older })
}

#[wasm_bindgen]
pub async fn tidy_team_log(db: D1Database, now: f64) -> Result<(), JsValue> {
    run(&db, "DELETE FROM team_log WHERE id IN (SELECT id FROM team_log WHERE at < ? ORDER BY at LIMIT 500)", &[num(now as i64 - KEEP_DAYS * DAY)]).await?;
    Ok(())
}

/// As people type a name without the right keyboard: no marks, no capitals, and letters that don't come apart written out.
fn plain(v: &str) -> String {
    let marks = js_sys::RegExp::new(r"\p{M}", "gu");
    let lower = String::from(js_sys::JsString::from(v).normalize("NFKD").replace_by_pattern(&marks, "").to_lower_case());
    let mut out = String::with_capacity(lower.len());
    for c in lower.chars() {
        match c {
            '‘' | '’' | 'ʼ' => out.push('\''),
            'ł' => out.push('l'),
            'ø' => out.push('o'),
            'đ' | 'ð' => out.push('d'),
            'ß' => out.push_str("ss"),
            'æ' => out.push_str("ae"),
            'œ' => out.push_str("oe"),
            'þ' => out.push_str("th"),
            'ı' => out.push('i'),
            c => out.push(c),
        }
    }
    out
}

/// Takes someone out of the logs of teams they were in, for when their account is deleted: the lines stay, but nothing in them says who it was.
/// Titles and addresses are typed by hand, so one with their name in it goes. Better one too many than their name left behind.
/// The statements to run, as they go in one batch with the rest of the account.
#[wasm_bindgen(unchecked_return_type = "D1PreparedStatement[]")]
pub async fn forget_in_logs(db: D1Database, user: String, name: String, handles: Vec<String>) -> Result<Vec<Statement>, JsValue> {
    #[derive(Deserialize)]
    struct Typed {
        team_id: String,
        target: Option<String>,
        detail: Option<String>,
    }
    const IDS: &str = "SELECT ?1 UNION SELECT account_sub FROM users WHERE id = ?1";
    let (han, latin) = (js_sys::RegExp::new(r"\p{sc=Han}", "u"), js_sys::RegExp::new(r"^\p{sc=Latin}", "u"));
    let apart = name.split(|c: char| crate::is_space(c) || matches!(c, '.' | ',' | '_' | '-'));
    let mut names: Vec<String> = [name.as_str()]
        .into_iter()
        .chain(apart)
        .chain(handles.iter().flat_map(|h| [h.as_str()].into_iter().chain(h.split('-'))))
        .map(|n| trim(&plain(n)).to_owned())
        .collect();
    names.sort_unstable();
    names.dedup();
    // One Chinese character can be a whole name, one letter is an initial.
    names.retain(|n| n.encode_utf16().nth(1).is_some() || han.test(n));
    // "Al" isn't in "Sales", but is in "Als intro". Only for Latin letters: other scripts may not put spaces between words. An address has none either.
    let in_title: Vec<js_sys::RegExp> = names
        .iter()
        .map(|n| {
            let mut x = String::new();
            for c in n.chars() {
                if ".*+?^${}()|[]\\".contains(c) {
                    x.push('\\');
                }
                x.push(c);
            }
            js_sys::RegExp::new(&if latin.test(n) { format!(r"(?<!\p{{L}}){x}s?(?!\p{{L}})") } else { x }, "u")
        })
        .collect();
    // Two lists of three, as Cloudflare's database refuses more than five SELECTs in one UNION.
    let sql = format!(
        "SELECT DISTINCT team_id, target, CASE WHEN action IN ('create_team', 'rename_team', 'set_team_address') THEN detail END AS detail FROM team_log WHERE team_id IN (
      SELECT team_id FROM team_log WHERE actor_id = ?1 OR member IN ({IDS}) UNION SELECT team_id FROM team_members WHERE user_id = ?1 UNION SELECT team_id FROM team_pages WHERE owner_id = ?1) OR team_id IN (
      SELECT e.team_id FROM event_type_hosts h JOIN event_types e ON e.id = h.event_type_id WHERE h.user_id = ?1
      UNION SELECT e.team_id FROM bookings b JOIN event_types e ON e.id = b.event_type_id WHERE b.user_id = ?1 OR b.id IN (SELECT booking_id FROM booking_hosts WHERE user_id = ?1)
      UNION SELECT m.team_id FROM event_types e JOIN managed_types m ON m.id = e.managed_id WHERE e.user_id = ?1)"
    );
    let typed: Vec<Typed> = rows(&db, &sql, &[user.as_str().into()]).await?;
    let mut all = vec![
        statement(&db, "UPDATE team_log SET via = 'AI' WHERE actor_id = ? AND via IS NOT NULL", &[user.as_str().into()])?,
        statement(&db, &format!("UPDATE team_log SET member = NULL WHERE member IN ({IDS})"), &[user.as_str().into()])?,
    ];
    for t in &typed {
        if let Some(target) = t.target.as_deref().filter(|v| in_title.iter().any(|x| x.test(&plain(v)))) {
            all.push(statement(&db, "UPDATE team_log SET target = NULL WHERE team_id = ? AND target = ?", &[t.team_id.as_str().into(), target.into()])?);
        }
    }
    for t in &typed {
        if let Some(detail) = t.detail.as_deref().filter(|v| names.iter().any(|n| plain(v).contains(n.as_str()))) {
            let sql = "UPDATE team_log SET detail = NULL WHERE team_id = ? AND detail = ? AND action IN ('create_team', 'rename_team', 'set_team_address')";
            all.push(statement(&db, sql, &[t.team_id.as_str().into(), detail.into()])?);
        }
    }
    Ok(all)
}
