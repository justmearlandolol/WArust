//! WArust — a small GTK4 + WebKitGTK 6.0 desktop shell for the official WhatsApp Web.
//!
//! Every line of Rust application code for this project lives in this file: window
//! lifecycle, WebKit setup, session persistence, navigation policy, permission
//! prompts, keyboard shortcuts, window geometry and the embedded application icon.
//!
//! WArust only embeds the public <https://web.whatsapp.com/> website in a normal
//! WebKit view. It is not a WhatsApp client, it does not talk to WhatsApp's
//! protocol and it does not read message contents.

use std::cell::Cell;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gtk::gio;
use gtk::glib;
use gtk::prelude::*;
use webkit::prelude::*;

/// Application identifier. Also used as the `.desktop` file name so that the
/// window is grouped with the launcher by the shell (Wayland and X11).
const APP_ID: &str = "org.warust.WArust";
const APP_NAME: &str = "WArust";
/// Icon name installed by the Debian package under `hicolor/<size>/apps`.
const ICON_NAME: &str = "warust";
const WHATSAPP_URL: &str = "https://web.whatsapp.com/";

const DEFAULT_WIDTH: i32 = 1200;
const DEFAULT_HEIGHT: i32 = 800;
const MIN_WIDTH: i32 = 400;
const MIN_HEIGHT: i32 = 300;

const ZOOM_DEFAULT: f64 = 1.0;
const ZOOM_MIN: f64 = 0.5;
const ZOOM_MAX: f64 = 3.0;
const ZOOM_STEP: f64 = 0.1;

const DISCLAIMER: &str = "WArust is an unofficial desktop wrapper for WhatsApp \
Web and is not affiliated with or endorsed by WhatsApp or Meta.";

/// Domains that are allowed to load inside the WArust window. Everything else
/// opens in the user's default browser, or is blocked.
const INTERNAL_DOMAINS: [&str; 2] = ["whatsapp.com", "whatsapp.net"];

/// The supplied WhatsApp logo reference (512x512 PNG, base64 encoded) is
/// embedded here so the installed application never depends on a loose image
/// file. CI decodes it from this file to generate the icon sizes that the
/// Debian package installs.
// BEGIN-EMBEDDED-LOGO
const LOGO_PNG_BASE64: &str = concat!(
    "iVBORw0KGgoAAAANSUhEUgAAAgAAAAIACAMAAADDpiTIAAABC1BMVEUm02cx02knymcxzV4kzF0k0l4c1WUb010cy2Uo1nEb",
    "4Gobyl0e13AryXEzx2scvlopvWZLzHRSx31Xyodjy4xk04xo1ZZFx3k0vGpz4JuF26mK5LKc6cKt8tGt59C59NTH9trN7ePY",
    "+ufk++zd/PHT9t257NGd28Ns16FY0opF0nw4x3SI3LCn37zF7c3p/fTy+u79/v6168p62qN2zKBbzJFKyYI5vXJWvYNnzZOX",
    "5rfL+OKo6sREvXUruHM003Qk32974qa8+uFzzZhK04R11puH4quU6bSj8L7F7deW3LSq8sej6Lxq45q18szg8NyOy7DL79Na",
    "1ZFv4qeT2q2e8MKA150mvVwevWH2ORxJAABMoUlEQVR42u19C0PayNpw5iEzySDJa0WJL7YICVo1bhOlYrm02qPoejn28vbs",
    "d/7/L/kyCSgqE5KQG8jsbtcqJjPz3O+CsFzZLwQ52ce8XiAsGJwDnwfQW7zHhcHbpE4Eb/nupp20sBQ4cdD8FGZWiEnOQZYn",
    "9fsNJAY683JFW4VUGRRPjuaQO+abYUPCKi4sKSPIHaCFRU/u83Feraol01iucPxwgmox68LJysm4MBOSR9SZXwFLYopziQkQ",
    "1/JW40biPCL9whNi0APiJcIv1ayl+pueNrU0T5dr3lhEEqj5jLIK83QbSagVU3/RZclixruMFTAoj1iJIkoD5LOvQMjNEbko",
    "Wbqb7VrEBZRkYgzImG+VGqX/KDTjY2PWR1EENQ/yCh4UB2yTxlgI996Aly2iiOcSM7yiqcIXQt4ExIGmYX6vkAJiLI2qOVZm",
    "l2u5MlbHlo78BVkoMhsKnDC7xJSluFiCbc64wnLNE7iWaniqd4pnJRwxGKcIDle8BFhaqxCHQr1ksAk5EjK52Fxm4CT8EDHm",
    "+4h0hRM8lDAD8S6YZZesdERpImJSh0E5FJx4iYjJyYf8vjAnCkwuMUjM/glv3ch+axrrfJ43E00U4vpYVn6MjPR38Y3Rylth",
    "IYHReOkFeOvSYWaG58O6li0PcmYexCTe8m2ZFFK9FTQbReb0KsXMxMbcRSvxhK8y0fJjvbh5gcIMtMss8rwdczL2o4XR08OA",
    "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",
    "AElFTkSuQmCC"
);
// END-EMBEDDED-LOGO

fn main() -> glib::ExitCode {
    glib::set_application_name(APP_NAME);
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::empty())
        .build();
    app.connect_activate(activate);
    app.run()
}

fn activate(app: &gtk::Application) {
    if let Some(window) = app.active_window() {
        window.present();
        return;
    }

    // A deferred "clear session data" request is applied before WebKit starts,
    // so a shutting-down web process cannot write the old session back to disk.
    apply_pending_session_wipe();

    let session = create_network_session();
    let ui = Rc::new(build_ui(app, &session));
    wire_events(&ui, app, &session);
    ui.window.present();

    if read_geometry(&geometry_path()).maximized {
        ui.window.maximize();
    }

    ui.reload();
}

// ---------------------------------------------------------------------------
// User interface
// ---------------------------------------------------------------------------

struct Ui {
    window: gtk::ApplicationWindow,
    webview: webkit::WebView,
    spinner: gtk::Spinner,
    loading_box: gtk::Box,
    error_box: gtk::Box,
    error_title: gtk::Label,
    error_detail: gtk::Label,
    error_retry: gtk::Button,
    zoom: Cell<f64>,
}

impl Ui {
    fn set_loading_visible(&self, visible: bool) {
        if visible {
            self.spinner.start();
        } else {
            self.spinner.stop();
        }
        self.loading_box.set_visible(visible);
    }

    fn show_error(&self, title: &str, detail: &str) {
        self.set_loading_visible(false);
        let markup = format!("<b>{}</b>", glib::markup_escape_text(title));
        self.error_title.set_markup(&markup);
        self.error_detail.set_text(detail);
        self.webview.set_visible(false);
        self.error_box.set_visible(true);
    }

    fn clear_error(&self) {
        self.error_box.set_visible(false);
        self.webview.set_visible(true);
    }

    fn reload(&self) {
        self.clear_error();
        match self.webview.uri() {
            Some(_) => self.webview.reload(),
            None => self.webview.load_uri(WHATSAPP_URL),
        }
    }

    fn set_zoom(&self, level: f64) {
        let level = clamp_zoom(level);
        self.zoom.set(level);
        self.webview.set_zoom_level(level);
    }

    fn zoom_by(&self, delta: f64) {
        self.set_zoom(self.zoom.get() + delta);
    }
}

fn build_ui(app: &gtk::Application, session: &webkit::NetworkSession) -> Ui {
    let geometry = read_geometry(&geometry_path());

    let webview = webkit::WebView::builder()
        .network_session(session)
        .hexpand(true)
        .vexpand(true)
        .build();

    // Keep WebKit's defaults: JavaScript, cookies, storage, WebRTC and media
    // must stay enabled for WhatsApp Web to work. Only smooth scrolling is
    // opted into, because a chat list is scrolled constantly.
    if let Some(settings) = WebViewExt::settings(&webview) {
        settings.set_enable_smooth_scrolling(true);
        settings.set_enable_developer_extras(false);
        settings.set_media_playback_requires_user_gesture(true);
    }

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title(APP_NAME)
        .default_width(geometry.width)
        .default_height(geometry.height)
        .build();
    window.set_icon_name(Some(ICON_NAME));
    window.set_size_request(MIN_WIDTH, MIN_HEIGHT);

    let header = gtk::HeaderBar::new();
    let menu_button = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .tooltip_text("Main menu")
        .build();
    menu_button.set_menu_model(Some(&build_menu()));
    header.pack_end(&menu_button);
    window.set_titlebar(Some(&header));

    let spinner = gtk::Spinner::new();
    spinner.set_size_request(28, 28);
    let loading_label = gtk::Label::new(Some("Loading WhatsApp Web…"));
    loading_label.add_css_class("dim-label");
    let loading_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    loading_box.set_halign(gtk::Align::Center);
    loading_box.set_valign(gtk::Align::Center);
    loading_box.set_can_target(false);
    loading_box.append(&spinner);
    loading_box.append(&loading_label);

    let error_icon = gtk::Image::from_icon_name("dialog-warning-symbolic");
    error_icon.set_pixel_size(48);
    let error_title = gtk::Label::new(None);
    error_title.set_wrap(true);
    error_title.set_justify(gtk::Justification::Center);
    let error_detail = gtk::Label::new(None);
    error_detail.set_wrap(true);
    error_detail.set_justify(gtk::Justification::Center);
    error_detail.set_max_width_chars(56);
    error_detail.set_selectable(true);
    error_detail.add_css_class("dim-label");
    let error_retry = gtk::Button::with_label("Try Again");
    error_retry.add_css_class("suggested-action");
    error_retry.set_halign(gtk::Align::Center);

    let error_box = gtk::Box::new(gtk::Orientation::Vertical, 12);
    error_box.set_halign(gtk::Align::Center);
    error_box.set_valign(gtk::Align::Center);
    error_box.set_margin_top(24);
    error_box.set_margin_bottom(24);
    error_box.set_margin_start(24);
    error_box.set_margin_end(24);
    error_box.append(&error_icon);
    error_box.append(&error_title);
    error_box.append(&error_detail);
    error_box.append(&error_retry);
    error_box.set_visible(false);

    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&webview));
    overlay.add_overlay(&loading_box);
    overlay.add_overlay(&error_box);
    window.set_child(Some(&overlay));

    Ui {
        window,
        webview,
        spinner,
        loading_box,
        error_box,
        error_title,
        error_detail,
        error_retry,
        zoom: Cell::new(ZOOM_DEFAULT),
    }
}

fn build_menu() -> gio::Menu {
    let menu = gio::Menu::new();
    menu.append(Some("Reload"), Some("win.reload"));
    menu.append(Some("Zoom In"), Some("win.zoom-in"));
    menu.append(Some("Zoom Out"), Some("win.zoom-out"));
    menu.append(Some("Reset Zoom"), Some("win.zoom-reset"));

    let session = gio::Menu::new();
    session.append(Some("Clear Session Data…"), Some("win.clear-session"));
    menu.append_section(None, &session);

    let help = gio::Menu::new();
    help.append(Some("About WArust"), Some("app.about"));
    help.append(Some("Quit"), Some("app.quit"));
    menu.append_section(None, &help);

    menu
}

// ---------------------------------------------------------------------------
// Signal wiring
// ---------------------------------------------------------------------------

fn wire_events(ui: &Rc<Ui>, app: &gtk::Application, session: &webkit::NetworkSession) {
    wire_loading_state(ui);
    wire_navigation(ui);
    wire_permissions(ui, app);
    wire_downloads(session);
    wire_actions(ui, app);
    wire_app_actions(app);
    wire_shortcuts(&ui.window);
    wire_window(ui);
}

fn wire_loading_state(ui: &Rc<Ui>) {
    let ui_clone = ui.clone();
    ui.webview
        .connect_load_changed(move |_webview, event| match event {
            webkit::LoadEvent::Started => {
                ui_clone.clear_error();
                ui_clone.set_loading_visible(true);
            }
            webkit::LoadEvent::Finished => ui_clone.set_loading_visible(false),
            _ => {}
        });

    let ui_clone = ui.clone();
    ui.webview
        .connect_load_failed(move |_webview, _event, failing_uri, error| {
            if is_cancelled(error) {
                // A cancelled load is usually a superseded navigation, not a
                // failure the user needs to see.
                return false;
            }
            let detail = format!(
                "{}\n\n{}\n\nCheck your internet connection, then try again.",
                error.message(),
                failing_uri
            );
            ui_clone.show_error("Could not load WhatsApp Web", &detail);
            true
        });

    let ui_clone = ui.clone();
    ui.webview
        .connect_web_process_terminated(move |_webview, reason| {
            let detail = format!(
                "The WebKit web process stopped unexpectedly ({reason:?}). Reload to start \
WhatsApp Web again. Your linked session is kept."
            );
            ui_clone.show_error("WhatsApp Web stopped responding", &detail);
        });
}

fn wire_navigation(ui: &Rc<Ui>) {
    ui.webview
        .connect_decide_policy(|webview, decision, decision_type| {
            handle_policy_decision(webview, decision, decision_type)
        });
}

fn handle_policy_decision(
    webview: &webkit::WebView,
    decision: &webkit::PolicyDecision,
    decision_type: webkit::PolicyDecisionType,
) -> bool {
    if !matches!(
        decision_type,
        webkit::PolicyDecisionType::NavigationAction | webkit::PolicyDecisionType::NewWindowAction
    ) {
        return false;
    }

    let Some(uri) = navigation_uri(decision) else {
        return false;
    };

    match classify_uri(&uri) {
        UriAction::Block => {
            decision.ignore();
            true
        }
        UriAction::OpenExternal => {
            open_external(&uri);
            decision.ignore();
            true
        }
        UriAction::Allow => {
            if decision_type == webkit::PolicyDecisionType::NewWindowAction {
                // WArust never opens extra windows: reuse the single web view.
                decision.ignore();
                webview.load_uri(&uri);
                true
            } else {
                false
            }
        }
    }
}

/// Extracts the target URI of a navigation policy decision.
///
/// `NavigationAction::request` is borrowed mutably in some releases of the
/// bindings and immutably in others, so the binding is declared `mut` and the
/// resulting lint is allowed instead of pinning the code to one minor version.
#[allow(unused_mut)]
fn navigation_uri(decision: &webkit::PolicyDecision) -> Option<String> {
    let navigation = decision.downcast_ref::<webkit::NavigationPolicyDecision>()?;
    let mut action = navigation.navigation_action()?;
    let request = action.request()?;
    request.uri().map(|uri| uri.to_string())
}

fn wire_permissions(ui: &Rc<Ui>, app: &gtk::Application) {
    ui.webview
        .connect_permission_request(handle_permission_request);

    let app = app.clone();
    ui.webview
        .connect_show_notification(move |_webview, notification| {
            // WebKitGTK hands the notification to the application. Show it with
            // the desktop's own notification service, never with a custom popup.
            let title = notification
                .title()
                .map(|title| title.to_string())
                .unwrap_or_else(|| APP_NAME.to_string());
            let desktop_notification = gio::Notification::new(&title);
            if let Some(body) = notification.body() {
                desktop_notification.set_body(Some(body.as_str()));
            }
            app.send_notification(Some("warust-whatsapp"), &desktop_notification);
            true
        });
}

fn handle_permission_request(
    webview: &webkit::WebView,
    request: &webkit::PermissionRequest,
) -> bool {
    if request.is::<webkit::GeolocationPermissionRequest>() {
        // WhatsApp Web has no legitimate need for the user's location.
        request.deny();
        return true;
    }

    if request.is::<webkit::NotificationPermissionRequest>() {
        let allowed = request.clone();
        let denied = request.clone();
        ask_choice(
            parent_window(webview),
            "Show desktop notifications?",
            "WhatsApp Web is asking to send you notifications. WArust passes them to the \
desktop's notification service.",
            "Allow",
            "Block",
            move || allowed.allow(),
            move || denied.deny(),
        );
        return true;
    }

    if let Some(media) = request.downcast_ref::<webkit::UserMediaPermissionRequest>() {
        let what = match (media.is_for_audio_device(), media.is_for_video_device()) {
            (true, true) => "your microphone and camera",
            (true, false) => "your microphone",
            (false, true) => "your camera",
            (false, false) => "a media device",
        };
        let body = format!(
            "WhatsApp Web is asking to use {what}. Media access depends on your WebKitGTK \
version and desktop environment, and calls may not work everywhere."
        );
        let allowed = request.clone();
        let denied = request.clone();
        ask_choice(
            parent_window(webview),
            "Allow media access?",
            &body,
            "Allow",
            "Block",
            move || allowed.allow(),
            move || denied.deny(),
        );
        return true;
    }

    // Unknown permissions keep WebKit's secure default.
    request.deny();
    true
}

fn wire_downloads(session: &webkit::NetworkSession) {
    // In the WebKitGTK 6.0 API the download lifecycle hangs off the network
    // session rather than the web view.
    session.connect_download_started(|_session, download| {
        // Save into ~/Downloads with a sanitised, unique name instead of
        // silently failing or overwriting an existing file.
        let download = download.clone();
        download.connect_decide_destination(move |download, suggested_filename| {
            let path = download_path(suggested_filename);
            download.set_destination(path.to_string_lossy().as_ref());
            true
        });
    });
}

fn wire_actions(ui: &Rc<Ui>, app: &gtk::Application) {
    {
        let ui_clone = ui.clone();
        add_action(&ui.window, "reload", move || ui_clone.reload());
    }
    {
        let ui_clone = ui.clone();
        add_action(&ui.window, "zoom-in", move || ui_clone.zoom_by(ZOOM_STEP));
    }
    {
        let ui_clone = ui.clone();
        add_action(&ui.window, "zoom-out", move || ui_clone.zoom_by(-ZOOM_STEP));
    }
    {
        let ui_clone = ui.clone();
        add_action(&ui.window, "zoom-reset", move || {
            ui_clone.set_zoom(ZOOM_DEFAULT)
        });
    }
    {
        let ui_clone = ui.clone();
        add_action(&ui.window, "back", move || {
            if ui_clone.webview.can_go_back() {
                ui_clone.webview.go_back();
            }
        });
    }
    {
        let ui_clone = ui.clone();
        add_action(&ui.window, "forward", move || {
            if ui_clone.webview.can_go_forward() {
                ui_clone.webview.go_forward();
            }
        });
    }
    {
        let ui_clone = ui.clone();
        let app = app.clone();
        add_action(&ui.window, "clear-session", move || {
            let app = app.clone();
            ask_choice(
                Some(ui_clone.window.clone().upcast()),
                "Clear session data?",
                "WArust will close and forget the linked device. All locally stored WhatsApp \
Web data (cookies, site storage and caches) is deleted on the next start, and you will need \
to link this computer again by scanning the QR code.",
                "Clear and close",
                "Cancel",
                move || {
                    if let Err(error) = request_session_wipe() {
                        warn(&format!("could not schedule the data wipe: {error}"));
                        return;
                    }
                    app.quit();
                },
                || {},
            );
        });
    }
}

fn wire_shortcuts(window: &gtk::ApplicationWindow) {
    let controller = gtk::ShortcutController::new();
    // Global scope keeps the shortcuts working while the web view has focus.
    controller.set_scope(gtk::ShortcutScope::Global);

    let shortcuts = [
        ("<Control>r", "win.reload"),
        ("F5", "win.reload"),
        ("<Control>plus", "win.zoom-in"),
        ("<Control>equal", "win.zoom-in"),
        ("<Control>minus", "win.zoom-out"),
        ("<Control>0", "win.zoom-reset"),
        ("<Alt>Left", "win.back"),
        ("<Alt>Right", "win.forward"),
        ("<Control>q", "app.quit"),
    ];

    for (accelerator, action_name) in shortcuts {
        match gtk::ShortcutTrigger::parse_string(accelerator) {
            Some(trigger) => {
                let action = gtk::NamedAction::new(action_name);
                let shortcut = gtk::Shortcut::new(Some(trigger), Some(action));
                controller.add_shortcut(shortcut);
            }
            None => warn(&format!("ignoring unparsable shortcut {accelerator}")),
        }
    }

    window.add_controller(controller);
}

fn wire_window(ui: &Rc<Ui>) {
    let retry_ui = ui.clone();
    ui.error_retry.connect_clicked(move |_| retry_ui.reload());

    let close_ui = ui.clone();
    ui.window.connect_close_request(move |_window| {
        save_geometry(&close_ui.window);
        glib::Propagation::Proceed
    });
}

/// Application-level actions, so they are also reachable through D-Bus and
/// accessibility tooling (`org.gtk.Actions.Activate`).
fn wire_app_actions(app: &gtk::Application) {
    let app_clone = app.clone();
    let action = gio::SimpleAction::new("about", None);
    action.connect_activate(move |_action, _parameter| {
        if let Some(window) = app_clone.active_window() {
            if let Ok(window) = window.downcast::<gtk::ApplicationWindow>() {
                show_about(&window);
            }
        }
    });
    app.add_action(&action);
}

fn add_action<F: Fn() + 'static>(window: &gtk::ApplicationWindow, name: &str, handler: F) {
    let action = gio::SimpleAction::new(name, None);
    action.connect_activate(move |_action, _parameter| handler());
    window.add_action(&action);
}

// ---------------------------------------------------------------------------
// Dialogs
// ---------------------------------------------------------------------------

fn show_about(parent: &gtk::ApplicationWindow) {
    let dialog = gtk::Window::builder()
        .title(format!("About {APP_NAME}"))
        .transient_for(parent)
        .modal(true)
        .resizable(false)
        .default_width(460)
        .build();
    dialog.set_icon_name(Some(ICON_NAME));

    let logo = gtk::Image::new();
    logo.set_pixel_size(72);
    match logo_texture() {
        Some(texture) => logo.set_paintable(Some(&texture)),
        None => logo.set_icon_name(Some(ICON_NAME)),
    }

    let name = gtk::Label::new(None);
    name.set_markup(&format!("<b><big>{APP_NAME}</big></b>"));
    let version = gtk::Label::new(Some(&format!(
        "Version {} — unofficial WhatsApp Web wrapper",
        env!("CARGO_PKG_VERSION")
    )));
    version.add_css_class("dim-label");

    let session = gtk::Label::new(Some(&format!(
        "Session data: {}",
        webkit_data_dir().display()
    )));
    session.set_wrap(true);
    session.set_justify(gtk::Justification::Center);
    session.set_selectable(true);
    session.add_css_class("dim-label");

    let disclaimer = gtk::Label::new(Some(DISCLAIMER));
    disclaimer.set_wrap(true);
    disclaimer.set_justify(gtk::Justification::Center);
    disclaimer.set_max_width_chars(44);
    disclaimer.add_css_class("dim-label");

    let close_button = gtk::Button::with_label("Close");
    close_button.set_halign(gtk::Align::Center);
    close_button.add_css_class("suggested-action");
    {
        let dialog = dialog.clone();
        close_button.connect_clicked(move |_| dialog.close());
    }

    let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
    content.set_margin_top(24);
    content.set_margin_bottom(18);
    content.set_margin_start(24);
    content.set_margin_end(24);
    content.append(&logo);
    content.append(&name);
    content.append(&version);
    content.append(&session);
    content.append(&disclaimer);
    content.append(&close_button);
    dialog.set_child(Some(&content));
    dialog.set_default_widget(Some(&close_button));

    close_on_escape(&dialog);
    dialog.present();
}

fn ask_choice<F, G>(
    parent: Option<gtk::Window>,
    heading: &str,
    body: &str,
    accept_label: &str,
    cancel_label: &str,
    on_accept: F,
    on_cancel: G,
) where
    F: Fn() + 'static,
    G: Fn() + 'static,
{
    let dialog = gtk::Window::builder()
        .title(heading)
        .modal(true)
        .resizable(false)
        .default_width(440)
        .build();
    if let Some(parent) = parent {
        dialog.set_transient_for(Some(&parent));
    }

    let heading_label = gtk::Label::new(None);
    heading_label.set_markup(&format!("<b>{}</b>", glib::markup_escape_text(heading)));
    heading_label.set_xalign(0.0);
    heading_label.set_wrap(true);

    let body_label = gtk::Label::new(Some(body));
    body_label.set_xalign(0.0);
    body_label.set_wrap(true);
    body_label.set_max_width_chars(52);

    let accept_button = gtk::Button::with_label(accept_label);
    accept_button.add_css_class("suggested-action");
    let cancel_button = gtk::Button::with_label(cancel_label);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    buttons.set_halign(gtk::Align::End);
    buttons.append(&cancel_button);
    buttons.append(&accept_button);

    let content = gtk::Box::new(gtk::Orientation::Vertical, 12);
    content.set_margin_top(18);
    content.set_margin_bottom(18);
    content.set_margin_start(18);
    content.set_margin_end(18);
    content.append(&heading_label);
    content.append(&body_label);
    content.append(&buttons);
    dialog.set_child(Some(&content));
    dialog.set_default_widget(Some(&accept_button));

    let state: Rc<(F, G, Cell<bool>)> = Rc::new((on_accept, on_cancel, Cell::new(false)));

    {
        let state = state.clone();
        let dialog = dialog.clone();
        accept_button.connect_clicked(move |_| {
            if !state.2.replace(true) {
                (state.0)();
            }
            dialog.close();
        });
    }
    {
        let state = state.clone();
        let dialog = dialog.clone();
        cancel_button.connect_clicked(move |_| {
            if !state.2.replace(true) {
                (state.1)();
            }
            dialog.close();
        });
    }
    {
        let state = state.clone();
        dialog.connect_close_request(move |_| {
            if !state.2.replace(true) {
                (state.1)();
            }
            glib::Propagation::Proceed
        });
    }

    close_on_escape(&dialog);
    dialog.present();
}

fn close_on_escape(window: &gtk::Window) {
    let controller = gtk::EventControllerKey::new();
    let window_ref = window.clone();
    controller.connect_key_pressed(move |_controller, key, _code, _modifiers| {
        if key == gtk::gdk::Key::Escape {
            window_ref.close();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(controller);
}

fn parent_window(widget: &impl IsA<gtk::Widget>) -> Option<gtk::Window> {
    widget.root().and_then(|root| root.downcast().ok())
}

// ---------------------------------------------------------------------------
// URI policy
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UriAction {
    /// Load inside the WArust window.
    Allow,
    /// Hand over to the desktop's default handler.
    OpenExternal,
    /// Refuse silently.
    Block,
}

fn classify_uri(raw_uri: &str) -> UriAction {
    let uri = raw_uri.trim();
    if uri.is_empty() {
        return UriAction::Block;
    }

    // WebKit itself uses about:blank for a fresh, empty view.
    if uri.eq_ignore_ascii_case("about:blank") {
        return UriAction::Allow;
    }

    let Some((scheme, rest)) = uri.split_once(':') else {
        return UriAction::Block;
    };

    match scheme.to_ascii_lowercase().as_str() {
        "https" | "http" => match host_of(rest) {
            Some(host) if is_internal_host(&host) => UriAction::Allow,
            Some(_) => UriAction::OpenExternal,
            None => UriAction::Block,
        },
        // Safe, well understood desktop hand-off schemes.
        "mailto" | "tel" => UriAction::OpenExternal,
        // file:, javascript:, data:, blob:, about: and every other scheme stay
        // inside the sandbox and are never handed to the desktop.
        _ => UriAction::Block,
    }
}

fn host_of(rest: &str) -> Option<String> {
    let rest = rest.strip_prefix("//")?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    let host = host.split(':').next()?.trim();
    if host.is_empty() {
        None
    } else {
        Some(host.to_ascii_lowercase())
    }
}

fn is_internal_host(host: &str) -> bool {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    INTERNAL_DOMAINS.iter().any(|domain| {
        host == *domain
            || host
                .strip_suffix(*domain)
                .is_some_and(|prefix| prefix.ends_with('.'))
    })
}

fn open_external(uri: &str) {
    if let Err(error) = gio::AppInfo::launch_default_for_uri(uri, None::<&gio::AppLaunchContext>) {
        warn(&format!("could not open external link: {error}"));
    }
}

/// WebKit reports a superseded navigation as "Load request cancelled". Those
/// are routine while the user clicks around, so they are not surfaced.
fn is_cancelled(error: &glib::Error) -> bool {
    error.message().to_ascii_lowercase().contains("cancel")
}

fn clamp_zoom(level: f64) -> f64 {
    let clamped = level.clamp(ZOOM_MIN, ZOOM_MAX);
    (clamped * 10.0).round() / 10.0
}

// ---------------------------------------------------------------------------
// Session, storage and window geometry
// ---------------------------------------------------------------------------

fn create_network_session() -> webkit::NetworkSession {
    let data_dir = webkit_data_dir();
    let cache_dir = webkit_cache_dir();
    ensure_private_dir(&data_dir);
    ensure_private_dir(&cache_dir);

    let data = data_dir.to_string_lossy().to_string();
    let cache = cache_dir.to_string_lossy().to_string();
    // A non-ephemeral session keeps cookies and site storage on disk, so the
    // linked device survives a restart for as long as WhatsApp allows it.
    webkit::NetworkSession::new(Some(data.as_str()), Some(cache.as_str()))
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn xdg_dir(variable: &str, fallback: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home_dir().join(fallback))
}

fn data_home() -> PathBuf {
    xdg_dir("XDG_DATA_HOME", ".local/share")
}

fn cache_home() -> PathBuf {
    xdg_dir("XDG_CACHE_HOME", ".cache")
}

fn config_home() -> PathBuf {
    xdg_dir("XDG_CONFIG_HOME", ".config")
}

fn webkit_data_dir() -> PathBuf {
    data_home().join("warust").join("webkit")
}

fn webkit_cache_dir() -> PathBuf {
    cache_home().join("warust").join("webkit")
}

fn geometry_path() -> PathBuf {
    config_home().join("warust").join("window.conf")
}

fn wipe_marker_path() -> PathBuf {
    data_home().join("warust").join("clear-pending")
}

fn ensure_private_dir(path: &Path) {
    if let Err(error) = std::fs::create_dir_all(path) {
        warn(&format!("could not create {}: {error}", path.display()));
        return;
    }
    let permissions = std::fs::Permissions::from_mode(0o700);
    if let Err(error) = std::fs::set_permissions(path, permissions) {
        warn(&format!(
            "could not restrict permissions on {}: {error}",
            path.display()
        ));
    }
}

/// Records the request to forget the linked session. The wipe itself runs on
/// the next start, before WebKit is created, so a shutting-down web process
/// cannot write the old session back to disk.
fn request_session_wipe() -> io::Result<()> {
    let marker = wipe_marker_path();
    if let Some(parent) = marker.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&marker, b"pending\n")
}

fn apply_pending_session_wipe() {
    let marker = wipe_marker_path();
    if !marker.exists() {
        return;
    }

    for directory in [webkit_data_dir(), webkit_cache_dir()] {
        if !directory.exists() {
            continue;
        }
        if let Err(error) = std::fs::remove_dir_all(&directory) {
            warn(&format!(
                "could not remove {}: {error}",
                directory.display()
            ));
        }
    }

    if let Err(error) = std::fs::remove_file(&marker) {
        warn(&format!("could not remove {}: {error}", marker.display()));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Geometry {
    width: i32,
    height: i32,
    maximized: bool,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            maximized: false,
        }
    }
}

fn parse_geometry(text: &str) -> Geometry {
    let mut geometry = Geometry::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "width" => {
                if let Ok(width) = value.parse::<i32>() {
                    geometry.width = width.clamp(MIN_WIDTH, 20000);
                }
            }
            "height" => {
                if let Ok(height) = value.parse::<i32>() {
                    geometry.height = height.clamp(MIN_HEIGHT, 20000);
                }
            }
            "maximized" => geometry.maximized = value == "1",
            _ => {}
        }
    }
    geometry
}

fn format_geometry(geometry: &Geometry) -> String {
    format!(
        "width={}\nheight={}\nmaximized={}\n",
        geometry.width,
        geometry.height,
        u8::from(geometry.maximized)
    )
}

fn read_geometry(path: &Path) -> Geometry {
    match std::fs::read_to_string(path) {
        Ok(text) => parse_geometry(&text),
        Err(_) => Geometry::default(),
    }
}

fn save_geometry(window: &gtk::ApplicationWindow) {
    let geometry = Geometry {
        width: window.width(),
        height: window.height(),
        maximized: window.is_maximized(),
    };
    let path = geometry_path();
    if let Some(parent) = path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            warn(&format!("could not create {}: {error}", parent.display()));
            return;
        }
    }
    if let Err(error) = std::fs::write(&path, format_geometry(&geometry)) {
        warn(&format!("could not save window geometry: {error}"));
    }
}

// ---------------------------------------------------------------------------
// Downloads
// ---------------------------------------------------------------------------

fn download_path(suggested_filename: &str) -> PathBuf {
    let directory = download_dir();
    let _ = std::fs::create_dir_all(&directory);
    unique_path(&directory, &sanitize_filename(suggested_filename))
}

fn download_dir() -> PathBuf {
    home_dir().join("Downloads")
}

fn sanitize_filename(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let cleaned: String = base
        .chars()
        .map(|character| {
            if character.is_control() {
                '_'
            } else {
                character
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim().to_string();
    if trimmed.is_empty() {
        "download".to_string()
    } else {
        trimmed
    }
}

fn unique_path(directory: &Path, name: &str) -> PathBuf {
    let candidate = directory.join(name);
    if !candidate.exists() {
        return candidate;
    }

    let path = Path::new(name);
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("download");
    let extension = path.extension().and_then(|extension| extension.to_str());

    for index in 1..10_000 {
        let file_name = match extension {
            Some(extension) => format!("{stem} ({index}).{extension}"),
            None => format!("{stem} ({index})"),
        };
        let candidate = directory.join(file_name);
        if !candidate.exists() {
            return candidate;
        }
    }

    directory.join(name)
}

// ---------------------------------------------------------------------------
// Embedded icon
// ---------------------------------------------------------------------------

fn logo_texture() -> Option<gtk::gdk::Texture> {
    let bytes = decode_base64(LOGO_PNG_BASE64)?;
    let bytes = glib::Bytes::from_owned(bytes);
    gtk::gdk::Texture::from_bytes(&bytes).ok()
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut output = Vec::with_capacity(input.len() / 4 * 3);
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;

    for byte in input.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return None,
        };

        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }

    Some(output)
}

fn warn(message: &str) {
    eprintln!("warust: {message}");
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_whatsapp_navigation_inside_the_window() {
        assert_eq!(classify_uri("https://web.whatsapp.com/"), UriAction::Allow);
        assert_eq!(
            classify_uri("https://web.whatsapp.com/#/chat/1234"),
            UriAction::Allow
        );
        assert_eq!(
            classify_uri("https://static.whatsapp.net/media/1.jpg"),
            UriAction::Allow
        );
        assert_eq!(classify_uri("https://WHATSAPP.com./faq"), UriAction::Allow);
        assert_eq!(classify_uri("about:blank"), UriAction::Allow);
    }

    #[test]
    fn sends_other_websites_to_the_desktop_browser() {
        assert_eq!(
            classify_uri("https://example.com/"),
            UriAction::OpenExternal
        );
        assert_eq!(
            classify_uri("https://whatsapp.com.evil.example/login"),
            UriAction::OpenExternal
        );
        assert_eq!(
            classify_uri("https://evil-whatsapp.com/"),
            UriAction::OpenExternal
        );
        assert_eq!(
            classify_uri("http://example.com/a"),
            UriAction::OpenExternal
        );
    }

    #[test]
    fn allows_only_safe_external_schemes() {
        assert_eq!(
            classify_uri("mailto:support@example.com"),
            UriAction::OpenExternal
        );
        assert_eq!(classify_uri("tel:+62000000000"), UriAction::OpenExternal);
        assert_eq!(classify_uri("file:///etc/passwd"), UriAction::Block);
        assert_eq!(classify_uri("javascript:alert(1)"), UriAction::Block);
        assert_eq!(classify_uri("data:text/html,hi"), UriAction::Block);
        assert_eq!(
            classify_uri("blob:https://web.whatsapp.com/1"),
            UriAction::Block
        );
        assert_eq!(classify_uri("weird-scheme:x"), UriAction::Block);
        assert_eq!(classify_uri("   "), UriAction::Block);
        assert_eq!(classify_uri("no-scheme"), UriAction::Block);
    }

    #[test]
    fn extracts_hosts_from_authorities() {
        assert_eq!(
            host_of("//web.whatsapp.com/chat"),
            Some("web.whatsapp.com".into())
        );
        assert_eq!(
            host_of("//user@web.whatsapp.com:443/x"),
            Some("web.whatsapp.com".into())
        );
        assert_eq!(host_of("//example.com?q=1"), Some("example.com".into()));
        assert_eq!(host_of("///no-host"), None);
        assert_eq!(host_of("//"), None);
    }

    #[test]
    fn clamps_and_saves_window_geometry() {
        let geometry = parse_geometry("width=1400\nheight=900\nmaximized=1\n");
        assert_eq!(
            geometry,
            Geometry {
                width: 1400,
                height: 900,
                maximized: true,
            }
        );

        let tiny = parse_geometry("width=10\nheight=10");
        assert_eq!(tiny.width, MIN_WIDTH);
        assert_eq!(tiny.height, MIN_HEIGHT);

        let broken = parse_geometry("garbage\nwidth=nope\n");
        assert_eq!(broken, Geometry::default());

        let round_trip = parse_geometry(&format_geometry(&geometry));
        assert_eq!(round_trip, geometry);
    }

    #[test]
    fn clamps_zoom_between_documented_limits() {
        assert_eq!(clamp_zoom(0.1), ZOOM_MIN);
        assert_eq!(clamp_zoom(9.0), ZOOM_MAX);
        assert_eq!(clamp_zoom(1.0), 1.0);
        assert_eq!(clamp_zoom(1.13), 1.1);
    }

    #[test]
    fn sanitises_download_file_names() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename("C:\\Windows\\x.exe"), "x.exe");
        assert_eq!(sanitize_filename("photo.jpg"), "photo.jpg");
        assert_eq!(sanitize_filename(".."), "download");
        assert_eq!(sanitize_filename(""), "download");
    }

    #[test]
    fn decodes_base64_payloads() {
        assert_eq!(decode_base64(""), Some(Vec::new()));
        assert_eq!(decode_base64("aGVsbG8="), Some(b"hello".to_vec()));
        assert_eq!(
            decode_base64("aGVs\nbG8="),
            Some(b"hello".to_vec()),
            "line breaks are ignored"
        );
        assert_eq!(decode_base64("a*b"), None);
    }

    #[test]
    fn embeds_a_valid_png_logo() {
        let bytes = decode_base64(LOGO_PNG_BASE64).expect("logo must decode");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n", "logo must be a PNG");
        assert!(bytes.len() > 10_000, "logo looks truncated");
    }
}
