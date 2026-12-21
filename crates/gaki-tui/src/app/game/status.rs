//! What a game is doing: installed, downloading, running, ...

/// A game's state, as the list and the detail pane show it.
#[derive(PartialEq, Debug, Clone)]
pub struct GameStatus {
    /// The state's text (`installed`, `uninstalled`, ...).
    pub state: String,
    /// Where the game is installed.
    pub installdir: String,
    /// Its size on disk, in bytes.
    pub size: f64,
}

impl GameStatus {
    /// The state `data`, keeping `maybe_status`'s directory and size.
    pub fn msg(maybe_status: &Option<GameStatus>, data: &str) -> GameStatus {
        match maybe_status {
            Some(status) => GameStatus {
                state: data.to_string(),
                installdir: status.installdir.clone(),
                size: status.size,
            },
            None => GameStatus {
                state: data.to_string(),
                installdir: "".to_string(),
                size: 0.,
            },
        }
    }
}
