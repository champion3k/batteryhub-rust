//! Native Windows toasts (Windows 10/11 Action Center).
//!
//! The app is unpackaged, so a toast needs a registered AppUserModelID. We register a private
//! per-user AUMID under HKCU and create the notifier with that id; when anything fails the caller
//! keeps the old notification-area balloon, so a notification is never lost.
use windows::core::HSTRING;
use windows::Data::Xml::Dom::XmlDocument;
use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

const AUMID: &str = "BatteryHub.Taskbar";
const AUMID_KEY: &str = "Software\\Classes\\AppUserModelId\\BatteryHub.Taskbar";

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

fn ensure_app_id() {
    if crate::util::reg_get_string(AUMID_KEY, "DisplayName").is_none() {
        crate::util::reg_set_string(AUMID_KEY, "DisplayName", "BatteryHub");
    }
    if let Ok(exe) = std::env::current_exe() {
        crate::util::reg_set_string(AUMID_KEY, "IconUri", &exe.to_string_lossy());
    }
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(AUMID));
    }
}

/// Shows a native toast; `false` means the caller should fall back to the tray balloon.
pub fn show(title: &str, body: &str, warning: bool) -> bool {
    ensure_app_id();
    let text = body.chars().take(900).collect::<String>();
    let duration = if warning { "long" } else { "short" };
    let xml = format!(
        r#"<toast duration="{duration}"><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual></toast>"#,
        xml_escape(title),
        xml_escape(&text)
    );
    let result = (|| -> windows::core::Result<()> {
        let doc = XmlDocument::new()?;
        doc.LoadXml(&HSTRING::from(xml))?;
        let toast = ToastNotification::CreateToastNotification(&doc)?;
        let notifier = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))?;
        notifier.Show(&toast)
    })();
    result.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup() {
        assert_eq!(xml_escape("A & B < C"), "A &amp; B &lt; C");
        assert_eq!(xml_escape("\"x\""), "&quot;x&quot;");
    }
}
