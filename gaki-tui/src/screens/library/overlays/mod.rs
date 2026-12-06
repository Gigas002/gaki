//! The overlays that float over the library, drawn in a fixed order so a
//! confirmation prompt always sits above the overlay that asked for it. Each open
//! overlay's view model is built from the library's state and drawn by its view,
//! over a [`Cover`] that blanks the library under it.

use ratatui::Frame;

use crate::app::browser::Browser;
use crate::ui;
#[cfg(feature = "install")]
use crate::utils::stateful::Named;

use gaki_tui_ui::atoms::cover::Cover;

#[cfg(test)]
mod tests;

/// Draw every open overlay over the library.
pub fn draw(frame: &mut Frame, browser: &Browser) {
    // Achievements overlay floats above everything.
    if browser.show_achievements {
        let area = ui::centered_rect(72, 82, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::achievements::view::draw(
            frame,
            area,
            &crate::screens::achievements::view_model::build(browser),
        );
    }

    // Chat view floats above everything (the in-app conversation
    // overlay; a chat can also be popped into its own terminal).
    #[cfg(feature = "social")]
    if browser.show_chat {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::chat::view::draw(
            frame,
            area,
            &crate::screens::chat::view_model::build(browser),
        );
    }

    // Inventory overlay floats above everything.
    #[cfg(feature = "inventory")]
    if browser.show_inventory {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::inventory::view::draw(
            frame,
            area,
            &crate::screens::inventory::view_model::build(browser),
        );
    }

    // Market listings overlay floats above everything.
    #[cfg(feature = "market")]
    if browser.show_market {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::market::view::draw(
            frame,
            area,
            &crate::screens::market::view_model::build(browser),
        );
    }

    // Community Market search overlay floats above everything.
    #[cfg(feature = "market")]
    if browser.show_market_search {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        // Pass the inner content height (minus the block border) so the
        // result window never overflows the overlay.
        let rows = area.height.saturating_sub(2) as usize;
        crate::screens::market_search::view::draw(
            frame,
            area,
            &crate::screens::market_search::view_model::build(browser, rows),
        );
    }

    // Workshop overlay floats above everything.
    #[cfg(feature = "workshop")]
    if browser.show_workshop {
        let area = ui::centered_rect(72, 80, frame.area());
        frame.render_widget(Cover, area);
        let rows = area.height.saturating_sub(2) as usize;
        crate::screens::workshop::view::draw(
            frame,
            area,
            &crate::screens::workshop::view_model::build(browser, rows),
        );
    }

    // Help overlay floats above everything.
    if browser.show_help {
        let area = ui::centered_rect(90, 84, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::help::view::draw(
            frame,
            area,
            &crate::screens::help::view_model::build(browser.help_scroll),
        );
    }

    // Steam Cloud overlay floats above everything.
    #[cfg(feature = "cloud")]
    if browser.show_cloud {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::cloud::view::draw(
            frame,
            area,
            &crate::screens::cloud::view_model::build(browser),
        );
    }

    // Launch-options overlay floats above everything.
    if browser.show_launch {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::launch::view::draw(
            frame,
            area,
            &crate::screens::launch::view_model::build(browser),
        );
    }

    // Account overlay floats above everything.
    if browser.show_account {
        let area = ui::centered_rect(50, 55, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::account::view::draw(
            frame,
            area,
            &crate::screens::account::view_model::build(browser),
        );
    }

    // Settings overlay floats above everything.
    if browser.show_config {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::settings::view::draw(
            frame,
            area,
            &crate::screens::settings::view_model::build(&browser.settings),
        );
    }

    // Wallet overlay floats above everything.
    #[cfg(feature = "inventory")]
    if browser.show_wallet {
        let area = ui::centered_rect(40, 30, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::wallet::view::draw(
            frame,
            area,
            &crate::screens::wallet::view_model::build(browser),
        );
    }

    // Per-game Actions menu (command palette) floats above the library.
    if browser.show_actions {
        let area = ui::centered_rect(60, 78, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::actions::view::draw(
            frame,
            area,
            &crate::screens::actions::view_model::build(browser),
        );
    }

    // Versions & pinning overlay floats above everything.
    #[cfg(feature = "versioning")]
    if browser.show_versions {
        let area = ui::centered_rect(72, 78, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::versions::view::draw(
            frame,
            area,
            &crate::screens::versions::view_model::build(browser),
        );
    }

    // Per-game settings overlay floats above everything.
    if browser.show_game_config {
        let area = ui::centered_rect(64, 55, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::game_config::view::draw(
            frame,
            area,
            &crate::screens::game_config::view_model::build(browser),
        );
    }

    // Collections overlay floats above everything.
    #[cfg(feature = "collections")]
    if browser.show_collections {
        let area = ui::centered_rect(58, 62, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::collections::view::draw(
            frame,
            area,
            &crate::screens::collections::view_model::build(browser),
        );
    }

    // Launch targets ("Play as…") overlay floats above everything.
    if browser.show_launch_targets {
        let area = ui::centered_rect(58, 40, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::launch_targets::view::draw(
            frame,
            area,
            &crate::screens::launch_targets::view_model::build(browser),
        );
    }

    // "Not installed — install now?" prompt floats above the library.
    #[cfg(feature = "install")]
    if browser.confirm_install
        && let Some(game) = browser.selected()
    {
        let area = ui::centered_rect(40, 20, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::confirm::view::draw(
            frame,
            area,
            &crate::screens::confirm::view_model::install(&game.get_name()),
        );
    }

    // Install-location picker floats above the library.
    #[cfg(feature = "install")]
    if browser.show_install_picker {
        let area = ui::centered_rect(64, 40, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::install_picker::view::draw(
            frame,
            area,
            &crate::screens::install_picker::view_model::build(browser),
        );
    }

    // Uninstall confirmation prompt floats above the library.
    #[cfg(feature = "install")]
    if browser.confirm_uninstall
        && let Some(game) = browser.selected()
    {
        let area = ui::centered_rect(40, 20, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::confirm::view::draw(
            frame,
            area,
            &crate::screens::confirm::view_model::uninstall(&game.get_name()),
        );
    }

    // DLC overlay floats above everything.
    if browser.show_dlc {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::dlc::view::draw(
            frame,
            area,
            &crate::screens::dlc::view_model::build(browser),
        );
    }

    // Branches overlay floats above everything.
    #[cfg(feature = "versioning")]
    if browser.show_branches {
        let area = ui::centered_rect(60, 60, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::branches::view::draw(
            frame,
            area,
            &crate::screens::branches::view_model::build(browser),
        );
    }

    #[cfg(feature = "install")]
    if let Some(view) = &browser.installs {
        let area = ui::centered_rect(80, 70, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::installs::view::draw(
            frame,
            area,
            &crate::screens::installs::view_model::build(view),
        );
    }

    // The Steam Store overlay, with the per-game one above it.
    #[cfg(feature = "store")]
    if let Some(view) = &browser.shop {
        let area = ui::centered_rect(80, 85, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::shop::view::draw(
            frame,
            area,
            &crate::screens::shop::view_model::build(view),
        );
    }

    // Store overlay floats above everything.
    #[cfg(feature = "store")]
    if let Some(view) = &browser.store {
        let area = ui::centered_rect(80, 85, frame.area());
        frame.render_widget(Cover, area);
        let width = crate::screens::store::view::draw(
            frame,
            area,
            &crate::screens::store::view_model::build(view),
        );
        view.body_width.set(width);
    }

    // Game info overlay.
    if let Some(view) = &browser.game_info {
        let area = ui::centered_rect(80, 85, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::game_info::view::draw(
            frame,
            area,
            &crate::screens::game_info::view_model::build(view),
        );
    }

    // Depots overlay floats above everything.
    if browser.show_depots {
        let area = ui::centered_rect(70, 80, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::depots::view::draw(
            frame,
            area,
            &crate::screens::depots::view_model::build(&browser.depots),
        );
    }

    // Move (relocate install) prompt floats above everything.
    #[cfg(feature = "install")]
    if browser.show_move {
        let area = ui::centered_rect(60, 25, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::relocate::view::draw(
            frame,
            area,
            &crate::screens::relocate::view_model::build(
                browser,
                crate::screens::relocate::Prompt::Move,
            ),
        );
    }

    // Relink (relink install) prompt floats above everything.
    #[cfg(feature = "install")]
    if browser.show_relink {
        let area = ui::centered_rect(60, 25, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::relocate::view::draw(
            frame,
            area,
            &crate::screens::relocate::view_model::build(
                browser,
                crate::screens::relocate::Prompt::Relink,
            ),
        );
    }

    // Import (register existing install) prompt floats above everything.
    #[cfg(feature = "install")]
    if browser.show_import {
        let area = ui::centered_rect(60, 25, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::relocate::view::draw(
            frame,
            area,
            &crate::screens::relocate::view_model::build(
                browser,
                crate::screens::relocate::Prompt::Import,
            ),
        );
    }

    // Proton runtimes overlay floats above everything.
    if browser.show_proton {
        let area = ui::centered_rect(60, 70, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::proton::view::draw(
            frame,
            area,
            &crate::screens::proton::view_model::build(browser),
        );

        // Destructive uninstall confirmation floats above the overlay.
        #[cfg(feature = "install")]
        if browser.confirm_proton_uninstall
            && let Some(p) = browser.selected_proton()
        {
            let question = crate::screens::confirm::view_model::uninstall(&p.name);
            let confirm_area = ui::centered_rect(40, 20, frame.area());
            frame.render_widget(Cover, confirm_area);
            crate::screens::confirm::view::draw(frame, confirm_area, &question);
        }
    }

    // Running-games overlay floats above everything.
    if browser.show_running {
        let area = ui::centered_rect(60, 60, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::running::view::draw(
            frame,
            area,
            &crate::screens::running::view_model::build(browser),
        );
    }

    // Add-friend (search/add) prompt floats above everything.
    #[cfg(feature = "social")]
    if browser.show_friend_add {
        let area = ui::centered_rect(60, 30, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::friend_add::view::draw(
            frame,
            area,
            &crate::screens::friend_add::view_model::build(browser),
        );
    }

    // User profile overlay floats above the friends panel.
    #[cfg(feature = "social")]
    if let Some(view) = &browser.user_profile {
        let area = ui::centered_rect(70, 75, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::user_profile::view::draw(
            frame,
            area,
            &crate::screens::user_profile::view_model::build(view),
        );
    }

    // Remove-friend confirmation prompt floats above the friends panel.
    #[cfg(feature = "social")]
    if browser.confirm_friend_remove
        && let Some(friend) = browser.selected_friend()
    {
        let area = ui::centered_rect(40, 20, frame.area());
        frame.render_widget(Cover, area);
        crate::screens::confirm::view::draw(
            frame,
            area,
            &crate::screens::confirm::view_model::remove_friend(&friend.display_name()),
        );
    }
}
