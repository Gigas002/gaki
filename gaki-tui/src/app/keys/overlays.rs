//! Keys in the library's overlays and prompts. The first open one, in the
//! order below, takes the key. Overlays with a `keybinds.toml` section look
//! their keys up in [`keymap`]: their own section first, then `[overlay]`.
//! Text prompts and y/n confirms keep fixed keys.

use ratatui::crossterm::event::KeyCode;

use crate::keymap::Key;

use crate::app::AppResult;
use crate::app::library::Library;

/// Handle `input` in the open overlay; overlays a build leaves out are
/// skipped. Returns `false` when none is open.
pub(super) fn key(lib: &mut Library, key: Key) -> AppResult<bool> {
    let input = key.code;
    let Library {
        app,
        browser,
        client,
        ..
    } = lib;
    #[cfg(feature = "versioning")]
    if browser.show_versions {
        crate::screens::versions::key(browser, key);
        return Ok(true);
    }
    if browser.show_launch_targets {
        crate::screens::launch_targets::key(browser, client, key)?;
        return Ok(true);
    }
    if browser.show_game_config {
        crate::screens::game_config::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "collections")]
    if browser.show_collections {
        crate::screens::collections::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "cloud")]
    if browser.show_cloud {
        crate::screens::cloud::key(browser, key);
        return Ok(true);
    }
    if browser.show_achievements {
        crate::screens::achievements::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "social")]
    if browser.show_chat {
        // Chat view: Esc close, Enter send, typing composes.
        match input {
            KeyCode::Esc => browser.close_chat(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.chat_send(),
            KeyCode::Backspace => browser.chat_pop(),
            KeyCode::Char(c) => browser.chat_push(c),
            _ => {}
        }
        return Ok(true);
    }
    #[cfg(feature = "social")]
    if browser.user_profile.is_some() {
        crate::screens::user_profile::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "social")]
    if browser.show_friend_add {
        crate::screens::friend_add::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "social")]
    if browser.confirm_friend_remove {
        crate::screens::friends::remove_key(browser, key);
        return Ok(true);
    }
    // The Friends panel stays focused under a friend's wishlist (`w`), so
    // the Store overlays above it take keys first.
    #[cfg(feature = "social")]
    if browser.friends_focused() && !store_overlay_open(browser) {
        crate::screens::friends::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "inventory")]
    if browser.show_inventory {
        crate::screens::inventory::key(browser, key);
        return Ok(true);
    }
    if browser.show_launch {
        crate::screens::launch::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "market")]
    if browser.show_market {
        crate::screens::market::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "market")]
    if browser.show_market_search {
        crate::screens::market_search::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "workshop")]
    if browser.show_workshop {
        crate::screens::workshop::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.confirm_install {
        crate::screens::confirm::install_key(browser, client, key)?;
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.show_install_picker {
        crate::screens::install_picker::key(browser, client, key)?;
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.confirm_uninstall {
        crate::screens::confirm::uninstall_key(browser, key);
        return Ok(true);
    }
    if browser.show_dlc {
        crate::screens::dlc::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "versioning")]
    if browser.show_branches {
        crate::screens::branches::key(browser, key);
        return Ok(true);
    }
    if browser.show_running {
        crate::screens::running::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.show_proton && browser.confirm_proton_uninstall {
        crate::screens::proton::confirm_key(browser, key);
        return Ok(true);
    }
    if browser.show_proton {
        crate::screens::proton::key(browser, client, key);
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.installs.is_some() {
        crate::screens::installs::key(browser, client, key)?;
        return Ok(true);
    }
    // The per-game Store overlay can sit on top of the Steam Store one.
    if browser.game_info.is_some() {
        crate::screens::game_info::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "store")]
    if browser.store.is_some() {
        crate::screens::store::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "store")]
    if browser.shop.is_some() {
        crate::screens::shop::key(browser, key);
        return Ok(true);
    }
    if browser.show_depots {
        crate::screens::depots::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.show_move {
        crate::screens::relocate::key(browser, crate::screens::relocate::Prompt::Move, key);
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.show_relink {
        crate::screens::relocate::key(browser, crate::screens::relocate::Prompt::Relink, key);
        return Ok(true);
    }
    #[cfg(feature = "install")]
    if browser.show_import {
        crate::screens::relocate::key(browser, crate::screens::relocate::Prompt::Import, key);
        return Ok(true);
    }
    if browser.show_help {
        crate::screens::help::key(browser, key);
        return Ok(true);
    }
    if browser.show_account {
        crate::screens::account::key(app, browser, key);
        return Ok(true);
    }
    if browser.show_config {
        crate::screens::settings::key(browser, key);
        return Ok(true);
    }
    #[cfg(feature = "inventory")]
    if browser.show_wallet {
        crate::screens::wallet::key(browser);
        return Ok(true);
    }
    if browser.filtering {
        // Live text filter focused: typing edits the query.
        match input {
            KeyCode::Esc => {
                browser.filtering = false;
                browser.clear_query();
            }
            KeyCode::Char('\n') | KeyCode::Enter => browser.filtering = false,
            KeyCode::Backspace => browser.pop_query(),
            KeyCode::Down => browser.next(),
            KeyCode::Up => browser.previous(),
            KeyCode::Char(c) => browser.push_query(c),
            _ => {}
        }
        return Ok(true);
    }
    Ok(false)
}

/// The Steam Store overlay or the per-game Store overlay is open.
#[cfg(feature = "social")]
fn store_overlay_open(browser: &crate::app::browser::Browser) -> bool {
    #[cfg(feature = "store")]
    {
        browser.shop.is_some() || browser.store.is_some()
    }
    #[cfg(not(feature = "store"))]
    {
        let _ = browser;
        false
    }
}
