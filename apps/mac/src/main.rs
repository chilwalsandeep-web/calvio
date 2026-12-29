//! Calvio for the Mac, drawn natively.

// Pedantic rules that would only make this code longer. Here and not in Cargo.toml: `-W clippy::pedantic` on the command line wins over the table.
// Pairs like `at` and `as_` read fine where they are; a screen is one tree of elements; each flag is its own yes or no.
#![allow(clippy::similar_names, clippy::too_many_lines, clippy::too_many_arguments, clippy::struct_excessive_bools)]
// Test helpers take what the test writes in place.
#![cfg_attr(test, allow(clippy::needless_pass_by_value))]

mod actions;
mod bookings;
mod dialogs;
mod events;
mod front;
mod hours;
#[allow(dead_code)] // until its screen
mod insights;
mod login_item;
mod meetings;
mod menu;
mod menu_bar;
mod model;
mod panel;
#[cfg(feature = "pictures")]
mod pictures;
mod screen;
mod server;
#[allow(dead_code)] // until its screen
mod settings;
mod shell;
mod signin;
mod today;
mod version;

// The shared screen parts, a crate of their own.
use ::ui;
use std::{
    cell::Cell,
    rc::Rc,
    sync::{Arc, Mutex, PoisonError},
    time::Instant,
};

use futures::{StreamExt, channel::mpsc};
use gpui::{App, AppContext, Bounds, Entity, TitlebarOptions, WindowBounds, WindowHandle, WindowOptions, point, px, size};

use crate::{
    menu_bar::{Ask, Shown, Tell},
    shell::{Event, ID, NAME, Shell},
    signin::{Failed, Heard},
};

/// The one window, when it's open. The menu bar's panel is a window too, so "no windows" won't do.
type Main = Rc<Cell<Option<WindowHandle<Shell>>>>;

fn main() {
    #[cfg(feature = "pictures")]
    if std::env::var_os("CALVIO_PICTURES").is_some() {
        return pictures::take();
    }
    let started = Instant::now();
    // Open at Login starts the app for its menu bar mark alone.
    let quietly = std::env::args().any(|a| a == "--in-menu-bar");
    let Some(folder) = server::folder(ID) else {
        eprintln!("this Mac didn't say where the home folder is");
        return;
    };
    // Held for the whole run, so no keychain box ever opens.
    #[cfg(target_os = "macos")]
    let _quiet = signin::quiet_keychain();

    let shown = Arc::new(Mutex::new(Shown::default()));
    let (ask, inbox) = std::sync::mpsc::channel();
    let (events, mut happened) = mpsc::unbounded();
    {
        let (folder, shown, events) = (folder.clone(), shown.clone(), events.clone());
        std::thread::spawn(move || {
            menu_bar::watch(ID, &folder, &shown, &inbox, |tell| {
                let _ = events.unbounded_send(match tell {
                    Tell::Draw => Event::Draw,
                    Tell::SignedOut => Event::SessionEnded,
                    Tell::TooOld(page) => Event::TooOld(page),
                });
            });
        });
    }

    let main: Main = Rc::default();
    let shell: Rc<Cell<Option<Entity<Shell>>>> = Rc::default();
    let application = gpui_platform::application();
    // A click on the Dock icon brings the window back after Cmd+W.
    application.on_reopen({
        let (main, shell) = (main.clone(), shell.clone());
        move |cx| {
            if let Some(entity) = shell.take() {
                show(&main, &entity, None, cx);
                shell.set(Some(entity));
            }
        }
    });
    application.run(move |cx| {
        ui::theme::load_fonts(cx);
        cx.bind_keys(shell::keys());
        cx.bind_keys(ui::input::keys());
        cx.bind_keys(ui::select::keys());
        let entity = cx.new(|cx| Shell::new(folder, shown.clone(), ask.clone(), events.clone(), cx));
        shell.set(Some(entity.clone()));
        if !quietly {
            show(&main, &entity, Some(started), cx);
            cx.activate(true);
        }
        menu::install(
            ID,
            NAME,
            shown.clone(),
            ask.clone(),
            {
                let (main, entity) = (main.clone(), entity.clone());
                move |cx| {
                    let (main, entity) = (main.clone(), entity.clone());
                    // A menu action runs inside the window's own update, where the window can't
                    // be reached and a second one would open.
                    cx.defer(move |cx| {
                        entity.update(cx, shell::Shell::change_server);
                        show(&main, &entity, None, cx);
                        cx.activate(true);
                    });
                }
            },
            {
                let (main, entity) = (main.clone(), entity.clone());
                move |told, cx| {
                    entity.update(cx, |this, cx| this.signed_out(told, cx));
                    show(&main, &entity, None, cx);
                    cx.activate(true);
                }
            },
            cx,
        );
        // A Mac that slept asks as it wakes.
        cx.on_system_wake({
            let ask = ask.clone();
            move |_| {
                let _ = ask.send(Ask::Again);
            }
        })
        .detach();

        let clicked = events.clone();
        // Kept by the loop below for as long as the app runs.
        let mark = menu_bar::mark(NAME, move || {
            let _ = clicked.unbounded_send(Event::MarkClicked);
        })
        .map_err(|e| eprintln!("the menu bar mark didn't show: {e}"))
        .ok();

        let mut open_panel: Option<WindowHandle<panel::View>> = None;
        cx.spawn(async move |cx| {
            let _mark = mark;
            while let Some(event) = happened.next().await {
                cx.update(|cx| {
                    let content = || {
                        let shown = shown.lock().unwrap_or_else(PoisonError::into_inner);
                        panel::Content::of(&shown, NAME, shell::now())
                    };
                    match event {
                        Event::Draw => {
                            menu::refresh(cx);
                            entity.update(cx, |_, cx| cx.notify());
                            if let Some(panel) = &open_panel {
                                let content = content();
                                // Fails once the panel is closed.
                                let _ = panel.update(cx, |view, _, cx| view.update(content, cx));
                            }
                        }
                        Event::SessionEnded => entity.update(cx, |this, cx| {
                            this.ended = true;
                            cx.notify();
                        }),
                        Event::TooOld(page) => entity.update(cx, |this, cx| {
                            this.too_old = Some(page);
                            cx.notify();
                        }),
                        Event::MarkClicked => {
                            let on: panel::OnPress = {
                                let (main, entity) = (main.clone(), entity.clone());
                                Rc::new(move |press, cx| {
                                    show(&main, &entity, None, cx);
                                    cx.activate(true);
                                    if matches!(press, panel::Press::SignIn) {
                                        entity.update(cx, shell::Shell::sign_in);
                                    }
                                })
                            };
                            open_panel = panel::open(content(), NAME.into(), on, cx);
                            let _ = ask.send(Ask::Opened);
                        }
                        Event::SignedIn(done) => {
                            entity.update(cx, |this, cx| {
                                match done {
                                    Ok(session) => {
                                        this.ended = false;
                                        this.sign_in_failed = false;
                                        let _ = this.ask.send(Ask::SignedIn(session));
                                    }
                                    Err(Failed::TooOld) => this.too_old = Some(String::new()),
                                    // A newer try or a sign-out took its place.
                                    Err(Failed::Cancelled) => {}
                                    Err(Failed::Other(why)) => {
                                        eprintln!("sign-in didn't finish: {why}");
                                        this.sign_in_failed = true;
                                    }
                                }
                                cx.notify();
                            });
                            show(&main, &entity, None, cx);
                            cx.activate(true);
                        }
                        Event::Heard(heard) => {
                            if heard == Heard::Failed {
                                entity.update(cx, |this, cx| {
                                    this.sign_in_failed = true;
                                    cx.notify();
                                });
                            }
                            if heard == Heard::Waiting {
                                entity.update(cx, |_, cx| cx.notify());
                            } else {
                                show(&main, &entity, None, cx);
                                cx.activate(true);
                            }
                        }
                    }
                });
            }
        })
        .detach();
    });
}

/// Brings the window forward, opening it if it was closed. `started` is given once, to say how long
/// the first frame took.
fn show(main: &Main, shell: &Entity<Shell>, started: Option<Instant>, cx: &mut App) {
    if let Some(open) = main.get()
        && open.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return;
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1080.), px(680.)), cx))),
        window_min_size: Some(size(px(720.), px(480.))),
        titlebar: Some(TitlebarOptions {
            title: Some(NAME.into()),
            // Windows draws its minimise and close buttons only in its own title bar.
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(12.), px(10.))),
        }),
        ..Default::default()
    };
    let shell = shell.clone();
    let result = cx.open_window(options, move |window, cx| {
        if let Some(started) = started
            && std::env::var_os("CALVIO_LAUNCH_TRACE").is_some()
        {
            window.on_next_frame(move |_, _| {
                eprintln!("calvio-first-frame-ms {}", started.elapsed().as_millis());
            });
        }
        shell.update(cx, |this, cx| this.attach(window, cx));
        shell
    });
    match result {
        Ok(handle) => main.set(Some(handle)),
        Err(error) => {
            eprintln!("the window didn't open: {error}");
            cx.quit();
        }
    }
}
