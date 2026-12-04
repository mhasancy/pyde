//! Help > Send Feedback: the message and the links that open it in the
//! learner's own email app or WhatsApp. Nothing is sent by PyDE itself, and
//! no account is needed.

/// Where feedback goes, as `main` has it.
const EMAIL: &str = "mhasancy@gmail.com";
/// Digits only, with the country code.
const WHATSAPP: &str = "8801621737078";

/// What the learner wrote, with the version added so a report can be traced.
pub fn message(text: &str, version: &str) -> String {
    format!("{}\n\n---\nPyDE {version}", text.trim())
}

pub fn email_link(message: &str) -> String {
    format!(
        "mailto:{EMAIL}?subject={}&body={}",
        encode("PyDE feedback"),
        encode(message)
    )
}

pub fn whatsapp_link(message: &str) -> String {
    format!("https://wa.me/{WHATSAPP}?text={}", encode(message))
}

/// Percent-encodes everything but letters, digits and `-_.~`, so no part of
/// the message can end the link or add to it.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_added_to_what_was_written() {
        assert_eq!(
            message("  It broke.  ", "1.2"),
            "It broke.\n\n---\nPyDE 1.2"
        );
    }

    #[test]
    fn the_message_cannot_change_the_link() {
        let link = email_link("a&cc=x@y.z #é");
        assert!(link.ends_with("&body=a%26cc%3Dx%40y.z%20%23%C3%A9"));
        assert_eq!(link.matches('&').count(), 1);
        assert!(whatsapp_link("a b").ends_with("?text=a%20b"));
    }
}
