//! The collections overlay: the account's collections with their sizes; keys add or
//! remove the highlighted game, create, rename or delete a collection (with a prompt
//! for the name and a yes/no for deleting), and pull, push or sync with Steam.
//!
//! ```text
//! ╭Collections─────────────────────────────────╮
//! │▶ Favorites  0 games                        │
//! │  Puzzle  0 games                           │
//! │                                            │
//! │2 collections                               │
//! │                                            │
//! ╰────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};

impl Browser {
    /// Fetch the account's collections and open the overlay for `app_id` (the
    /// game that add/remove will act on).
    pub fn open_collections(&mut self, app_id: i32) {
        self.collections = steam::collections_list().unwrap_or_default();
        // The overlay may have changed the favourites or hidden games.
        crate::app::marks::reload();
        self.collections_app_id = app_id;
        self.collections_index = 0;
        self.collections_status.clear();
        self.collections_input = None;
        self.collections_renaming = None;
        self.collections_delete = None;
        self.show_collections = true;
    }

    /// Close the Collections overlay.
    pub fn close_collections(&mut self) {
        self.show_collections = false;
        self.collections.clear();
        self.collections_index = 0;
        self.collections_input = None;
        self.collections_renaming = None;
        self.collections_delete = None;
    }

    /// The highlighted collection.
    pub fn selected_collection(&self) -> Option<&steam::Collection> {
        self.collections.get(self.collections_index)
    }

    /// Highlight the next collection, wrapping around.
    pub fn collections_next(&mut self) {
        if self.collections.is_empty() {
            self.collections_index = 0;
            return;
        }
        self.collections_index = (self.collections_index + 1) % self.collections.len();
    }

    /// Highlight the previous collection, wrapping around.
    pub fn collections_previous(&mut self) {
        if self.collections.is_empty() {
            self.collections_index = 0;
            return;
        }
        self.collections_index = if self.collections_index == 0 {
            self.collections.len() - 1
        } else {
            self.collections_index - 1
        };
    }

    fn refresh_collections(&mut self) {
        self.collections = steam::collections_list().unwrap_or_default();
        // The overlay may have changed the favourites or hidden games.
        crate::app::marks::reload();
        if self.collections_index >= self.collections.len() {
            self.collections_index = self.collections.len().saturating_sub(1);
        }
    }

    /// Add the game to the highlighted collection.
    pub fn add_game_to_selected_collection(&mut self) {
        let app = self.collections_app_id;
        let Some(name) = self.selected_collection().map(|c| c.name.clone()) else {
            return;
        };
        self.collections_status = match steam::collection_add(&name, &[app]) {
            Ok(()) => format!("Added to \"{name}\"."),
            Err(e) => format!("Failed: {e}"),
        };
        self.refresh_collections();
    }

    /// Remove the game from the highlighted collection.
    pub fn remove_game_from_selected_collection(&mut self) {
        let app = self.collections_app_id;
        let Some(name) = self.selected_collection().map(|c| c.name.clone()) else {
            return;
        };
        self.collections_status = match steam::collection_remove(&name, &[app]) {
            Ok(()) => format!("Removed from \"{name}\"."),
            Err(e) => format!("Failed: {e}"),
        };
        self.refresh_collections();
    }

    /// Ask to delete the highlighted collection (`x`).
    pub fn begin_collection_delete(&mut self) {
        self.collections_delete = self.selected_collection().map(|c| c.name.clone());
    }

    /// Answer the delete confirm: `yes` deletes it (its games stay).
    pub fn answer_collection_delete(&mut self, yes: bool) {
        let Some(name) = self.collections_delete.take() else {
            return;
        };
        if !yes {
            return;
        }
        self.collections_status = match steam::collection_delete(&name) {
            Ok(()) => format!("Deleted \"{name}\"."),
            Err(e) => format!("Failed: {e}"),
        };
        self.refresh_collections();
    }

    /// Pull the collections from Steam Cloud.
    pub fn collections_pull(&mut self) {
        self.collections_status = match steam::collections_pull() {
            Ok(()) => "Pulled collections from Steam Cloud.".to_string(),
            Err(e) => format!("Failed: {e}"),
        };
        self.refresh_collections();
    }

    /// Push the collections to Steam Cloud.
    pub fn collections_push(&mut self) {
        self.collections_status = match steam::collection_push() {
            Ok(()) => "Pushed collections to Steam Cloud.".to_string(),
            Err(e) => format!("Failed: {e}"),
        };
    }

    /// Sync the collections with Steam Cloud.
    pub fn collections_sync(&mut self) {
        self.collections_status = match steam::collection_sync() {
            Ok(()) => "Synced collections with Steam Cloud.".to_string(),
            Err(e) => format!("Failed: {e}"),
        };
        self.refresh_collections();
    }

    /// Start the inline "new collection" prompt.
    pub fn begin_collection_create(&mut self) {
        self.collections_renaming = None;
        self.collections_input = Some(String::new());
    }

    /// Start renaming the highlighted collection (`e`), the prompt
    /// prefilled with its name.
    pub fn begin_collection_rename(&mut self) {
        let Some(name) = self.selected_collection().map(|c| c.name.clone()) else {
            return;
        };
        self.collections_input = Some(name.clone());
        self.collections_renaming = Some(name);
    }

    /// Type `c` into the prompt.
    pub fn collections_input_push(&mut self, c: char) {
        if let Some(s) = self.collections_input.as_mut() {
            s.push(c);
        }
    }

    /// Delete the prompt's last character.
    pub fn collections_input_pop(&mut self) {
        if let Some(s) = self.collections_input.as_mut() {
            s.pop();
        }
    }

    /// Cancel the create or rename prompt.
    pub fn cancel_collection_input(&mut self) {
        self.collections_input = None;
        self.collections_renaming = None;
    }

    /// Enter in the prompt: create the collection, or rename the one being
    /// renamed. An empty name is refused and keeps the prompt open; an
    /// unchanged one just closes it.
    pub fn commit_collection_input(&mut self) {
        let Some(text) = &self.collections_input else {
            return;
        };
        let name = text.trim().to_string();
        if name.is_empty() {
            self.collections_status = "The name can't be empty.".to_string();
            return;
        }
        self.collections_input = None;
        let renaming = self.collections_renaming.take();
        self.collections_status = match renaming {
            Some(old) if old == name => String::new(),
            Some(old) => match steam::collection_rename(&old, &name) {
                Ok(()) => format!("Renamed \"{old}\" to \"{name}\"."),
                Err(e) => format!("Failed: {e}"),
            },
            None => match steam::collection_create(&name) {
                Ok(()) => format!("Created \"{name}\"."),
                Err(e) => format!("Failed: {e}"),
            },
        };
        self.refresh_collections();
        if let Some(i) = self.collections.iter().position(|c| c.name == name) {
            self.collections_index = i;
        }
    }
}

/// Keys in the collections overlay: the name prompt and the delete question take
/// their own keys; otherwise the collection actions, move, close.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Collections overlay. In the create/rename prompt, keys edit
    // the name; the delete confirm takes y/n.
    if browser.collections_delete.is_some() {
        browser.answer_collection_delete(matches!(input, KeyCode::Char('y' | 'Y')));
    } else if browser.collections_input.is_some() {
        match input {
            KeyCode::Esc => browser.cancel_collection_input(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.commit_collection_input(),
            KeyCode::Backspace => browser.collections_input_pop(),
            KeyCode::Char(c) => browser.collections_input_push(c),
            _ => {}
        }
    } else if input == KeyCode::Esc {
        browser.close_collections();
    } else {
        use crate::keymap::CollectionsAction as C;
        match own::<C>(key, None) {
            Some(C::Add) => browser.add_game_to_selected_collection(),
            Some(C::Remove) => browser.remove_game_from_selected_collection(),
            Some(C::New) => browser.begin_collection_create(),
            Some(C::Rename) => browser.begin_collection_rename(),
            Some(C::Delete) => browser.begin_collection_delete(),
            Some(C::Pull) => browser.collections_pull(),
            Some(C::Push) => browser.collections_push(),
            Some(C::Sync) => browser.collections_sync(),
            None => match common(key) {
                Some(O::Close) => browser.close_collections(),
                Some(O::Down) => browser.collections_next(),
                Some(O::Up) => browser.collections_previous(),
                _ => {}
            },
        }
    }
}
