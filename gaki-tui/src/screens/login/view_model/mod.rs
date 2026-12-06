//! What the screens before the library say: each is a top pane and a help box, both
//! titled text boxes, except the splash (sized to its pane by the view) and the QR
//! code (drawn by the view).

use crate::app::client::{Client, State};
use crate::app::steam::LoginPhase;
use crate::app::{App, Mode};

#[cfg(test)]
mod tests;

/// The GAKI wordmark and tagline.
pub const SPLASH: &str = include_str!("../../../../assets/splash.txt");

/// How a box's text lines up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// Flush left.
    Left,
    /// Centred.
    Center,
}

/// A titled box of text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoBox {
    /// The title.
    pub title: String,
    /// The text.
    pub content: String,
    /// How it lines up.
    pub align: Align,
}

/// The top pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Top {
    /// A box of text.
    Box(InfoBox),
    /// The splash, as large as fits.
    Splash,
    /// The QR sign-in: the challenge URL once there is one.
    Qr(Option<String>),
    /// Nothing (the library draws itself).
    Empty,
}

/// A screen before the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginVm {
    /// The top pane.
    pub top: Top,
    /// The keys' help.
    pub help: InfoBox,
}

fn infobox(title: impl Into<String>, content: impl Into<String>, align: Align) -> InfoBox {
    InfoBox {
        title: title.into(),
        content: content.into(),
        align,
    }
}

/// The screen for `app.mode`.
pub fn build(app: &App, client: &Client) -> LoginVm {
    let guard_kind = || match client.get_login_phase() {
        LoginPhase::GuardCode(kind) => kind,
        _ => String::new(),
    };
    let help = match app.mode {
        Mode::Terminated(_) => terminated_help(),
        Mode::Login | Mode::Failed => login_help(),
        Mode::LoginQr => qr_help(),
        Mode::LoginUser => login_user(app.user.clone()),
        Mode::LoginPass => login_pass(app.password.len()),
        Mode::LoginClassic => login_classic_help(),
        Mode::LoginGuard => login_guard(guard_kind(), app.guard_code.clone()),
        Mode::Loading => match client.get_state() {
            Ok(State::Loaded(count, of)) => loaded(count, of),
            _ => loading(),
        },
        Mode::Browse => loading(),
    };
    let top = match &app.mode {
        Mode::Failed => Top::Box(no_session()),
        Mode::Login => Top::Box(login_landing(client.get_last_error(), reauth_label(app))),
        Mode::LoginQr => Top::Qr(client.get_qr()),
        Mode::LoginUser | Mode::LoginPass | Mode::Loading => Top::Splash,
        Mode::LoginClassic => {
            let status = match client.get_login_phase() {
                LoginPhase::AwaitingConfirmation => {
                    "Signing in — if prompted, approve this login in your Steam Mobile app..."
                        .to_string()
                }
                LoginPhase::DeviceConfirmation => {
                    "Approve this login in your Steam Mobile app, then wait...".to_string()
                }
                LoginPhase::Failed(msg) => format!("Login failed: {}", msg),
                _ => "Signing in...".to_string(),
            };
            Top::Box(login_classic(status))
        }
        Mode::LoginGuard => Top::Box(login_guard(guard_kind(), app.guard_code.clone())),
        Mode::Terminated(err) => Top::Box(terminated(err.clone())),
        Mode::Browse => Top::Empty,
    };
    LoginVm { top, help }
}

/// The first frame, drawn while the session is probed.
pub fn startup() -> LoginVm {
    LoginVm {
        top: Top::Splash,
        help: patience(),
    }
}

fn terminated(err: String) -> InfoBox {
    infobox(
        "Oh dear...",
        format!(
            "Something has crashed.. For more details please refer to the error below:\n\n{}",
            err
        ),
        Align::Left,
    )
}

fn no_session() -> InfoBox {
    infobox(
        "gaki",
        format!(
            "{}\n Uhoh. Could not find a session. Have you run `gaki-cli login`?",
            SPLASH
        ),
        Align::Center,
    )
}

fn patience() -> InfoBox {
    infobox(
        "Welcome",
        "Checking cache (on load, you can press 'r' to invalidate cache)",
        Align::Left,
    )
}

fn loaded(count: i32, of: i32) -> InfoBox {
    let p = if of < 0 {
        "Calculating...".to_string()
    } else {
        let p = 100. * (count as f32) / (of as f32);
        format!("Loading %{:.1}", p)
    };
    infobox("Please wait", p, Align::Left)
}

/// The help box while signing in and loading.
pub fn loading() -> InfoBox {
    infobox("Please wait", "Logging in and updating...", Align::Left)
}

/// What the pending sensitive view is called, when a fresh login is for one.
fn reauth_label(app: &App) -> Option<&'static str> {
    #[cfg(feature = "inventory")]
    return app.reauth.map(|v| v.label());
    #[cfg(not(feature = "inventory"))]
    {
        let _ = app;
        None
    }
}

/// Landing page shown when no Steam session is available. Offers classic
/// (username/password) login and a QR login.
fn login_landing(error: Option<String>, reauth_for: Option<&str>) -> InfoBox {
    // Instructions come first so they stay visible even when the (tall)
    // splash overflows the panel.
    let problem = match error {
        Some(err) => format!("\n {}\n", err),
        None => String::new(),
    };
    let (why, back) = match reauth_for {
        Some(view) => (
            format!(" Sign in again to open the {view} (reauth_sensitive)."),
            "\n [Esc]    back to the library",
        ),
        None => (" No Steam session found.".to_string(), ""),
    };
    infobox(
        "Sign in",
        format!(
            "{why}{}\n [Enter]  sign in with username & password\n [y]      sign in by QR code (Steam Mobile app)\n [r]      re-check session (after `gaki-cli login`){back}\n [q]      quit\n\n{}",
            problem, SPLASH
        ),
        Align::Center,
    )
}

/// Classic-login username entry.
fn login_user(user: String) -> InfoBox {
    infobox(
        "Steam username (Enter to continue, Esc to cancel)",
        user,
        Align::Left,
    )
}

/// Classic-login password entry (masked).
fn login_pass(len: usize) -> InfoBox {
    infobox(
        "Steam password (Enter to sign in, Esc to go back)",
        "*".repeat(len),
        Align::Left,
    )
}

/// Status page while a classic login is connecting / awaiting confirmation.
fn login_classic(status: String) -> InfoBox {
    infobox(
        "Signing in ([Esc] cancel, [q] quit)",
        format!("{}\n\n{}", SPLASH, status),
        Align::Center,
    )
}

/// Steam Guard code entry, prompted mid-login.
fn login_guard(kind: String, code: String) -> InfoBox {
    let label = match kind.as_str() {
        "email" => "Enter the Steam Guard code emailed to you",
        "device" => "Enter the Steam Guard code from your authenticator",
        _ => "Enter your Steam Guard code",
    };
    infobox(
        format!("{} (Enter to submit, Esc to cancel)", label),
        code,
        Align::Left,
    )
}

fn login_classic_help() -> InfoBox {
    infobox(
        "Signing in",
        "Please wait — approve on your Steam Mobile app if prompted | [Esc] cancel | [q] quit",
        Align::Left,
    )
}

fn login_help() -> InfoBox {
    infobox(
        "Sign in",
        "[Enter] username/password  |  [y] QR code  |  [r] re-check  |  [q] quit",
        Align::Left,
    )
}

fn qr_help() -> InfoBox {
    infobox(
        "Waiting for scan",
        "Scan the code with the Steam Mobile app | [Esc] cancel | [q] quit",
        Align::Left,
    )
}

fn terminated_help() -> InfoBox {
    infobox("Woops.", "Press q to quit.", Align::Left)
}
