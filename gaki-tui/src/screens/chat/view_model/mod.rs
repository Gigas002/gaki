//! What the chat panel says: the title (the partner and the keys), the messages in
//! order with who sent each, the hint when there are none, and the text being typed.

use crate::app::browser::Browser;

#[cfg(test)]
mod tests;

/// The chat panel as plain values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatVm {
    /// `Chat — <partner> ([Esc] close · [Enter] send)`.
    pub title: String,
    /// The partner's name, which labels their messages.
    pub partner: String,
    /// The conversation, oldest first.
    pub messages: Vec<Message>,
    /// What the panel says when there are no messages.
    pub empty: Option<String>,
    /// The message being typed.
    pub input: String,
}

/// One message of the conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Sent by the logged-in user.
    pub from_self: bool,
    /// Its text.
    pub body: String,
}

/// The open conversation.
pub fn build(browser: &Browser) -> ChatVm {
    ChatVm {
        title: format!(
            "Chat — {} ([Esc] close · [Enter] send)",
            browser.chat_partner
        ),
        partner: browser.chat_partner.clone(),
        messages: browser
            .chat_messages
            .iter()
            .map(|m| Message {
                from_self: m.from_self,
                body: m.message.clone(),
            })
            .collect(),
        empty: browser
            .chat_messages
            .is_empty()
            .then(|| "No messages yet. Say hi!".to_string()),
        input: browser.chat_input.clone(),
    }
}
