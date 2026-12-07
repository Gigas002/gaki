//! What the yes/no prompts ask.

#[cfg(test)]
mod tests;

#[cfg(feature = "install")]
/// The question before installing `game`.
pub fn install(game: &str) -> String {
    format!("{game} is not installed. Install now?")
}

#[cfg(feature = "install")]
/// The question before uninstalling `name` (a game or a Proton runtime).
pub fn uninstall(name: &str) -> String {
    format!("Uninstall {name}?")
}

/// The question before removing the friend `name`.
#[cfg(feature = "social")]
pub fn remove_friend(name: &str) -> String {
    format!("Remove {name}?")
}
