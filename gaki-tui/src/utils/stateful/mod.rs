//! What the library list needs of an entry.

/// A library entry as the list shows and filters it.
pub trait Named {
    /// The name the search matches and the list shows.
    fn get_name(&self) -> String;
    /// Whether the list shows it at all.
    fn is_valid(&self) -> bool;
}
