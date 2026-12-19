//! More mice on the shared CompX report-8 protocol (see `compx.rs`).
//!
//! Ported from the upstream BatteryHub (ferloom/Wireless-Device-Battery-Monitor, GPL-3.0,
//! `drivers/compx.rs` and `drivers/compx_extra.rs`), which in turn credits the Linux hid-pulsar
//! driver, HaloBattery, BrimDeck, MouseDock, OpenMouse and the original C++ BatteryHub.
//! Only the read-only power query `08 04 ... <checksum>` is sent. A receiver and the USB cable of
//! the same mouse share one key, so a charging mouse is listed once.
use crate::device::{DeviceKind, DeviceStatus, PollContext};

use super::compx;

const ASLEEP_SEC: u32 = 86400;

struct Product {
    vid: u16,
    pid: u16,
    name: &'static str,
    group: &'static str,
    cable: bool,
}

const fn p(vid: u16, pid: u16, name: &'static str, group: &'static str, cable: bool) -> Product {
    Product { vid, pid, name, group, cable }
}

const PRODUCTS: [Product; 109] = [
    p(0x3554, 0xFB0A, "Dark Project Novus", "darkproject-novus", false),
    p(0x3554, 0xF553, "Wireless mouse", "f553", false),
    p(0x3554, 0xF5BC, "Dark Project ME5 Pro", "darkproject-me5", false),
    p(0x3554, 0xF54F, "Wireless mouse", "m916", false),
    p(0x3554, 0xF54D, "Wireless mouse", "m916", true),
    p(0x3554, 0xF508, "Pulsar mouse", "pulsar1k", false),
    p(0x3554, 0xF509, "Pulsar mouse", "pulsar4k", false),
    p(0x3554, 0xF507, "Pulsar mouse", "pulsar-cable", true),
    p(0x3554, 0xF57C, "Kysona M600", "m600", false),
    p(0x3554, 0xF5D5, "Ardor Gaming Impact", "m600v2", false),
    p(0x3554, 0xF57D, "Kysona M600", "m600", true),
    p(0x3554, 0xF510, "LAMZU mouse", "lamzu4k", false),
    p(0x3554, 0xF50F, "LAMZU mouse", "lamzu4k", true),
    p(0x3554, 0xF527, "Zaopin mouse", "zaopin8k", false),
    p(0x3554, 0xF524, "Zaopin mouse", "zaopin1k", false),
    p(0x3554, 0xF526, "Zaopin mouse", "zaopin1k", true),
    p(0x373B, 0x10C9, "ATK mouse", "atk10c9", false),
    p(0x373B, 0x1278, "ATK mouse", "atk8k", false),
    p(0x373B, 0x1279, "ATK A9 Air+", "atk1279", false),
    p(0x3710, 0x5406, "Pulsar TenZ", "pulsar-xs1", false),
    p(0x3710, 0x5501, "Pulsar wireless mouse", "pulsar-link8k", false),
    p(0x3710, 0x3415, "Pulsar TenZ", "pulsar-xs1", true),
    p(0x3554, 0xFB44, "Attack Shark R11 Ultra", "r11ultra", false),
    p(0x3554, 0xFB43, "Attack Shark R11 Ultra", "r11ultra", true),
    p(0x3770, 0x0200, "Hitscan Hyperlight", "hitscan", false),
    p(0x3770, 0x0300, "Hitscan Hyperlight", "hitscan", false),
    p(0x3770, 0x0100, "Hitscan Hyperlight", "hitscan", true),
    p(0x3554, 0xF517, "Wireless mouse", "f517", false),
    p(0x3554, 0xF515, "EWEADN S9Ultra V2", "eweadn-s9ultra-v2-usb", true),
    p(0x3554, 0xF54B, "GravaStar Mercury X", "mercuryx-f54b", false),
    p(0x373B, 0x1286, "ATK X1 Ultimate", "atk1286", false),
    p(0x373B, 0x104D, "VXE MAD R", "madr", false),
    p(0x373B, 0x1040, "VXE MAD R", "madr", false),
    p(0x373B, 0x103F, "VXE MAD R", "madr", true),
    p(0x3554, 0xF53E, "Dark Project Nexus", "f53e", false),
    p(0x3554, 0xF539, "ARDOR GAMING Alpha", "f539", false),
    p(0x3554, 0xF567, "AJAZZ AJ199 4K", "f567", false),
    p(0x3554, 0xFB16, "Lofree Hypace", "lofree-hypace", false),
    p(0x3554, 0xFB14, "Lofree Hypace", "lofree-hypace", true),
    p(0x3554, 0xF55D, "Redragon mouse", "f55d", false),
    p(0x3554, 0xFB3F, "IO Aurora Pro", "fb3f", false),
    p(0x3554, 0xFB50, "VGN DragonFly F1 SE", "fb50", false),
    p(0x3554, 0xFB5C, "Kreo Anzu", "fb5c", false),
    p(0x3554, 0xF503, "VGN / ATK Dragonfly F1", "f503", false),
    p(0x3554, 0xF5E4, "Monka mouse", "f5e4", false),
    p(0x379A, 0x3328, "HATOR Quasar 3 PRO", "quasar3pro", false),
    p(0x3554, 0xFB40, "IO Aurora Pro", "fb40", false),
    p(0x3554, 0xFB2A, "Akko mouse", "fb2a", false),
    p(0x379A, 0x0CEC, "HATOR Quasar 3 Ultra", "quasar3ultra", false),
    p(0x379A, 0x3319, "HATOR Quasar 3 Ultima", "quasar3ultima", false),
    p(0x373B, 0x11F4, "ATK Dragonfly A9 NB Ultra", "atk11f4", false),
    p(0x373B, 0x101A, "ATK mouse", "atk101a", false),
    p(0x3554, 0xFB23, "DELUX mouse", "fb23", false),
    p(0x379A, 0x3901, "HATOR Pulsar 3 Ultra", "pulsar3ultra", false),
    p(0x379A, 0x3904, "HATOR Pulsar 3 PRO", "pulsar3pro", false),
    p(0x379A, 0x0CF0, "HATOR Quasar 3WL", "quasar3wl", false),
    p(0x260D, 0x1156, "DAREU CM610 MAX", "cm610max", false),
    p(0x260D, 0x1115, "DAREU A950 PRO", "a950pro", false),
    p(0x260D, 0x1261, "DAREU AE6 V2", "ae6v2", false),
    p(0x3554, 0xF5AC, "MpandaMouse 4K", "f5ac", false),
    p(0x3554, 0xF53C, "Wireless mouse", "f53c", false),
    p(0x3554, 0xF514, "AJAZZ AJ179 V2", "f514", false),
    p(0x260D, 0x1114, "Zenith Pro", "zenith", false),
    p(0x260D, 0x1143, "Zenith Pro", "zenith", true),
    p(0x3299, 0x00A7, "ENDORFY LIV Plus Wireless", "liv-plus", false),
    p(0x1B1C, 0x2B2A, "Corsair Sabre V2 Pro", "corsair-sabre-v2pro", false),
    p(0x1B1C, 0x2B34, "Corsair Sabre V2 Pro MG", "corsair-sabre-v2pro-mg", false),
    p(0x373B, 0x1272, "ATK mouse", "atk1272", false),
    p(0x260D, 0x1196, "DAREU A950 Wing", "a950wing", true),
    p(0x260D, 0x1154, "DAREU A950 Wing", "a950wing", false),
    p(0x046A, 0x0330, "CHERRY XTRFY mouse", "cherry-xtrfy", false),
    p(0x3554, 0xF50B, "VGN mouse", "vgn-f50b", false),
    p(0x3554, 0xFB3E, "VGN Y2 Ultra", "vgn-fb3e", false),
    p(0x3554, 0xFB49, "VGN mouse", "vgn-fb49", false),
    p(0x3554, 0xFB4A, "VGN UFO Pro", "vgn-fb4a", false),
    p(0x3554, 0xFB4B, "VGN UFO Ultra", "vgn-fb4b", false),
    p(0x3554, 0xFB52, "VGN Y2 Master", "vgn-fb52", false),
    p(0x3554, 0xFB54, "VGN Y2 Pro Max", "vgn-fb54", false),
    p(0x3554, 0xFB56, "VGN F2 Master", "vgn-fb56", false),
    p(0x3554, 0xFB58, "VGN mouse", "vgn-fb58", false),
    p(0x391D, 0x102D, "VGN Dragonfly F2 MasterGT", "vgn-102d", false),
    p(0x391D, 0x1039, "VGN Dragonfly 3 MINI SE+", "vgn-1039", false),
    p(0x391D, 0x1A05, "VGN mouse", "vgn-1a05", false),
    p(0x391D, 0x1A1A, "VGN Dragonfly 3 MasterGT", "vgn-1a1a", false),
    p(0x391D, 0x1A2F, "VGN Dragonfly Y2 V2 MasterGT", "vgn-1a2f", false),
    p(0x391D, 0x1A30, "VGN Dragonfly F2 Turbo", "vgn-1a30", false),
    p(0x391D, 0x1A31, "VGN Dragonfly F2 Turbo+", "vgn-1a31", false),
    p(0x391D, 0x1A32, "VGN Dragonfly F1 V2 SE+", "vgn-1a32", false),
    p(0x3662, 0x2012, "PWNage Symm 3", "pwnage-symm3", false),
    p(0x3710, 0x5504, "Pulsar wireless mouse", "pulsar-5504", false),
    p(0x3738, 0x00B0, "ENDORFY LIV Wireless", "liv", false),
    p(0x379A, 0x3308, "HATOR Quasar 3UL", "quasar3ul", false),
    p(0x3554, 0xF520, "Teevo Terra Pro", "f520", false),
    p(0x3554, 0xF548, "GravaStar Mercury M1 Pro", "f548", false),
    p(0x379A, 0x3608, "Stellar wireless mouse", "stellar", false),
    p(0x3554, 0xF5F7, "Scyrox V6 / V8", "scyrox:v6v8", false),
    p(0x3554, 0xF5F6, "Scyrox V6 / V8", "scyrox:v6v8", true),
    p(0x373B, 0x101B, "ATK 8K mouse", "compx:373b:101b", false),
    p(0x373B, 0x111A, "ATK 8K mouse", "compx:373b:111a", false),
    p(0x373B, 0x11D9, "ATK 8K mouse", "compx:373b:11d9", false),
    p(0x373B, 0x11B6, "ATK A9 Ultimate", "compx:373b:11d9", true),
    p(0x3554, 0xF575, "Gravastar Mercury X", "compx:3554:f575", false),
    p(0x3554, 0xF50D, "LAMZU mouse", "compx:3554:f50d", false),
    p(0x3554, 0xFB5A, "Red Square Kiro", "compx:3554:fb5a", false),
    p(0x3554, 0xF5C4, "Ardor Gaming Phantom Pro", "compx:3554:f5c4", false),
    p(0x3554, 0xF52D, "Ardor Gaming Phantom Pro V2", "compx:3554:f52d", false),
    p(0x373B, 0x11FE, "ATK 8K mouse", "compx:373b:11fe", false),
    p(0x3554, 0xF5CC, "Force One Phantom PRO", "compx:3554:f5cc", false),
    p(0x3554, 0xF5CA, "Force One Phantom PRO", "compx:3554:f5cc", true),
];

fn exact_control(c: &crate::hid::HidColl) -> bool {
    compx::is_control(c) && c.in_len() == compx::PAYLOAD_LEN as u16 && c.out_len() == compx::PAYLOAD_LEN as u16
}

fn status(p: &Product, reading: compx::Reading) -> DeviceStatus {
    DeviceStatus {
        key: format!("compx:{}", p.group),
        name: p.name.into(),
        via: if p.cable { "USB cable".into() } else { "2.4 GHz receiver".into() },
        kind: DeviceKind::Mouse,
        percent: reading.level as i32,
        charging: reading.charging(),
        full: reading.power == 2,
        millivolts: reading.millivolts as i32,
        grace_sec: ASLEEP_SEC,
        hw: Some((p.vid, p.pid)),
        ..Default::default()
    }
}

pub fn poll(ctx: &mut PollContext) {
    let mut done_groups: Vec<&'static str> = Vec::new();
    // Cables first: a cable answers while charging, when its receiver has gone quiet.
    for cable in [true, false] {
        for p in PRODUCTS.iter().filter(|p| p.cable == cable) {
            if done_groups.contains(&p.group) || ctx.is_claimed(p.vid, p.pid) {
                continue;
            }
            if ctx.out.iter().any(|o| o.key == format!("compx:{}", p.group)) {
                done_groups.push(p.group);
                ctx.claim(p.vid, p.pid);
                continue;
            }
            let colls = ctx.find(p.vid, p.pid, exact_control);
            if colls.is_empty() {
                continue;
            }
            if let Some(reading) = colls.iter().find_map(compx::read) {
                done_groups.push(p.group);
                for other in PRODUCTS.iter().filter(|o| o.group == p.group) {
                    ctx.claim(other.vid, other.pid);
                }
                ctx.add(status(p, reading), p.vid, p.pid);
            } else {
                // Present but asleep: keep the previous reading greyed and the generic fallback out.
                ctx.claim(p.vid, p.pid);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cable_and_receiver_share_a_key() {
        let rx = PRODUCTS.iter().find(|p| p.pid == 0xF5F7).unwrap();
        let cable = PRODUCTS.iter().find(|p| p.pid == 0xF5F6).unwrap();
        assert_eq!(rx.group, cable.group);
        assert!(cable.cable && !rx.cable);
    }

    #[test]
    fn ardor_impact_is_listed() {
        let p = PRODUCTS.iter().find(|p| (p.vid, p.pid) == (0x3554, 0xF5D5)).unwrap();
        assert_eq!(p.name, "Ardor Gaming Impact");
        let r = compx::Reading { level: 77, power: 0, millivolts: 3900 };
        let s = status(p, r);
        assert_eq!(s.percent, 77);
        assert_eq!(s.kind, DeviceKind::Mouse);
    }
}
