//! The panel under the menu-bar mark. `menu_bar::panel` words it; this draws it and closes it.
//! It is its own window that never brings the app forward, and goes when something else is clicked.

#[cfg(target_os = "macos")]
use std::ffi::c_void;
use std::{
    rc::Rc,
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, Context, DisplayId, FocusHandle, FontWeight, Pixels, Render, Role, SharedString, Window, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions, div, point, prelude::*, px, rgb, size,
};

use crate::{
    menu::CopyMyLink,
    menu_bar::{self, Panel},
    shell::{CloseWindow, NextControl, PreviousControl},
    ui::{
        parts::{Kind, VIDEO, button},
        theme::{self, Palette, SANS},
    },
};

const WIDTH: f32 = 300.;
const GAP: f32 = 8.;

/// When the panel last closed. A click on the mark takes the focus first, which closes it, so that same click must not
/// open it again.
static CLOSED: Mutex<Option<Instant>> = Mutex::new(None);

/// What a press in the panel asks of the app. Copying, joining and quitting are done here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Press {
    SignIn,
    Open,
}

pub type OnPress = Rc<dyn Fn(Press, &mut App)>;

/// Everything the panel shows, taken from `Shown` when it opens and on each `Tell::Draw`.
#[derive(Default)]
pub struct Content {
    pub words: Panel,
    pub join_link: Option<String>,
    pub link: Option<String>,
    pub update: Option<String>,
}

impl Content {
    pub fn of(shown: &menu_bar::Shown, name: &str, now: i64) -> Self {
        let words = menu_bar::panel(shown, name, now);
        Self { join_link: words.join.as_deref().and_then(|id| shown.join_link(id)), link: shown.link.clone(), update: shown.update.clone(), words }
    }
}

pub struct View {
    content: Content,
    name: SharedString,
    copied: bool,
    focus: FocusHandle,
    on: OnPress,
}

impl View {
    /// New words while it's open.
    pub fn update(&mut self, content: Content, cx: &mut Context<Self>) {
        self.content = content;
        cx.notify();
    }
}

/// Only for the pictures: the panel in a plain window, away from the menu bar.
#[cfg(feature = "pictures")]
pub fn still(content: Content, name: SharedString, cx: &mut App) -> View {
    View { content, name, copied: false, focus: cx.focus_handle(), on: Rc::new(|_, _| {}) }
}

/// Opens the panel under the pointer, which is on the mark. None when this click has just closed it.
pub fn open(content: Content, name: SharedString, on: OnPress, cx: &mut App) -> Option<gpui::WindowHandle<View>> {
    let closed = *CLOSED.lock().unwrap_or_else(PoisonError::into_inner);
    if closed.is_some_and(|at| at.elapsed() < Duration::from_millis(300)) {
        return None;
    }
    let (id, x) = pointer()?;
    let display = cx.find_display(id)?;
    let screen = display.visible_bounds();
    #[allow(clippy::cast_possible_truncation)] // a point on the screen
    let left = menu_bar::beside(x, f64::from(WIDTH), f64::from(screen.left().as_f32()), f64::from(screen.right().as_f32()), f64::from(GAP)) as f32;
    let options = WindowOptions {
        // The height is set once the card is laid out.
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(left), screen.top() + px(4.)), size(px(WIDTH), px(200.))))),
        display_id: Some(id),
        titlebar: None,
        focus: true,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    cx.open_window(options, move |window, cx| {
        cx.new(|cx| {
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            window.activate_window();
            cx.observe_window_activation(window, |_, window, _| {
                if !window.is_window_active() {
                    *CLOSED.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
                    window.remove_window();
                }
            })
            .detach();
            View { content, name, copied: false, focus, on }
        })
    })
    .inspect_err(|error| eprintln!("the panel didn't open: {error}"))
    .ok()
}

/// The screen the pointer is on, and how far along it.
// shortcut: pressed with VoiceOver while the pointer is elsewhere, the panel opens under the pointer. Read the mark's
// own place when that matters.
#[cfg(target_os = "macos")]
fn pointer() -> Option<(DisplayId, f64)> {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct At {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    struct Area {
        origin: At,
        size: At,
    }
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGEventCreate(source: *const c_void) -> *mut c_void;
        fn CGEventGetLocation(event: *mut c_void) -> At;
        fn CGGetDisplaysWithPoint(at: At, max: u32, displays: *mut u32, count: *mut u32) -> i32;
        fn CGDisplayBounds(display: u32) -> Area;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFRelease(value: *const c_void);
    }

    // SAFETY: a null-source event only reads where the pointer is; it is released here.
    let at = unsafe {
        let event = CGEventCreate(std::ptr::null());
        if event.is_null() {
            return None;
        }
        let at = CGEventGetLocation(event);
        CFRelease(event);
        at
    };
    let (mut display, mut count) = (0_u32, 0_u32);
    // SAFETY: room for exactly one display id is given.
    let status = unsafe { CGGetDisplaysWithPoint(at, 1, &raw mut display, &raw mut count) };
    if status != 0 || count != 1 {
        return None;
    }
    // SAFETY: the id was just given by CoreGraphics.
    let area = unsafe { CGDisplayBounds(display) };
    Some((DisplayId::new(u64::from(display)), at.x - area.origin.x))
}

// shortcut: a click on the mark opens nothing on Windows yet. Ask Windows where the pointer is.
#[cfg(windows)]
fn pointer() -> Option<(DisplayId, f64)> {
    None
}

fn quiet(text: impl Into<SharedString>, colours: Palette) -> gpui::Div {
    div().text_size(px(12.)).text_color(rgb(colours.muted_foreground)).child(text.into())
}

/// A menu row: words on the left, the key on the right.
fn row(
    id: &'static str,
    label: impl Into<SharedString>,
    key: &'static str,
    colours: Palette,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label = label.into();
    div()
        .id(id)
        .role(Role::MenuItem)
        .aria_label(label.clone())
        .tab_index(0)
        .flex()
        .justify_between()
        .mx(px(-8.))
        .px(px(8.))
        .py(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(move |this| this.bg(rgb(colours.accent)))
        .focus_visible(move |this| this.bg(rgb(colours.accent)))
        .on_click(move |_, window, cx| on_click(window, cx))
        .child(label)
        .child(div().text_color(rgb(colours.muted_foreground)).child(key))
}

fn part(colours: Palette) -> gpui::Div {
    div().flex().flex_col().mt(px(8.)).pt(px(8.)).border_t_1().border_color(rgb(colours.border))
}

impl View {
    fn copy(&mut self, cx: &mut Context<Self>) {
        let Some(link) = self.content.link.clone() else { return };
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(link));
        self.copied = true;
        cx.notify();
        cx.spawn(async move |view, cx| {
            cx.background_executor().timer(Duration::from_millis(1500)).await;
            // Closed meanwhile is fine.
            let _ = view.update(cx, |view, cx| {
                view.copied = false;
                cx.notify();
            });
        })
        .detach();
    }

    /// The panel goes first, so what was asked for isn't behind it.
    fn press(&self, what: Press, window: &mut Window, cx: &mut App) {
        window.remove_window();
        (self.on)(what, cx);
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colours = theme::palette(window);
        let words = &self.content.words;
        let entity = cx.entity();
        let asks = move |what: Press| {
            let entity = entity.clone();
            move |window: &mut Window, cx: &mut App| {
                entity.update(cx, |view, cx| view.press(what, window, cx));
            }
        };

        let top = div()
            .id("top")
            .role(Role::Status)
            .aria_label(format!("{} {} {}", words.when, words.head, words.sub))
            .flex()
            .flex_col()
            .gap(px(6.))
            .when(!words.when.is_empty(), |this| this.child(quiet(words.when.clone(), colours)))
            .child(div().text_size(px(20.)).line_height(px(25.)).font_weight(FontWeight::SEMIBOLD).child(words.head.clone()))
            .when(!words.sub.is_empty(), |this| this.child(quiet(words.sub.clone(), colours)))
            .children(self.content.join_link.clone().map(|url| {
                button("join", "Join meeting", Kind::Primary, false, Some(VIDEO), colours, move |_, window, cx| {
                    window.remove_window();
                    cx.open_url(&url);
                })
            }))
            .children((!words.signed_in).then(|| {
                let ask = asks(Press::SignIn);
                button("sign-in", "Sign in", Kind::Primary, false, None, colours, move |_, window, cx| ask(window, cx))
            }));

        let later = (!words.later.is_empty()).then(|| {
            part(colours).gap(px(6.)).child(quiet("Later today", colours)).children(words.later.iter().map(|(time, who)| {
                div()
                    .flex()
                    .gap(px(6.))
                    .child(div().flex_shrink_0().font_weight(FontWeight::SEMIBOLD).child(time.clone()))
                    .child(div().min_w_0().truncate().child(who.clone()))
            }))
        });

        let newer = self.content.update.clone().map(|page| {
            part(colours).gap(px(6.)).child("A new version is ready.").child(button(
                "update",
                "Download",
                Kind::Primary,
                false,
                None,
                colours,
                move |_, window, cx| {
                    window.remove_window();
                    cx.open_url(&page);
                },
            ))
        });

        let mine = words.signed_in.then(|| {
            let view = cx.entity();
            part(colours)
                .when(self.content.link.is_some(), |this| {
                    let label = if self.copied { "Link copied" } else { "Copy my link" };
                    this.child(row("copy", label, "⇧⌘C", colours, move |_, cx| view.update(cx, View::copy)))
                })
                .child(row("open", format!("Open {}", self.name), "⌘O", colours, asks(Press::Open)))
        });

        let last = part(colours).child(row("quit", format!("Quit {}", self.name), "⌘Q", colours, |_, cx| cx.quit()));

        let signed_in = words.signed_in;
        let card = div()
            .w_full()
            .flex()
            .flex_col()
            .p(px(16.))
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(colours.input))
            .bg(rgb(colours.card))
            .child(top)
            .children(later)
            .children(newer)
            .children(mine)
            .child(last);

        div()
            // The window is as tall as the card, however its words wrap.
            .on_children_prepainted(|children, window, _| {
                if let Some(card) = children.first() {
                    fit(card.size.height, window);
                }
            })
            .id("panel")
            .role(Role::Menu)
            .track_focus(&self.focus)
            .on_action(|_: &NextControl, window, cx| window.focus_next(cx))
            .on_action(|_: &PreviousControl, window, cx| window.focus_prev(cx))
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            // The app menu's ⇧⌘C, answered here so the row can say it was copied.
            .on_action(cx.listener(|view, _: &CopyMyLink, _, cx| view.copy(cx)))
            .on_key_down(cx.listener(move |view, event: &gpui::KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                let command = key.modifiers.platform;
                match key.key.as_str() {
                    "escape" => window.remove_window(),
                    "down" => window.focus_next(cx),
                    "up" => window.focus_prev(cx),
                    "o" if command && signed_in => view.press(Press::Open, window, cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .w_full()
            .font_family(SANS)
            .text_size(px(13.))
            .line_height(px(18.))
            .text_color(rgb(colours.foreground))
            .child(card)
    }
}

fn fit(height: Pixels, window: &mut Window) {
    let now = window.viewport_size();
    if (now.height - height).abs() > px(0.5) {
        window.resize(size(now.width, height));
    }
}
