//! One-shot JSON output for scripts, based on the CLI in
//! ferloom/Wireless-Device-Battery-Monitor (64b34d0, GPL-3.0).

use std::fmt::Write as _;
use std::io::{self, Write};

use batteryhub::{DeviceKind, DeviceStatus};

fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ch if ch < ' ' => write!(out, "\\u{:04x}", ch as u32).unwrap(),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn kind(k: DeviceKind) -> &'static str {
    match k {
        DeviceKind::Mouse => "mouse",
        DeviceKind::Headset => "headset",
        DeviceKind::Keyboard => "keyboard",
        DeviceKind::Gamepad => "gamepad",
        DeviceKind::Phone => "phone",
        DeviceKind::Microphone => "microphone",
        DeviceKind::Other => "other",
    }
}

fn to_json(devices: &[DeviceStatus]) -> String {
    let mut out = String::from("[");
    for (i, device) in devices.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write!(
            out,
            concat!(
                "{{\"key\":{},\"name\":{},\"via\":{},\"kind\":\"{}\",",
                "\"percent\":{},\"level\":{},\"detail\":{},\"charging\":{},",
                "\"full\":{},\"asleep\":{},\"connected\":{},\"millivolts\":{},",
                "\"graceSec\":{},\"measuredAt\":null}}"
            ),
            quote(&device.key),
            quote(&device.name),
            quote(&device.via),
            kind(device.kind),
            device.percent,
            quote(&device.level_text),
            quote(&device.detail),
            device.charging,
            device.is_full(),
            device.asleep,
            device.connected,
            device.millivolts,
            device.grace_sec,
        )
        .unwrap();
    }
    out.push_str("]\n");
    out
}

fn main() -> io::Result<()> {
    let devices = batteryhub::poll_all_devices();
    io::stdout().lock().write_all(to_json(&devices).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_json_controls_and_keeps_unicode() {
        assert_eq!(quote("a\"\\\n\u{0} мышь"), "\"a\\\"\\\\\\u000a\\u0000 мышь\"");
    }

    #[test]
    fn unknown_and_empty_reports_are_explicit() {
        assert_eq!(to_json(&[]), "[]\n");
        let report = to_json(&[DeviceStatus { charging: true, ..Default::default() }]);
        assert!(report.contains("\"percent\":-1,\"level\":\"\""));
        assert!(report.contains("\"charging\":true"));
        assert!(report.contains("\"measuredAt\":null"));
    }
}
