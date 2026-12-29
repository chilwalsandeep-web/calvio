// Signing in to a booking server.
//
// The app opens the system browser at the server's /login?desktop=<port>.<challenge>. When the person has signed in
// there, the server sends a one-time code to this app's loopback address. The app swaps it, with the proof key only it
// knows, for a session token and keeps the token in the system keychain. Next launch, the session comes back from the
// keychain without opening the browser. `id` is the app's bundle identifier, so each app keeps its own sessions.

use crate::server::{Session, VERSION, agent, end_session, remember, server_from, token_ok};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD as B64};
#[cfg(target_os = "macos")]
use security_framework::item::{ItemClass, ItemSearchOptions, Reference, SearchResult};
#[cfg(target_os = "macos")]
use security_framework::os::macos::keychain::{KeychainUserInteractionLock, SecKeychain};
#[cfg(target_os = "macos")]
use security_framework::os::macos::passwords::find_generic_password;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use url::Url;

/// Which sign-in still counts: only the newest, and none started before Sign out.
struct Attempts(Mutex<Numbers>);

#[derive(Default)]
struct Numbers {
    newest: u64,
    /// The number Sign out took: nothing numbered before it may sign anyone in.
    signed_out: u64,
    /// The attempt whose browser page is open, or 0.
    waiting: u64,
}

static ATTEMPTS: Attempts = Attempts(Mutex::new(Numbers { newest: 0, signed_out: 0, waiting: 0 }));

impl Attempts {
    fn lock(&self) -> MutexGuard<'_, Numbers> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Cancels every older attempt, and numbers the next one.
    fn newest(&self) -> u64 {
        let mut n = self.lock();
        n.newest += 1;
        n.newest
    }

    fn sign_out(&self) {
        let mut n = self.lock();
        n.newest += 1;
        n.signed_out = n.newest;
    }

    /// None when `ticket` was cancelled. While it's held, nothing can cancel it.
    fn held(&self, ticket: u64) -> Option<MutexGuard<'_, Numbers>> {
        Some(self.lock()).filter(|n| n.newest == ticket)
    }

    fn live(&self, ticket: u64) -> bool {
        self.held(ticket).is_some()
    }

    /// The newest attempt has its browser page open and hasn't ended.
    fn waiting(&self) -> bool {
        let n = self.lock();
        n.waiting != 0 && n.waiting == n.newest
    }

    fn signed_out_since(&self, ticket: u64) -> bool {
        self.lock().signed_out > ticket
    }
}

/// Hold this for as long as the app runs, so no keychain box ever opens: a new build is refused what an older one
/// saved, and signs in again.
#[cfg(target_os = "macos")]
pub fn quiet_keychain() -> Option<KeychainUserInteractionLock> {
    SecKeychain::disable_user_interaction().ok()
}

/// The saved session, or None when there is none or this build may not read it. Nothing is deleted here: a keychain
/// that is only locked is refused too, and saving and signing out delete first anyway.
pub fn saved(id: &str, server: &str) -> Option<Session> {
    Session::new(server, &read(None, id, server)?)
}

/// Whether a sign-in is waiting for the browser, so the screen can say so.
pub fn waiting() -> bool {
    ATTEMPTS.waiting()
}

/// Stops a sign-in that is still waiting from saving anything.
pub fn cancel() {
    ATTEMPTS.sign_out();
}

/// The session last signed out of by choice, so its end isn't reported as the server turning it down.
static LEFT: Mutex<Option<Session>> = Mutex::new(None);

pub fn left(session: &Session) -> bool {
    LEFT.lock().unwrap_or_else(PoisonError::into_inner).as_ref() == Some(session)
}

/// The person pressed Sign out. The saved session goes even when the server can't be told: false then, so the screen
/// doesn't say it ended there.
pub fn sign_out(id: &str, session: &Session) -> bool {
    // First, so a sign-in still waiting can't save after this.
    cancel();
    *LEFT.lock().unwrap_or_else(PoisonError::into_inner) = Some(session.clone());
    // Before asking the server, which can take a while: a sign-in saved meanwhile must not be removed.
    forget(id, session.server());
    end_session(session)
}

/// Removes the saved session.
pub fn forget(id: &str, server: &str) {
    delete(None, id, server);
}

/// The server turned this session down. One saved since then, by signing in again, stays.
pub fn ended(id: &str, session: &Session) {
    if saved(id, session.server()).is_none_or(|s| s == *session) {
        forget(id, session.server());
    }
}

/// `keychain` is None for the person's own; tests name their own file.
#[cfg(target_os = "macos")]
fn read(keychain: Option<&SecKeychain>, service: &str, account: &str) -> Option<String> {
    let (secret, _) = find_generic_password(keychain.map(std::slice::from_ref), service, account).ok()?;
    String::from_utf8(secret.to_owned()).ok()
}

/// Deletes without reading. Through the item itself: deleting by search is refused for one an older build made.
#[cfg(target_os = "macos")]
fn delete(keychain: Option<&SecKeychain>, service: &str, account: &str) {
    let mut entry = ItemSearchOptions::new();
    entry.class(ItemClass::generic_password()).service(service).account(account).load_refs(true);
    if let Some(k) = keychain {
        entry.keychains(std::slice::from_ref(k));
    }
    for found in entry.search().unwrap_or_default() {
        if let SearchResult::Ref(Reference::KeychainItem(item)) = found {
            item.delete();
        }
    }
}

/// Saving over an entry reads it first, which fails on one an older build made, so it's deleted first.
#[cfg(target_os = "macos")]
fn write(keychain: Option<&SecKeychain>, service: &str, account: &str, token: &str) -> Result<(), String> {
    delete(keychain, service, account);
    let keychain = keychain.map_or_else(SecKeychain::default, |k| Ok(k.clone())).map_err(|e| e.to_string())?;
    keychain.set_generic_password(service, account, token.as_bytes()).map_err(|e| e.to_string())
}

// shortcut: nothing is kept on Windows yet, so nobody can sign in there. Use Windows Credential Manager.
#[cfg(windows)]
fn read(_: Option<&()>, _: &str, _: &str) -> Option<String> {
    None
}

#[cfg(windows)]
fn delete(_: Option<&()>, _: &str, _: &str) {}

#[cfg(windows)]
fn write(_: Option<&()>, _: &str, _: &str, _: &str) -> Result<(), String> {
    Err(NOT_ON_WINDOWS.into())
}

#[cfg(windows)]
const NOT_ON_WINDOWS: &str = "signing in doesn't work on Windows yet";

/// What the browser's later visits ask of the app while it waits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heard {
    /// The browser is open and the app is waiting for it. Only draw again: the browser stays in front.
    Waiting,
    /// A code didn't work. Say so and come forward; the app keeps waiting for a good one.
    Failed,
    /// The page's Open button: come forward.
    Open,
}

/// Why nobody was signed in.
#[derive(Debug, PartialEq)]
pub enum Failed {
    TooOld,
    /// A newer sign-in, or Sign out, replaced this one. Nothing to tell the person.
    Cancelled,
    Other(String),
}

/// Signs in to the server in the system browser, once the person has pressed Sign in. Blocks for up to ten minutes.
pub fn sign_in(id: &str, folder: &Path, name: &str, server: &str, heard: impl Fn(Heard) + Send + 'static) -> Result<Session, Failed> {
    let ticket = ATTEMPTS.newest();
    let save = |server: &str, token: &str| {
        // Held over the write, so it can't be cancelled between the check and the save.
        let _still = ATTEMPTS.held(ticket).ok_or("a newer sign-in replaced this one")?;
        write(None, id, server, token)?;
        // Signed in all the same: without this the address is only asked for again.
        if let Err(e) = remember(folder, server) {
            eprintln!("the server's address wasn't kept: {e}");
        }
        Ok(())
    };
    let done = sign_in_with(name, server, open_in_browser, save, heard, (&ATTEMPTS, ticket));
    let mut n = ATTEMPTS.lock();
    if n.waiting == ticket {
        n.waiting = 0;
    }
    done
}

#[cfg(target_os = "macos")]
fn open_in_browser(url: &str) -> Result<(), String> {
    let done = std::process::Command::new("/usr/bin/open").arg(url).status().map_err(|e| e.to_string())?;
    done.success().then_some(()).ok_or_else(|| "the browser didn't open".into())
}

/// Stops the sign-in before the browser opens, since it couldn't be kept.
#[cfg(windows)]
fn open_in_browser(_: &str) -> Result<(), String> {
    Err(NOT_ON_WINDOWS.into())
}

fn sign_in_with(
    name: &str,
    server: &str,
    open: impl FnOnce(&str) -> Result<(), String>,
    save: impl Fn(&str, &str) -> Result<(), String>,
    heard: impl Fn(Heard) + Send + 'static,
    (attempts, ticket): (&Attempts, u64),
) -> Result<Session, Failed> {
    let live = || attempts.live(ticket);
    let other = |e: &dyn std::fmt::Display| Failed::Other(e.to_string());
    let server = server_from(server).ok_or_else(|| other(&"not an address the app can sign in to"))?;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| other(&e))?;
    let port = listener.local_addr().map_err(|e| other(&e))?.port();
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| other(&e))?;
    let verifier = B64.encode(bytes);
    let challenge = B64.encode(Sha256::digest(verifier.as_bytes()));
    open(&format!("{server}/login?desktop={port}.{challenge}")).map_err(Failed::Other)?;
    if let Some(mut n) = attempts.held(ticket) {
        n.waiting = ticket;
    }
    heard(Heard::Waiting);

    // Anything on this computer can visit the loopback address. A visit with a wrong code is turned down by the server
    // (the code is tied to this proof key), so keep listening for the real one until the time is up.
    let waited = wait_for(
        &listener,
        Duration::from_secs(600),
        || !live(),
        |line| {
            let code = code_from_request(line)?;
            let done = if live() { redeem(&server, &code, &verifier, |token| save(&server, token)) } else { Err(Failed::Cancelled) };
            // Once it's saved it counts, even if a newer attempt has started meanwhile.
            let done = if done.is_ok() || live() { done } else { Err(Failed::Cancelled) };
            let page = end_page(name, &done);
            if let Err(Failed::Other(e)) = &done {
                eprintln!("desktop sign-in code didn't work: {e}");
                heard(Heard::Failed);
                return Some((page, None));
            }
            Some((page, Some(done)))
        },
    );
    let token = match waited {
        // Sign out removes what was saved, so it still wins.
        Ok(Ok(token)) if !attempts.signed_out_since(ticket) => token,
        Ok(Ok(_)) => return Err(Failed::Cancelled),
        _ if !live() => return Err(Failed::Cancelled),
        failed => failed.map_err(Failed::Other)??,
    };
    let session = Session::new(&server, &token).ok_or_else(|| other(&"no session in the reply"))?;

    // Keeps answering for a while, so the page's Open button can bring the app forward.
    let page = end_page(name, &Ok(String::new()));
    std::thread::spawn(move || {
        let _ = wait_for(
            &listener,
            Duration::from_secs(300),
            || false,
            |line| {
                line.starts_with("GET /open ").then(|| {
                    heard(Heard::Open);
                    (page.clone(), None::<()>)
                })
            },
        );
    });
    Ok(session)
}

/// Swaps the code for a session and saves it. Only after both is the person signed in.
fn redeem(server: &str, code: &str, verifier: &str, save: impl FnOnce(&str) -> Result<(), String>) -> Result<String, Failed> {
    let token = swap(server, code, verifier).map_err(|e| match e {
        ureq::Error::StatusCode(426) => Failed::TooOld,
        e => Failed::Other(e.to_string()),
    })?;
    if let Err(e) = save(&token) {
        // Not kept, so it isn't left open on the server either.
        if let Some(session) = Session::new(server, &token) {
            end_session(&session);
        }
        return Err(Failed::Other(e));
    }
    Ok(token)
}

/// Trades the one-time code and proof key for a session token.
fn swap(server: &str, code: &str, verifier: &str) -> Result<String, ureq::Error> {
    let reply = agent()
        .post(format!("{server}/auth/desktop"))
        .content_type("application/json")
        .send(serde_json::json!({ "code": code, "verifier": verifier, "version": VERSION }).to_string())?
        .body_mut()
        .read_to_string()?;
    let reply: serde_json::Value = serde_json::from_str(&reply).map_err(std::io::Error::from)?;
    reply["token"].as_str().filter(|t| token_ok(t)).map(str::to_string).ok_or_else(|| std::io::Error::other("no session in the reply").into())
}

/// How long one visit to the loopback address may take, all of it.
const VISIT: Duration = Duration::from_secs(5);

/// Answers the browser's visits to the loopback address until `stop`. `answer` gives the page for one, and what to stop
/// with when it's the last. The page is sent after that work is done, so it can say how it went.
fn wait_for<T>(listener: &TcpListener, wait: Duration, stop: impl Fn() -> bool, answer: impl Fn(&str) -> Option<(String, Option<T>)>) -> Result<T, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let until = Instant::now() + wait;
    while Instant::now() < until && !stop() {
        let Ok((mut stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(200));
            continue;
        };
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_write_timeout(Some(VISIT));
        let line = request_line(&mut stream, until.min(Instant::now() + VISIT));
        let (status, (body, last)) = answer(&line).map_or_else(|| ("404 Not Found", ("Not found".into(), None)), |a| ("200 OK", a));
        let _ = write!(stream, "HTTP/1.1 {status}\r\ncontent-type: text/html; charset=utf-8\r\nconnection: close\r\n\r\n{body}");
        if let Some(last) = last {
            return Ok(last);
        }
    }
    Err("sign-in timed out".into())
}

/// The first line of a visit, or nothing when it isn't whole by `by`. The rest is read too, up to a few kilobytes:
/// closing on unread bytes can reset the connection before the page shows. A visitor who sends it byte by byte gets no
/// longer.
fn request_line(stream: &mut TcpStream, by: Instant) -> String {
    let (mut got, mut chunk) = (Vec::new(), [0u8; 8192]);
    while got.len() < 32 * 1024 && !got.windows(4).any(|w| w == b"\r\n\r\n") {
        let left = by.saturating_duration_since(Instant::now());
        if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
            break;
        }
        let Ok(n @ 1..) = stream.read(&mut chunk) else { break };
        got.extend_from_slice(&chunk[..n]);
    }
    let end = got.iter().position(|b| *b == b'\n');
    end.map_or_else(String::new, |end| String::from_utf8_lossy(&got[..=end]).into_owned())
}

/// What the browser shows at the end. The address, with its one-time code, leaves the browser's history.
fn end_page(name: &str, done: &Result<String, Failed>) -> String {
    let (state, head, text) = match done {
        Ok(_) => ("done", "You’re signed in", "{name} is open on your Mac. You can close this page."),
        Err(Failed::TooOld) => ("failed", "Sign-in didn’t finish", "This version of the app is too old to sign in. Update it, then try again."),
        Err(Failed::Cancelled | Failed::Other(_)) => ("failed", "Sign-in didn’t finish", "Try again."),
    };
    // The page and what goes in it are the desktop app's. Filling a slot the page doesn't have does nothing, so this
    // suits the page with {state} and the one that carries its own colours and fonts.
    include_str!("../../desktop/page/signed-in.html")
        .replace("{state}", state)
        .replace("{head}", head)
        .replace("{text}", text)
        .replace("{name}", name)
        .replace("{tokens}", include_str!("../../desktop/page/tokens.css"))
        .replace("{body-font}", &STANDARD.encode(include_bytes!("../../desktop/page/fonts/inter-tight-latin.woff2")))
        .replace("{heading-font}", &STANDARD.encode(include_bytes!("../../desktop/page/fonts/newsreader-display.woff2")))
}

/// The code from a request line like "GET /?code=abc HTTP/1.1".
fn code_from_request(line: &str) -> Option<String> {
    let target = line.strip_prefix("GET ")?.split(' ').next()?;
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    let code = url.query_pairs().find(|(k, _)| k == "code")?.1.into_owned();
    (!code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then_some(code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::one_answer;

    /// An entry made by another program stands in for one an older build saved. It lives in a keychain file of its own,
    /// made with a home of its own, so the person's keychains and their list are never touched.
    #[cfg(target_os = "macos")]
    #[test]
    fn an_entry_this_build_may_not_read_is_replaced_without_a_question() {
        let _quiet = SecKeychain::disable_user_interaction().expect("questions off, or this test could open a box");
        let home = std::env::temp_dir().join(format!("calvio-keychain-test-{}", std::process::id()));
        std::fs::create_dir_all(home.join("Library/Preferences")).unwrap();
        let file = home.join("made-up.keychain");
        let path = file.to_str().unwrap();
        let security = |args: &[&str]| {
            let done = std::process::Command::new("/usr/bin/security").args(args).env("HOME", &home).env("CFFIXED_USER_HOME", &home).status();
            assert!(done.is_ok_and(|s| s.success()), "security {args:?}");
        };
        security(&["create-keychain", "-p", "made-up", path]);
        security(&["add-generic-password", "-s", "made-up-service", "-a", "made-up-account", "-w", "old-made-up", path]);

        let keychain = SecKeychain::open(&file).unwrap();
        let found = || find_generic_password(Some(std::slice::from_ref(&keychain)), "made-up-service", "made-up-account");
        let refused = || found().is_err_and(|e| e.code() != -25300); // -25300 is "no such entry"
        assert!(refused(), "refused, not missing");
        assert_eq!(super::read(Some(&keychain), "made-up-service", "made-up-account"), None);
        assert!(refused(), "reading leaves it there");
        super::delete(Some(&keychain), "made-up-service", "made-up-account");
        assert!(found().is_err_and(|e| e.code() == -25300), "gone");
        super::write(Some(&keychain), "made-up-service", "made-up-account", "new-made-up").unwrap();
        assert_eq!(super::read(Some(&keychain), "made-up-service", "another-server"), None);
        assert_eq!(super::read(Some(&keychain), "made-up-service", "made-up-account").as_deref(), Some("new-made-up"));
        super::delete(Some(&keychain), "made-up-service", "made-up-account");
        assert!(found().is_err_and(|e| e.code() == -25300));
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn signs_in_through_the_browser_and_keeps_the_session_for_that_server_only() {
        let at = one_answer("200 OK", r#"{"token":"abc-DEF_123-abc-DEF_123"}"#);
        let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let keeps = kept.clone();
        // The browser: comes back to the loopback address the app gave it, with a code.
        let browser = |url: &str| {
            let port: u16 = url.split_once("desktop=").unwrap().1.split_once('.').unwrap().0.parse().unwrap();
            std::thread::spawn(move || {
                let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
                stream.write_all(b"GET /?code=made-up HTTP/1.1\r\n\r\n").unwrap();
                let _ = stream.read_to_string(&mut String::new());
            });
            Ok(())
        };
        let save = move |server: &str, token: &str| {
            keeps.lock().unwrap().push((server.to_string(), token.to_string()));
            Ok(())
        };
        let session = sign_in_with("Calvio", &format!("{at}/dashboard"), browser, save, |_| {}, (&Attempts(Mutex::default()), 0)).unwrap();
        assert_eq!(session.server(), at);
        assert_eq!(*kept.lock().unwrap(), [(at, session.token().to_string())]);
        let refused = sign_in_with("Calvio", "http://book.example", |_| panic!("no browser for this"), |_, _| Ok(()), |_| {}, (&Attempts(Mutex::default()), 0));
        assert!(matches!(refused, Err(Failed::Other(_))));
    }

    #[test]
    fn the_browser_says_signed_in_only_once_the_session_is_saved() {
        const TOKEN: &str = r#"{"token":"abc-DEF_123-abc-DEF_123"}"#;
        let saves = |_: &str| Ok(());
        let page = |status, body, save: fn(&str) -> Result<(), String>| end_page("Calvio", &redeem(&one_answer(status, body), "code", "proof", save));
        assert!(page("200 OK", TOKEN, saves).contains("You’re signed in"));
        let refused = page("400 Bad Request", "{}", saves);
        let too_old = page("426 Upgrade Required", "{}", saves);
        for failed in [&refused, &too_old, &page("200 OK", "{}", saves), &page("200 OK", TOKEN, |_| Err("the keychain said no".into()))] {
            assert!(failed.contains("Sign-in didn’t finish") && !failed.contains("signed in"), "{failed}");
        }
        assert!(too_old.contains("too old") && !refused.contains("too old"));
    }

    #[test]
    fn no_slot_is_left_in_the_page_that_goes_out() {
        for done in [Ok(String::new()), Err(Failed::TooOld), Err(Failed::Cancelled), Err(Failed::Other("made up".into()))] {
            let page = end_page("Calvio", &done);
            // A word in braces and nothing else. A style rule has spaces and colons between its braces.
            let left: Vec<&str> = page
                .split('{')
                .skip(1)
                .filter_map(|after| after.split_once('}').map(|(inside, _)| inside))
                .filter(|inside| !inside.is_empty() && inside.chars().all(|c| c.is_ascii_lowercase() || c == '-' || c == '_'))
                .collect();
            assert!(left.is_empty(), "{done:?} goes out with {left:?}");
        }
    }

    #[test]
    fn the_browser_waits_for_the_answer_and_a_failed_visit_is_not_the_last() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = listener.local_addr().unwrap();
        let browser = std::thread::spawn(move || {
            ["/favicon.ico", "/?code=wrong", "/?code=right"].map(|path| {
                let mut stream = std::net::TcpStream::connect(at).unwrap();
                stream.write_all(format!("GET {path} HTTP/1.1\r\n\r\n").as_bytes()).unwrap();
                let mut got = String::new();
                let _ = stream.read_to_string(&mut got);
                got
            })
        });
        let last = wait_for(
            &listener,
            Duration::from_secs(20),
            || false,
            |line| {
                let code = code_from_request(line)?;
                let right = code == "right";
                Some((format!("page for {code}"), right.then_some(code)))
            },
        );
        assert_eq!(last.as_deref(), Ok("right"));
        let [icon, wrong, right] = browser.join().unwrap();
        assert!(icon.starts_with("HTTP/1.1 404") && wrong.ends_with("page for wrong") && right.ends_with("page for right"));
    }

    #[test]
    fn a_newer_sign_in_or_sign_out_cancels_the_older_one() {
        let attempts = Attempts(Mutex::default());
        let first = attempts.newest();
        assert!(attempts.live(first));
        let second = attempts.newest();
        assert!(!attempts.live(first) && attempts.live(second) && !attempts.signed_out_since(first));
        attempts.sign_out();
        assert!(!attempts.live(second) && attempts.signed_out_since(second));
        let nothing_saved = |_: &str, _: &str| panic!("a cancelled sign-in saves nothing");
        let cancelled = sign_in_with("Calvio", "http://localhost:1", |_| Ok(()), nothing_saved, |_| {}, (&attempts, second));
        assert_eq!(cancelled, Err(Failed::Cancelled));
    }

    #[test]
    fn waiting_ends_when_the_attempt_is_replaced_or_signed_out() {
        let attempts = Attempts(Mutex::default());
        assert!(!attempts.waiting());
        let first = attempts.newest();
        attempts.lock().waiting = first;
        assert!(attempts.waiting());
        attempts.sign_out();
        assert!(!attempts.waiting());
    }

    #[test]
    fn a_slow_visitor_gets_one_deadline_for_the_whole_line() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut slow = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let typing = std::thread::spawn(move || {
            for byte in *b"GET /?code=abc" {
                if slow.write_all(&[byte]).is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let mut visit = listener.accept().unwrap().0;
        let began = Instant::now();
        assert_eq!(request_line(&mut visit, began + Duration::from_millis(300)), "");
        assert!(began.elapsed() < Duration::from_secs(1));
        drop(visit);
        typing.join().unwrap();
    }

    #[test]
    fn reads_only_a_clean_code_from_the_browser() {
        assert_eq!(code_from_request("GET /?code=Ab-_9 HTTP/1.1\r\n").as_deref(), Some("Ab-_9"));
        assert_eq!(code_from_request("GET /favicon.ico HTTP/1.1\r\n"), None);
        assert_eq!(code_from_request("GET /?code=%22%3Balert(1) HTTP/1.1\r\n"), None);
        assert_eq!(code_from_request("POST /?code=abc HTTP/1.1\r\n"), None);
    }
}
