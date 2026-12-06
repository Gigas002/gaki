//! Application state, the run loops, and the `libgaki` worker ([`worker`]).

mod artwork;
pub mod browser;
#[cfg(feature = "social")]
pub mod chat;
pub mod client;
pub mod clock;
/// A library entry: its fields, status and ProtonDB rating.
pub mod game;
pub(crate) mod keys;
pub mod library;
pub mod marks;
mod marquee;
pub mod steam;
mod terminal;
pub mod worker;

/// What the run loops return. Their errors come from the terminal, the
/// config file, and the client, so they're boxed.
pub type AppResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

use crate::config::Config;

/// What the TUI shows, beyond the library: the mode and the sign-in being typed.
pub struct App {
    /// The screen shown.
    pub mode: Mode,
    /// The account name being typed, or the last one.
    pub user: String,
    /// In-progress password entry (classic login). Never persisted.
    pub password: String,
    /// In-progress Steam Guard code entry.
    pub guard_code: String,
    /// The view waiting for a fresh login (`reauth_sensitive`); it opens once
    /// the login finishes and the library is back.
    #[cfg(feature = "inventory")]
    pub reauth: Option<SensitiveView>,
}

/// A view that reads sensitive account data: with `reauth_sensitive` on, it
/// opens only after a fresh login.
#[cfg(feature = "inventory")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensitiveView {
    /// The wallet.
    Wallet,
    /// The inventory for this app id.
    Inventory(i32),
    /// The market listings.
    #[cfg(feature = "market")]
    Listings,
}

#[cfg(feature = "inventory")]
impl SensitiveView {
    /// The view's name, for the sign-in prompt.
    pub fn label(self) -> &'static str {
        match self {
            SensitiveView::Wallet => "wallet",
            SensitiveView::Inventory(_) => "inventory",
            #[cfg(feature = "market")]
            SensitiveView::Listings => "market listings",
        }
    }

    fn open(self, browser: &mut browser::Browser) {
        match self {
            SensitiveView::Wallet => {
                if let Err(e) = browser.open_wallet() {
                    browser.notice = Some(format!("Wallet: {e}"));
                }
            }
            SensitiveView::Inventory(app_id) => browser.open_inventory(app_id),
            #[cfg(feature = "market")]
            SensitiveView::Listings => browser.open_market(),
        }
    }
}

/// What the TUI is doing, and so which screen it shows.
#[derive(PartialEq, Clone)]
pub enum Mode {
    /// Choosing how to sign in.
    Login,
    /// Signing in with a QR code.
    LoginQr,
    /// Typing the Steam username (classic login).
    LoginUser,
    /// Typing the Steam password (classic login).
    LoginPass,
    /// Classic login in progress (connecting / awaiting confirmation).
    LoginClassic,
    /// Typing a Steam Guard code prompted during classic login.
    LoginGuard,
    /// Checking the stored session and loading the library.
    Loading,
    /// The main library browser (filter tabs, list, detail, status bar).
    Browse,
    /// No session: the sign-in choice, saying so (nothing enters this mode yet).
    Failed,
    /// The client stopped, with why; `q` quits.
    Terminated(String),
}

impl App {
    /// The start: loading, with `default_user`, or the sign-in choice without one.
    pub fn new(config: &Config) -> App {
        let user = config.default_user.clone();
        App {
            mode: if user.is_empty() {
                Mode::Login
            } else {
                Mode::Loading
            },
            user,
            password: String::new(),
            guard_code: String::new(),
            #[cfg(feature = "inventory")]
            reauth: None,
        }
    }

    /// Open `view`, or, when it needs a fresh login first, go to the sign-in
    /// page and open it afterwards.
    #[cfg(feature = "inventory")]
    pub fn open_sensitive(&mut self, browser: &mut browser::Browser, view: SensitiveView) {
        if gaki_app::auth::reauth_needed() {
            self.reauth = Some(view);
            self.mode = Mode::Login;
        } else {
            view.open(browser);
        }
    }

    /// Back in the library: open the view a login was for, if there is one.
    /// Without a fresh login (the sign-in was skipped) it stays closed.
    #[cfg(feature = "inventory")]
    pub fn resume_sensitive(&mut self, browser: &mut browser::Browser) {
        if self.mode != Mode::Browse {
            return;
        }
        let Some(view) = self.reauth.take() else {
            return;
        };
        if gaki_app::auth::reauth_needed() {
            browser.notice = Some(format!(
                "The {} needs a fresh sign-in (reauth_sensitive).",
                view.label()
            ));
        } else {
            view.open(browser);
        }
    }
}
