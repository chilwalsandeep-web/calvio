// The booking server, and everything the app asks it. All of it blocks, so the screens call it off the main thread.

use crate::model::clean;
use crate::version::{self, Standing};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fmt, fs, io};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use url::Url;

/// Sent with each sign-in, so the server can turn away an app that is no longer safe to use.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// One server and the session it gave. Made only as a pair, so one server's session can't be sent to another.
#[derive(Clone, PartialEq)]
pub struct Session {
    server: String,
    token: String,
}

impl Session {
    pub fn new(server: &str, token: &str) -> Option<Session> {
        Some(Session { server: server_from(server)?, token: token_ok(token).then(|| token.to_string())? })
    }

    pub fn server(&self) -> &str {
        &self.server
    }

    #[cfg(test)]
    pub fn token(&self) -> &str {
        &self.token
    }
}

/// Without the token, so it never lands in a log.
impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Session({})", self.server)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fail {
    /// The server no longer knows this session.
    SignedOut,
    /// No internet, a server that is down, or an answer that makes no sense.
    Away,
    /// The server said no, in its own words.
    Said(String),
}

/// For every request the app itself makes. The system's own encryption has to be asked for by name: without it, https
/// fails. Redirects aren't followed, so a session never goes anywhere but the server it's for.
pub fn agent() -> ureq::Agent {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder().tls_config(tls).timeout_global(Some(Duration::from_secs(20))).max_redirects(0).build().into()
}

/// A session token as the server makes them: base64url, long enough to be random. Anything else is refused,
/// so nothing a server sends can be more than a token where the app uses one.
pub fn token_ok(t: &str) -> bool {
    (20..=128).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Whether a sign-in may go to this server: over https, or plain http to this computer only. Anywhere else, others on
/// the network could read the code and the session.
fn private(server: &Url) -> bool {
    match server.scheme() {
        "https" => true,
        "http" => matches!(server.host_str(), Some("localhost" | "127.0.0.1" | "[::1]")),
        _ => false,
    }
}

/// The server's address from what was typed or built in: its origin, or None when it isn't one the app may sign in to.
pub fn server_from(text: &str) -> Option<String> {
    Url::parse(text.trim()).ok().filter(private).map(|u| u.origin().ascii_serialization())
}

/// The app's own folder, for what it keeps between launches. `id` is the bundle identifier.
#[cfg(target_os = "macos")]
pub fn folder(id: &str) -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| Path::new(&home).join("Library/Application Support").join(id))
}

#[cfg(windows)]
pub fn folder(id: &str) -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|data| Path::new(&data).join(id))
}

/// The server to sign in to: the one the build was given, else the one typed before. None: ask for it.
pub fn chosen(folder: &Path) -> Option<String> {
    built_in().or_else(|| remembered(folder))
}

/// The server this build was given. Then nobody is asked, and there is no address to change.
pub fn built_in() -> Option<String> {
    option_env!("APP_SERVER").and_then(server_from)
}

fn remembered(folder: &Path) -> Option<String> {
    server_from(&fs::read_to_string(folder.join("server")).ok()?)
}

/// Keeps the address, and nothing but its origin.
pub fn remember(folder: &Path, server: &str) -> io::Result<()> {
    let server = server_from(server).ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    fs::write(folder.join("server"), server)
}

/// Forgets the typed address, so it's asked for again.
pub fn forget_server(folder: &Path) {
    // Not there is fine.
    let _ = fs::remove_file(folder.join("server"));
}

/// Ends the session on the server, as the web page's Sign out does. False: the server couldn't be told, so the
/// session may still be open there.
pub fn end_session(session: &Session) -> bool {
    let reply = agent().post(format!("{}/logout", session.server)).header("cookie", format!("owner_session={}", session.token)).send_empty();
    // It answers with a redirect to the signed-out page, which isn't followed.
    reply.is_ok_and(|r| r.status().is_redirection() || r.status().is_success())
}

/// Runs one action. Gives back the whole reply, `{"result": …}`.
pub fn call(session: &Session, tool: &str, args: &Value) -> Result<Value, Fail> {
    let mut reply = agent()
        .post(format!("{}/api/action", session.server))
        .config()
        .http_status_as_error(false)
        .build()
        .header("cookie", format!("owner_session={}", session.token))
        .content_type("application/json")
        .send(json!({ "tool": tool, "args": args }).to_string())
        .map_err(|_| Fail::Away)?;
    let status = reply.status().as_u16();
    if status == 401 {
        return Err(Fail::SignedOut);
    }
    let body = reply.body_mut().read_to_string().map_err(|_| Fail::Away)?;
    let body: Value = serde_json::from_str(&body).map_err(|_| Fail::Away)?;
    match status {
        200..=299 => Ok(body),
        400..=499 => Err(body["error"].as_str().map(clean).filter(|e| !e.is_empty()).map_or(Fail::Away, Fail::Said)),
        _ => Err(Fail::Away),
    }
}

/// Asks the server whether this app is current. A server that can't be asked counts as current.
pub fn current(server: &str) -> Standing {
    let reply = agent().get(format!("{server}/api/desktop-version")).call().ok().and_then(|mut r| r.body_mut().read_to_string().ok());
    let reply = reply.and_then(|r| serde_json::from_str(&r).ok()).unwrap_or(Value::Null);
    version::standing(VERSION, &reply)
}

/// A booking server that answers one request.
#[cfg(test)]
pub fn one_answer(status: &'static str, body: &'static str) -> String {
    one_asked(status, body).0
}

/// The same, with what it was sent.
#[cfg(test)]
pub fn one_asked(status: &'static str, body: &'static str) -> (String, std::sync::mpsc::Receiver<String>) {
    use std::io::{BufRead, BufReader, Read, Write};
    let (heard, asked) = std::sync::mpsc::channel();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        let mut stream = listener.accept().unwrap().0;
        let (mut read, mut size) = (BufReader::new(stream.try_clone().unwrap()), 0);
        loop {
            let mut line = String::new();
            read.read_line(&mut line).unwrap();
            if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                size = n.trim().parse().unwrap();
            }
            if line.trim().is_empty() {
                break;
            }
        }
        let mut sent = vec![0; size];
        read.read_exact(&mut sent).unwrap();
        let _ = heard.send(String::from_utf8(sent).unwrap());
        write!(stream, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).unwrap();
    });
    (at, asked)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;

    const TOKEN: &str = "abc-DEF_123-abc-DEF_123";

    #[test]
    fn plain_http_signs_in_to_this_computer_only() {
        for u in ["http://127.0.0.1:8787/login", "http://[::1]:8787", " http://localhost ", "https://book.example/login?next=x"] {
            assert!(server_from(u).is_some(), "{u}");
        }
        assert_eq!(server_from("https://book.example/login?next=x").as_deref(), Some("https://book.example"));
        for u in ["http://book.example", "http://192.168.1.5:8787", "http://localhost.book.example", "file:///x", "data:text/html,x", "book.example"] {
            assert_eq!(server_from(u), None, "{u}");
            assert_eq!(Session::new(u, TOKEN), None, "{u}");
        }
    }

    #[test]
    fn only_a_real_token_is_kept_or_used() {
        assert!(token_ok(&"A".repeat(43)));
        assert!(token_ok(TOKEN));
        for bad in ["", "short", "\"; alert(1); \"xxxxxxxxxxxxxxxxxx", "with space xxxxxxxxxxxxxxx", &"a".repeat(129)] {
            assert!(!token_ok(bad), "{bad}");
        }
        assert!(!format!("{:?}", Session::new("https://book.example", TOKEN).unwrap()).contains(TOKEN));
    }

    /// https used to fail before it reached the server, because nothing asked for the system's encryption. Here the other
    /// end hangs up, so the request fails, but only after this side has said hello in TLS.
    #[test]
    fn https_requests_start_a_secure_connection() {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let heard = std::thread::spawn(move || {
            let mut first = [0u8; 1];
            server.accept().unwrap().0.read_exact(&mut first).unwrap();
            first[0]
        });
        assert!(agent().get(format!("https://127.0.0.1:{port}/")).call().is_err());
        assert_eq!(heard.join().unwrap(), 0x16, "a TLS handshake");
    }

    #[test]
    fn remembers_only_the_address_of_a_server_it_may_sign_in_to() {
        let folder = std::env::temp_dir().join(format!("calvio-server-{}", std::process::id()));
        assert_eq!(remembered(&folder), None);
        remember(&folder, "https://book.example/dashboard?x=1").unwrap();
        assert_eq!(remembered(&folder).as_deref(), Some("https://book.example"));
        assert!(remember(&folder, "http://book.example").is_err());
        fs::write(folder.join("server"), "http://book.example").unwrap();
        assert_eq!(remembered(&folder), None, "checked when read too");
        remember(&folder, "https://book.example").unwrap();
        forget_server(&folder);
        assert_eq!(remembered(&folder), None);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn says_whether_the_server_ended_the_session() {
        let end = |status, body| end_session(&Session::new(&one_answer(status, body), TOKEN).unwrap());
        assert!(end("303 See Other\r\nlocation: /login?out", ""));
        assert!(!end("500 Internal Server Error", ""));
        assert!(!end_session(&Session::new("http://127.0.0.1:1", TOKEN).unwrap()), "nobody there");
    }

    #[test]
    fn says_what_went_wrong() {
        let ask = |status, body| call(&Session::new(&one_answer(status, body), TOKEN).unwrap(), "list_bookings", &json!({}));
        assert_eq!(ask("200 OK", r#"{"result":[]}"#), Ok(json!({ "result": [] })));
        assert_eq!(ask("401 Unauthorized", r#"{"error":"Sign in required"}"#), Err(Fail::SignedOut));
        assert_eq!(ask("409 Conflict", r#"{"error":"That time was just taken"}"#), Err(Fail::Said("That time was just taken".into())));
        assert_eq!(ask("400 Bad Request", "{\"error\":\"No\\u202e\\nthanks\"}"), Err(Fail::Said("No thanks".into())), "cleaned like a name");
        for (status, body) in [("500 Internal Server Error", r#"{"error":"x"}"#), ("200 OK", "<html>"), ("404 Not Found", "{}")] {
            assert_eq!(ask(status, body), Err(Fail::Away), "{status} {body}");
        }
    }

    #[test]
    fn a_session_never_follows_a_redirect_to_another_server() {
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        other.set_nonblocking(true).unwrap();
        let header = format!("303 See Other\r\nlocation: http://{}/api/action", other.local_addr().unwrap());
        let mine = Session::new(&one_answer(header.leak(), "{}"), TOKEN).unwrap();
        assert_eq!(call(&mine, "list_bookings", &json!({})), Err(Fail::Away));
        assert!(other.accept().is_err(), "nothing was sent there");
    }
}
