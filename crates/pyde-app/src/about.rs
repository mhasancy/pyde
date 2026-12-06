//! What Help > About says: the app, its author and its licence, as PyDE 0.3.3
//! showed them. This is the only place the author's details live.

/// The app's name.
pub const NAME: &str = "PyDE";
/// One line on what PyDE is for.
pub const TAGLINE: &str = "A calm place to learn Python.";
/// The licence PyDE is released under.
pub const LICENSE: &str = "MIT";
/// The year in the copyright line.
pub const COPYRIGHT_YEAR: u32 = 2026;

/// The author's name, and where to reach them.
pub const AUTHOR: &str = "Mahadi Hasan";
pub const WEBSITE: &str = "https://mahadi.net/";
pub const EMAIL: &str = "mhasancy@gmail.com";
pub const LINKEDIN: &str = "https://www.linkedin.com/in/mahadi-h/";
/// Digits only, with the country code, as `wa.me` wants it.
pub const WHATSAPP: &str = "8801621737078";

/// The LinkedIn mark, which no icon set in the app carries.
pub const LINKEDIN_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><path d="M20.45 20.45h-3.56v-5.57c0-1.33-.03-3.04-1.85-3.04-1.86 0-2.14 1.45-2.14 2.94v5.67H9.35V9h3.41v1.56h.05c.48-.9 1.64-1.85 3.37-1.85 3.6 0 4.27 2.37 4.27 5.46v6.28ZM5.34 7.43a2.06 2.06 0 1 1 0-4.12 2.06 2.06 0 0 1 0 4.12ZM7.12 20.45H3.56V9h3.56v11.45ZM22.22 0H1.77C.79 0 0 .77 0 1.73v20.54C0 23.23.79 24 1.77 24h20.45c.98 0 1.78-.77 1.78-1.73V1.73C24 .77 23.2 0 22.22 0Z"/></svg>"#;

/// The app's version, as the program file carries it.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// The WhatsApp number as people write it.
pub fn whatsapp_number() -> String {
    format!("+{WHATSAPP}")
}

/// The link that opens a WhatsApp chat.
pub fn whatsapp_link() -> String {
    format!("https://wa.me/{WHATSAPP}")
}

/// The link that writes an email.
pub fn email_link() -> String {
    format!("mailto:{EMAIL}")
}

/// "© 2026 Mahadi Hasan".
pub fn copyright() -> String {
    format!("\u{a9} {COPYRIGHT_YEAR} {AUTHOR}")
}

/// The line about the Python PyDE runs programs with.
pub fn python_line(version: Option<&str>) -> String {
    match version {
        Some(version) => format!("Python {version}"),
        None => format!(
            "Python not found yet. Choose one in {}.",
            crate::platform::settings_title()
        ),
    }
}

/// The system's name, as people know it.
fn system() -> String {
    let name = match std::env::consts::OS {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    };
    format!("{name} ({})", std::env::consts::ARCH)
}

/// What a bug report needs, ready to paste: PyDE's version, the system and
/// the Python in use.
pub fn details(python: Option<&str>) -> String {
    format!(
        "{NAME} {}\n{}\n{}",
        version(),
        system(),
        python_line(python)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_details_name_the_version_and_the_python() {
        let details = details(Some("3.12.4"));
        assert!(details.starts_with(&format!("PyDE {}", version())));
        assert!(details.contains("Python 3.12.4"));
        assert_eq!(details.lines().count(), 3);
    }

    #[test]
    fn a_missing_python_gets_a_plain_sentence() {
        let settings = crate::platform::settings_title();
        assert_eq!(
            python_line(None),
            format!("Python not found yet. Choose one in {settings}.")
        );
        assert!(details(None).ends_with(&format!("Choose one in {settings}.")));
    }

    #[test]
    fn the_contacts_open_the_right_places() {
        assert_eq!(whatsapp_link(), "https://wa.me/8801621737078");
        assert_eq!(whatsapp_number(), "+8801621737078");
        assert_eq!(email_link(), "mailto:mhasancy@gmail.com");
        assert!(copyright().contains("2026 Mahadi Hasan"));
    }
}
