// The menu bar: the mark, what the panel under it says, and the look at the server every five minutes that feeds both
// the panel and the notifications. Names and titles stay in memory. On disk are only the server, booking ids and start times.

use crate::meetings::{self, MINUTE, Meeting, Seen, Status};
use crate::model::{self, Booking, Profile};
use crate::server::{self, Fail, Session};
use crate::signin;
use crate::version::Standing;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};
use tray_icon::{MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// How far ahead "Next is" still says the weekday alone.
const WEEK: i64 = 6 * 24 * 60 * MINUTE;

/// What is known. The panel and Today are both drawn from it, so nothing asks the server twice.
#[derive(Default)]
pub struct Shown {
    /// False until the keychain has been read, so nobody is shown as signed out before that.
    pub started: bool,
    pub signed_in: bool,
    /// The last look failed: what's here is old, or there's nothing yet when `checked` is None.
    pub away: bool,
    /// The server no longer takes this version. Nothing more is asked, and nothing is thrown away.
    pub too_old: bool,
    list: Vec<Meeting>,
    /// Today's rows, as `model::bookings` reads them.
    pub bookings: Vec<Booking>,
    /// When the list last arrived.
    pub checked: Option<i64>,
    /// The owner's booking link.
    pub link: Option<String>,
    pub profile: Option<Profile>,
    /// Where a newer version is, when there is one and it has a download page.
    pub update: Option<String>,
}

impl Shown {
    /// Only for the pictures: the panel reads this list.
    #[cfg(feature = "pictures")]
    pub fn set_meetings(&mut self, list: Vec<Meeting>) {
        self.list = list;
    }

    /// The web link of a meeting in the list, for its Join button.
    pub fn join_link(&self, id: &str) -> Option<String> {
        self.list.iter().find(|m| m.id == id)?.join.clone()
    }
}

/// What the panel says. Empty words are left out.
#[derive(Debug, Default, PartialEq)]
pub struct Panel {
    pub when: String,
    pub head: String,
    pub sub: String,
    /// The id of the meeting whose Join button shows.
    pub join: Option<String>,
    /// Under "Later today": the time, then who and what.
    pub later: Vec<(String, String)>,
    pub signed_in: bool,
}

pub fn panel(s: &Shown, name: &str, now: i64) -> Panel {
    let me = s.profile.clone().unwrap_or(Profile { name: String::new(), handle: String::new(), zone: None, hour12: true, emails: false });
    let time = |ms| model::time(ms, &me);
    let today = |ms: i64| model::day(ms, &me) == model::day(now, &me) && (ms - now).abs() < 48 * 60 * MINUTE;
    let next = meetings::next(&s.list, now);
    let soon = next.filter(|n| today(n.start) || n.start <= now);
    let mut out = Panel { signed_in: s.signed_in, ..Panel::default() };
    if !s.started {
        // The keychain isn't read yet: neither signed out nor offered a sign-in.
        out.signed_in = true;
        out.head = "Checking your bookings".into();
    } else if !s.signed_in {
        out.head = "You’re signed out".into();
    } else if s.too_old {
        out.head = format!("Update {name} to keep using it");
        out.sub = "This version is too old to sign in safely.".into();
    } else if s.away {
        // shortcut: the Mac isn't asked whether it's offline, so it says the server can't be reached. Add when wanted.
        out.head = format!("We can’t reach {name}");
        let soon = soon.map(|m| format!("{}, {}.", m.who, time(m.start)));
        let checked = s.checked.map(|at| format!("Checked at {}.", time(at)));
        out.sub = [soon, checked].into_iter().flatten().collect::<Vec<_>>().join(" ");
    } else if s.checked.is_none() {
        out.head = "Checking your bookings".into();
    } else if let Some(m) = soon {
        let mins = (m.start - now + MINUTE - 1).div_euclid(MINUTE);
        out.when = match mins {
            ..=0 => "Now".into(),
            1 => "Next, in 1 minute".into(),
            2..60 => format!("Next, in {mins} minutes"),
            _ => "Next, today".into(),
        };
        out.head = format!("{}, {}", m.who, time(m.start));
        out.sub = std::iter::once(m.title.as_str()).chain(m.place.as_deref()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
    } else {
        out.head = "Nothing booked today".into();
        if let Some(n) = next {
            let day = model::day(n.start, &me);
            let day = if n.start - now < WEEK { day.split(' ').next().unwrap_or_default() } else { &day };
            out.sub = format!("Next is {}, {day} at {}.", n.who, time(n.start));
        }
    }
    if let (true, false, Some(soon)) = (s.signed_in, s.away || s.too_old, soon) {
        out.join = soon.join.is_some().then(|| soon.id.clone());
        let mut later: Vec<&Meeting> = Vec::new();
        for m in s.list.iter().filter(|m| m.status == Status::Confirmed && m.start > soon.start && today(m.start)) {
            // A group session is one row, however many guests share it.
            if !later.iter().any(|l| l.start == m.start && l.title == m.title) {
                later.push(m);
            }
        }
        out.later = later.into_iter().take(5).map(|m| (time(m.start), format!("{}, {}", m.who, m.title))).collect();
    }
    out
}

/// Where the panel's left edge goes: centred under the mark, and always whole on its screen.
pub fn beside(mark: f64, width: f64, left: f64, right: f64, gap: f64) -> f64 {
    (mark - width / 2.0).min(right - width - gap).max(left + gap)
}

/// The mark in the menu bar. Made on the main thread, once the app runs.
pub fn mark(name: &str, clicked: impl Fn() + Send + Sync + 'static) -> Result<TrayIcon, String> {
    let image = image::load_from_memory(include_bytes!("../../desktop/src-tauri/icons/menu-bar.png")).map_err(|e| e.to_string())?.into_rgba8();
    let (width, height) = image.dimensions();
    let icon = tray_icon::Icon::from_rgba(image.into_raw(), width, height).map_err(|e| e.to_string())?;
    TrayIconEvent::set_event_handler(Some(move |e| {
        if let TrayIconEvent::Click { button_state: MouseButtonState::Up, .. } = e {
            clicked();
        }
    }));
    TrayIconBuilder::new().with_id("menu-bar").with_icon(icon).with_icon_as_template(true).with_tooltip(name).build().map_err(|e| e.to_string())
}

pub fn notify(#[cfg_attr(windows, allow(unused_variables))] id: &str, title: &str, body: &str) {
    // Fails after the first time, which is fine: it's the same app.
    #[cfg(target_os = "macos")]
    let _ = notify_rust::set_application(id);
    if let Err(e) = notify_rust::Notification::new().summary(title).body(body).show() {
        eprintln!("the notification didn't show: {e}");
    }
}

/// What the screens tell the watch.
pub enum Ask {
    SignedIn(Session),
    SignedOut,
    /// The panel was opened, so its list should be fresh.
    Opened,
    /// Look now: something was just approved or changed, or the window came forward.
    Again,
}

/// What the watch tells the screens.
pub enum Tell {
    Draw,
    /// The server turned the session down, and nothing newer is saved.
    SignedOut,
    /// This app is too old to sign in. The page to update from, or empty.
    TooOld(String),
}

fn held(shown: &Mutex<Shown>) -> MutexGuard<'_, Shown> {
    shown.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> i64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0))
}

struct Watch<'a> {
    id: &'a str,
    folder: &'a Path,
    shown: &'a Mutex<Shown>,
    session: Option<Session>,
    seen: Option<Seen>,
    /// When the list was last asked for, and when the owner's settings and the newest version were.
    last: Option<i64>,
    settled: Option<i64>,
}

/// Runs on a thread of its own until `inbox` closes. A saved session is looked at before any window has been open.
pub fn watch(id: &str, folder: &Path, shown: &Mutex<Shown>, inbox: &Receiver<Ask>, tell: impl Fn(Tell)) {
    let mut me = Watch { id, folder, shown, session: None, seen: None, last: None, settled: None };
    if let Some(session) = server::chosen(folder).and_then(|s| signin::saved(id, &s)) {
        let known = fs::read_to_string(folder.join("bookings.json")).unwrap_or_default();
        let seen = meetings::load(&known, session.server());
        me.signed_in(session);
        me.seen = seen;
    }
    held(shown).started = true;
    loop {
        if let Some(session) = me.session.clone().filter(|_| !held(shown).too_old) {
            let every = if held(shown).away { MINUTE } else { meetings::EVERY };
            if meetings::due(me.last, now(), every) {
                me.last = Some(now());
                match me.look(&session, &tell) {
                    Ok(()) => {}
                    Err(Fail::SignedOut) => {
                        signin::ended(id, &session);
                        // One saved since, by signing in again, stays and is used.
                        if let Some(newer) = signin::saved(id, session.server()) {
                            me.signed_in(newer);
                        } else {
                            me.signed_out();
                            // Chosen by the person: the sign-in screen, not "You're signed out".
                            if !signin::left(&session) {
                                tell(Tell::SignedOut);
                            }
                        }
                    }
                    Err(_) => held(shown).away = true,
                }
            }
        }
        tell(Tell::Draw);
        // Woken every 20 seconds, so a Mac that slept asks soon after it wakes.
        match inbox.recv_timeout(Duration::from_secs(20)) {
            Ok(Ask::SignedIn(session)) => {
                // The same server's known bookings still count.
                let seen = me.session.as_ref().is_some_and(|s| s.server() == session.server()).then(|| me.seen.take()).flatten();
                me.signed_in(session);
                me.seen = seen;
                // Before the first look, so the window shows it's loading and not the sign-in button.
                tell(Tell::Draw);
            }
            Ok(Ask::SignedOut) => me.signed_out(),
            Ok(Ask::Opened) if meetings::due(me.last, now(), MINUTE) => me.last = None,
            Ok(Ask::Again) => me.last = None,
            Err(RecvTimeoutError::Disconnected) => return,
            _ => {}
        }
    }
}

impl Watch<'_> {
    fn signed_in(&mut self, session: Session) {
        *held(self.shown) = Shown { started: true, signed_in: true, ..Shown::default() };
        (self.session, self.seen, self.last, self.settled) = (Some(session), None, None, None);
    }

    fn signed_out(&mut self) {
        *held(self.shown) = Shown { started: true, ..Shown::default() };
        (self.session, self.seen, self.last, self.settled) = (None, None, None, None);
        let _ = fs::remove_file(self.folder.join("bookings.json"));
    }

    fn look(&mut self, session: &Session, tell: &impl Fn(Tell)) -> Result<(), Fail> {
        // The version, the link and the clock hardly ever change, so once an hour is enough.
        if meetings::due(self.settled, now(), 60 * MINUTE) {
            let update = match server::current(session.server()) {
                Standing::Current => None,
                Standing::Newer(page) => Some(page),
                Standing::TooOld(page) => {
                    // The session isn't used, now or later.
                    let mut s = held(self.shown);
                    (s.too_old, s.update) = (true, Some(page.clone()).filter(|p| !p.is_empty()));
                    drop(s);
                    tell(Tell::TooOld(page));
                    return Ok(());
                }
            };
            held(self.shown).update = update.filter(|p| !p.is_empty());
            let reply = server::call(session, "get_profile", &json!({}))?;
            let own = server::call(session, "get_custom_domain", &json!({})).map_or(Value::Null, |mut v| v["result"]["domain"].take());
            let mut s = held(self.shown);
            s.link = meetings::link(session.server(), &reply["result"], &own);
            // Without it nothing can be drawn, so it's asked for again with the list, not in an hour.
            s.profile = Some(model::profile(&reply).map_err(|_| Fail::Away)?);
            self.settled = Some(now());
        }
        // When the list was asked for, so a button doesn't trust a list older than its own answer.
        let asked = now();
        let reply = server::call(session, "list_bookings", &json!({ "include_cancelled": true }))?;
        let list = meetings::read(&reply).map_err(|_| Fail::Away)?;
        let bookings = model::bookings(&reply).map_err(|_| Fail::Away)?;
        let (changes, seen) = meetings::changes(self.seen.as_ref(), &list);
        let profile = {
            let mut s = held(self.shown);
            (s.list, s.bookings, s.away, s.checked) = (list, bookings, false, Some(asked));
            s.profile.clone()
        };
        // Kept before telling, so a crash can't tell the same thing twice.
        let kept = fs::create_dir_all(self.folder).and_then(|()| fs::write(self.folder.join("bookings.json"), meetings::save(session.server(), &seen)));
        if let Err(e) = kept {
            eprintln!("the known bookings weren't kept: {e}");
        }
        self.seen = Some(seen);
        let changes = meetings::not_own(changes);
        if !changes.is_empty() {
            let me = profile.unwrap_or(Profile { name: String::new(), handle: String::new(), zone: None, hour12: true, emails: false });
            let written: Vec<String> =
                changes.iter().map(|c| format!("{} at {}", model::day(c.meeting().start, &me), model::time(c.meeting().start, &me))).collect();
            for (title, body) in meetings::notices(&changes, &written) {
                notify(self.id, &title, &body);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: i64 = 1_800_014_400_000; // 2027-01-15 12:00 UTC

    fn meeting(id: &str, start: i64, title: &str) -> Meeting {
        Meeting {
            id: id.into(),
            start,
            end: start + 30 * MINUTE,
            title: title.into(),
            guest: "Sam".into(),
            who: "Sam".into(),
            status: Status::Confirmed,
            place: None,
            join: Some("https://meet.example/secret".into()),
        }
    }

    fn shown(list: Vec<Meeting>) -> Shown {
        let me = Profile { name: String::new(), handle: String::new(), zone: Some(chrono_tz::UTC), hour12: false, emails: false };
        Shown { started: true, signed_in: true, checked: Some(NOON), profile: Some(me), list, ..Shown::default() }
    }

    #[test]
    fn signing_out_forgets_the_known_bookings() {
        let folder = std::env::temp_dir().join(format!("calvio-signed-out-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("bookings.json"), "{}").unwrap();
        let shown = Mutex::new(shown(vec![meeting("a", NOON, "Intro")]));
        let mut watch = Watch { id: "test", folder: &folder, shown: &shown, session: None, seen: None, last: None, settled: None };
        watch.signed_out();
        assert!(!folder.join("bookings.json").exists());
        assert!(!held(watch.shown).signed_in && held(watch.shown).bookings.is_empty());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_panel_is_always_whole_on_its_screen() {
        assert!((beside(700.0, 300.0, 0.0, 1440.0, 8.0) - 550.0).abs() < 0.1);
        assert!((beside(1430.0, 300.0, 0.0, 1440.0, 8.0) - 1132.0).abs() < 0.1, "a mark at the right edge");
        assert!((beside(-1430.0, 300.0, -1440.0, 0.0, 8.0) + 1432.0).abs() < 0.1, "a second screen on the left");
    }

    #[test]
    fn the_panel_says_the_next_meeting_and_one_row_for_each_later_time() {
        let later = NOON + 90 * MINUTE;
        let s = shown(vec![meeting("a", NOON + 5 * MINUTE, "Intro"), meeting("b", later, "Class"), meeting("c", later, "Class"), meeting("d", later, "Intro")]);
        let p = panel(&s, "Calvio", NOON);
        assert_eq!((p.when.as_str(), p.head.as_str(), p.sub.as_str()), ("Next, in 5 minutes", "Sam, 12:05", "Intro"));
        assert_eq!(p.join.as_deref(), Some("a"));
        assert_eq!(p.later, [("13:30".to_string(), "Sam, Class".to_string()), ("13:30".to_string(), "Sam, Intro".to_string())]);
        assert_eq!(s.join_link("a").as_deref(), Some("https://meet.example/secret"));
    }

    #[test]
    fn the_panel_says_when_there_is_nothing_today_or_no_answer() {
        let s = shown(vec![meeting("a", NOON + 3 * 24 * 60 * MINUTE, "Intro")]);
        let p = panel(&s, "Calvio", NOON);
        assert_eq!((p.head.as_str(), p.sub.as_str(), p.join), ("Nothing booked today", "Next is Sam, Monday at 12:00.", None));
        let p = panel(&Shown { away: true, ..shown(vec![meeting("a", NOON + MINUTE, "Intro")]) }, "Calvio", NOON);
        assert_eq!((p.head.as_str(), p.sub.as_str(), p.later.len()), ("We can’t reach Calvio", "Sam, 12:01. Checked at 12:00.", 0));
        assert_eq!(panel(&Shown { started: true, ..Shown::default() }, "Calvio", NOON).head, "You’re signed out");
        assert_eq!(panel(&Shown::default(), "Calvio", NOON).head, "Checking your bookings", "before the keychain is read");
    }
}
