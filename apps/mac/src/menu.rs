//! The app's own menu, at the top of the screen. `main.rs` calls `install`, then `refresh` and `server_confirmed`.

use std::{
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc::Sender},
};

use gpui::{App, ClipboardItem, Global, KeyBinding, Menu, MenuItem, OsAction, actions};

use crate::{
    login_item,
    menu_bar::{Ask, Shown},
    server, shell, signin,
    ui::input::{Copy as CopyText, Cut, Paste, SelectAll},
};

actions!(calvio_menu, [CopyMyLink, OpenAtLogin, ChangeServer, SignOut, Quit, Hide, HideOthers, ShowAll, Minimise]);

/// Said after Sign Out when the server didn't hear of it.
pub const NOT_TOLD: &str = "You’re signed out on this Mac, but the server couldn’t be told.";

/// What the menu shows that can change.
#[derive(Clone, Copy, PartialEq)]
struct Now {
    signed_in: bool,
    link: bool,
    at_login: bool,
}

struct Own {
    id: &'static str,
    name: &'static str,
    home: PathBuf,
    shown: Arc<Mutex<Shown>>,
    ask: Sender<Ask>,
}

impl Own {
    fn shown(&self) -> MutexGuard<'_, Shown> {
        self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn link(&self) -> Option<String> {
        self.shown().link.clone()
    }

    fn now(&self) -> Now {
        // Locked once: locking again before the first is let go would wait forever.
        let shown = self.shown();
        Now { signed_in: shown.signed_in, link: shown.link.is_some(), at_login: login_item::is_on(&self.home, self.id) }
    }

    fn toggle_login(&self, on: bool) {
        let done = std::env::current_exe().and_then(|exe| login_item::set(&self.home, self.id, &exe, on));
        if let Err(e) = done {
            eprintln!("open at login wasn't changed: {e}");
        }
    }
}

struct Installed {
    own: Rc<Own>,
    last: Now,
}

impl Global for Installed {}

/// Sets the menu. `change_server` opens the address screen and nothing else: nobody is signed out by the click.
/// `signed_out` runs after Sign Out: the window then shows the sign-in screen. It's given false when the server couldn't
/// be told, and the window says `NOT_TOLD`.
pub fn install(
    id: &'static str,
    name: &'static str,
    shown: Arc<Mutex<Shown>>,
    ask: Sender<Ask>,
    change_server: impl Fn(&mut App) + 'static,
    signed_out: impl Fn(bool, &mut App) + 'static,
    cx: &mut App,
) {
    let Some(home) = std::env::home_dir() else { return };
    let own = Rc::new(Own { id, name, home, shown, ask });
    // A moved app still opens at login.
    if own.now().at_login {
        own.toggle_login(true);
    }

    // The text fields bind their own keys, in `ui::input::keys`.
    cx.bind_keys([
        KeyBinding::new("cmd-shift-c", CopyMyLink, None),
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("cmd-alt-h", HideOthers, None),
        KeyBinding::new("cmd-m", Minimise, None),
    ]);
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    // A menu action runs inside the window's own update, where the window can't be reached.
    cx.on_action(|_: &Minimise, cx| {
        cx.defer(|cx| {
            if let Some(window) = cx.active_window() {
                // Fails only if it closed in between.
                let _ = window.update(cx, |_, window, _| window.minimize_window());
            }
        });
    });
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action({
        let own = own.clone();
        move |_: &CopyMyLink, cx| {
            if let Some(link) = own.link() {
                cx.write_to_clipboard(ClipboardItem::new_string(link));
            }
        }
    });
    cx.on_action({
        let own = own.clone();
        move |_: &OpenAtLogin, cx| {
            own.toggle_login(!own.now().at_login);
            refresh(cx);
        }
    });
    cx.on_action(move |_: &ChangeServer, cx| change_server(cx));
    let signed_out = Rc::new(signed_out);
    cx.on_action({
        let own = own.clone();
        move |_: &SignOut, cx| {
            let (id, done) = (own.id, signed_out.clone());
            let session = server::folder(id).and_then(|folder| server::chosen(&folder)).and_then(|server| signin::saved(id, &server));
            signin::cancel();
            // Off the main thread: the server is asked to end the session. With none to read, it can't be.
            let leaving = cx.background_executor().spawn(async move { session.is_some_and(|session| signin::sign_out(id, &session)) });
            // At once, so this arrives before any later sign-in.
            let _ = own.ask.send(Ask::SignedOut);
            cx.spawn(async move |cx| {
                let told = leaving.await;
                cx.update(|cx| done(told, cx));
            })
            .detach();
        }
    });

    let last = own.now();
    set(name, last, cx);
    cx.set_global(Installed { own, last });
}

/// Sets the menu again only if what it shows has changed, so an open menu isn't pulled away for nothing. Call it on
/// each `Tell::Draw`: GPUI says nothing when a menu opens.
// shortcut: a change made outside the app shows up to 20 seconds late. Ask AppKit for the opening when that matters.
pub fn refresh(cx: &mut App) {
    let Some(installed) = cx.try_global::<Installed>() else { return };
    let (own, now) = (installed.own.clone(), installed.own.now());
    if now != installed.last {
        set(own.name, now, cx);
        cx.set_global(Installed { own, last: now });
    }
}

/// Whether `address` is a server the app may sign in to, and not the one it has.
fn is_another(address: &str, current: Option<&str>) -> bool {
    server::server_from(address).is_some_and(|new| Some(new.as_str()) != current)
}

/// The address screen's button. A different address signs out of the old server first, then `done` runs: start the
/// sign-in there. The same one runs it at once. `done` is given false when the old server couldn't be told, so nothing
/// says it was.
pub fn server_confirmed(address: &str, done: impl FnOnce(bool, &mut App) + 'static, cx: &mut App) {
    let Some(own) = cx.try_global::<Installed>().map(|installed| installed.own.clone()) else { return };
    let id = own.id;
    let current = server::folder(id).and_then(|folder| server::chosen(&folder));
    if !is_another(address, current.as_deref()) {
        return done(true, cx);
    }
    // Off the main thread: the server is asked to end the session.
    let leaving = cx.background_executor().spawn(async move { leave(id) });
    cx.spawn(async move |cx| {
        let told = leaving.await;
        // The watch is gone only when the app is closing.
        let _ = own.ask.send(Ask::SignedOut);
        cx.update(|cx| done(told, cx));
    })
    .detach();
}

/// Signs out of the remembered server and forgets its address. False when it couldn't be told.
fn leave(id: &str) -> bool {
    // A sign-in still waiting in the browser must not save after this.
    signin::cancel();
    let Some(folder) = server::folder(id) else { return true };
    let session = server::chosen(&folder).and_then(|server| signin::saved(id, &server));
    let told = session.is_none_or(|session| signin::sign_out(id, &session));
    server::forget_server(&folder);
    told
}

fn set(name: &str, now: Now, cx: &mut App) {
    let mut own = vec![MenuItem::action("Copy My Link", CopyMyLink).disabled(!now.link), MenuItem::action("Open at Login", OpenAtLogin).checked(now.at_login)];
    // A build with its server in it asks nobody for one.
    if server::built_in().is_none() {
        own.push(MenuItem::action("Change Server Address", ChangeServer));
    }
    own.push(MenuItem::separator());
    if now.signed_in {
        own.extend([MenuItem::action("Sign Out", SignOut), MenuItem::separator()]);
    }
    own.extend([
        MenuItem::action(format!("Hide {name}"), Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
    ]);
    own.push(MenuItem::action(format!("Quit {name}"), Quit));
    cx.set_menus([
        Menu::new(name.to_string()).items(own),
        Menu::new("Edit").items([
            MenuItem::os_action("Cut", Cut, OsAction::Cut),
            MenuItem::os_action("Copy", CopyText, OsAction::Copy),
            MenuItem::os_action("Paste", Paste, OsAction::Paste),
            MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
        ]),
        Menu::new("Window").items([MenuItem::action("Minimise", Minimise), MenuItem::action("Close Window", shell::CloseWindow)]),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_menu_shows_is_read_without_waiting_forever() {
        let mut shown = Shown::default();
        shown.signed_in = true;
        shown.link = Some("https://book.example/sam".into());
        let (tell, told) = std::sync::mpsc::channel();
        // On a thread of its own, so a lock that never comes fails the test and doesn't hang it.
        std::thread::spawn(move || {
            let own = Own { id: "example.app", name: "Example", home: PathBuf::new(), shown: Arc::new(Mutex::new(shown)), ask: std::sync::mpsc::channel().0 };
            let now = own.now();
            tell.send((now.signed_in, now.link)).unwrap();
        });
        assert_eq!(told.recv_timeout(std::time::Duration::from_secs(5)), Ok((true, true)));
    }

    #[test]
    fn only_a_different_server_signs_out() {
        let current = Some("https://book.example");
        assert!(!is_another("https://book.example/dashboard", current));
        assert!(!is_another("not an address", current), "a slip costs nothing");
        assert!(is_another("https://other.example", current));
        assert!(is_another("https://book.example", None));
    }
}
