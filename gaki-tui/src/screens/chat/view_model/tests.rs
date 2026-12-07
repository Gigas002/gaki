use super::*;

#[test]
fn an_empty_conversation_says_hi() {
    let mut browser = Browser::new(Vec::new());
    browser.chat_partner = "Ada".into();
    browser.chat_input = "he".into();
    let vm = build(&browser);
    assert_eq!(vm.title, "Chat — Ada ([Esc] close · [Enter] send)");
    assert_eq!(vm.empty.as_deref(), Some("No messages yet. Say hi!"));
    assert!(vm.messages.is_empty());
    assert_eq!(vm.input, "he");
}
