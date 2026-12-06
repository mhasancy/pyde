//! What Help > About says: what the app is, its version, the Python it uses,
//! how to write to the author, and its licence. This is the only place the
//! author's details live.

/// The app's name.
pub const NAME: &str = "PyDE";
/// One line on what PyDE is.
pub const TAGLINE: &str = "Python IDE for beginners";
/// The licence PyDE is released under.
pub const LICENSE: &str = "MIT";
/// The year in the copyright line.
pub const COPYRIGHT_YEAR: u32 = 2026;

/// The author's name, and the one way About gives to reach them.
pub const AUTHOR: &str = "Mahadi Hasan";
pub const EMAIL: &str = "mhasancy@gmail.com";

/// The app's version, as the program file carries it.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// The day this version was released, written the way the release notes write it.
pub const RELEASE_DATE: &str = "December 6, 2026";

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
pub fn system() -> String {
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
    fn the_release_date_is_a_plain_date() {
        let (month_day, year) = RELEASE_DATE.split_once(", ").unwrap();
        assert!(year.parse::<u32>().is_ok());
        assert!(month_day.split(' ').count() == 2);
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
    fn about_gives_email_as_the_only_contact() {
        assert_eq!(TAGLINE, "Python IDE for beginners");
        assert_eq!(email_link(), "mailto:mhasancy@gmail.com");
        assert!(copyright().contains("2026 Mahadi Hasan"));
    }
}
