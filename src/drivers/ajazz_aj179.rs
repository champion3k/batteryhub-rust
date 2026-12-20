//! AJAZZ AJ179 / AJ139 Pro dual-mode mice: the 2.4 GHz receiver `249A:5C2F` and the
//! documented USB-cable IDs `248A:5C2E`, `248A:5D2E` and `248A:5E2E`.
//!
//! Protocol from HaloBattery (MIT, `providers/ajazz.py`, captures of AJAZZ's driver on an AJ179 V2
//! MAX), aj179-linux and BrimDeck: interface 2's `0001:0000` collection (33-byte reports, report
//! ID 0 first), plus the same channel declared as `FF01:0010` on MEETION receivers:
//!
//!   request  10 00 ...                                  (report ID 0 + 32-byte frame)
//!   reply    10 ST .. .. MM MM MM MM .. .. .. .. CH LL LK .. SS
//!            ST  0 ok, 2 mouse away         MM  model code, e.g. "M139" / "N625"
//!            CH  1 charging, 2 full         LL  level 0..100
//!            LK  mouse linked               SS  sum of bytes 4..30 at byte 31
//!
//! Only this read-only query is sent. The receiver answers for a mouse that is away with its
//! last level, so the link byte (and state 2) decides whether the reading is current.
use crate::device::{DeviceKind, DeviceStatus, PollContext};
use crate::hid::{self, HidColl, HidDev};
use crate::util::hex4;

const WIRELESS_VID: u16 = 0x249A;
const WIRELESS_PID: u16 = 0x5C2F;
const WIRED_VID: u16 = 0x248A;
const WIRED_PIDS: [u16; 3] = [0x5C2E, 0x5D2E, 0x5E2E];
const CMD_INFO: u8 = 0x10;
const LEN: usize = 32;
const REPORT_LEN: usize = LEN + 1;
const REPLY_MS: u64 = 500;

/// Report ID 0 first; the checksum of an empty payload is 0.
pub fn request() -> [u8; REPORT_LEN] {
    let mut r = [0u8; REPORT_LEN];
    r[1] = CMD_INFO;
    r
}

#[derive(Debug, PartialEq, Eq)]
pub enum Info {
    /// Level, charging, full.
    Battery(i32, bool, bool),
    Away,
}

/// Parses a reply. A leading report ID 0 is tolerated; the frame starts with `0x10`.
pub fn parse(raw: &[u8]) -> Option<Info> {
    let r = if raw.len() == REPORT_LEN && raw[0] == 0 { &raw[1..] } else { raw };
    if r.len() < LEN || r[0] != CMD_INFO {
        return None;
    }
    match r[1] {
        2 => Some(Info::Away),
        // r[3] is the data length: 0 in our own request read back.
        0 if r[3] != 0 && r[4..LEN - 1].iter().fold(0u8, |a, &b| a.wrapping_add(b)) == r[LEN - 1] => {
            if r[14] == 0 {
                Some(Info::Away)
            } else {
                (r[13] <= 100).then(|| Info::Battery(r[13] as i32, r[12] == 1, r[12] == 2))
            }
        }
        _ => None,
    }
}

/// Model code at bytes 4..8 of a valid info reply.
fn model_code(r: &[u8]) -> Option<[u8; 4]> {
    let r = if r.len() == REPORT_LEN && r[0] == 0 { &r[1..] } else { r };
    if r.len() < LEN || r[0] != CMD_INFO || r[1] != 0 || r[3] == 0 {
        return None;
    }
    Some([r[4], r[5], r[6], r[7]])
}

fn model_name(code: &[u8; 4]) -> Option<&'static str> {
    match code {
        b"M139" => Some("AJAZZ AJ139 PRO"),
        b"G300" => Some("Red Square Airox SE"),
        _ => None,
    }
}

fn product_name(c: &HidColl) -> Option<String> {
    let product = hid::product_string(c);
    let name = product.trim();
    (!name.is_empty() && name != "?" && !name.eq_ignore_ascii_case("receiver") && !name.eq_ignore_ascii_case("dongle"))
        .then(|| name.to_string())
}

fn collection_matches(c: &HidColl) -> bool {
    c.iface == 2
        && (c.page(), c.usage()) == (0x0001, 0x0000)
        && c.in_len() as usize >= REPORT_LEN
        && c.out_len() as usize >= REPORT_LEN
}

fn meetion_collection(c: &HidColl) -> bool {
    (c.page(), c.usage()) == (0xFF01, 0x0010)
        && c.in_len() as usize >= REPORT_LEN
        && c.out_len() as usize >= REPORT_LEN
}

fn read(c: &HidColl) -> Option<(Info, Option<[u8; 4]>)> {
    let d = HidDev::open(c)?;
    (0..3).find_map(|_| {
        let mut got = None;
        d.ask(&request(), REPLY_MS, |r| {
            let info = parse(r)?;
            got = model_code(r);
            Some(info)
        })
        .map(|info| (info, got))
    })
}

fn base(key: String, name: String, via: &str, vid: u16, pid: u16) -> DeviceStatus {
    DeviceStatus {
        key,
        name,
        kind: DeviceKind::Mouse,
        via: via.into(),
        hw: Some((vid, pid)),
        grace_sec: 1800,
        ..Default::default()
    }
}

fn poll_one(ctx: &mut PollContext, vid: u16, pid: u16, via: &str, key: String, fallback_name: &str) {
    if ctx.is_claimed(vid, pid) {
        return;
    }
    let colls = ctx.find(vid, pid, collection_matches);
    let colls = if colls.is_empty() { ctx.find(vid, pid, meetion_collection) } else { colls };
    let Some(c) = colls.first() else { return };
    let product = if via == "USB cable" { product_name(c) } else { None };
    let base = base(key, fallback_name.into(), via, vid, pid);
    match colls.iter().find_map(read) {
        Some((Info::Battery(percent, charging, full), code)) => {
            let name = code
                .as_ref()
                .and_then(model_name)
                .map(str::to_string)
                .or(product)
                .unwrap_or_else(|| fallback_name.into());
            ctx.add(DeviceStatus { name, percent, charging, full, ..base }, vid, pid);
        }
        Some((Info::Away, _)) => {
            // Keep the receiver linked dimmed; the app shows the last known level while asleep.
            ctx.add(DeviceStatus { asleep: true, ..base }, vid, pid);
        }
        None => ctx.claim(vid, pid),
    }
}

pub fn poll(ctx: &mut PollContext) {
    poll_one(
        ctx,
        WIRELESS_VID,
        WIRELESS_PID,
        "2.4 GHz receiver",
        format!("ajazz:{}", hex4(WIRELESS_PID)),
        "AJAZZ wireless mouse",
    );
    for pid in WIRED_PIDS {
        poll_one(
            ctx,
            WIRED_VID,
            pid,
            "USB cable",
            format!("ajazz:{}:{}", hex4(WIRED_VID), hex4(pid)),
            "AJAZZ wireless mouse",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(power: u8, level: u8, linked: u8) -> Vec<u8> {
        // HaloBattery's capture: 10 00 01 0b "N625" 00 00 11 01 00 4b 01, checksum 49.
        let mut r = vec![0x10, 0x00, 0x01, 0x0B, 0x4E, 0x36, 0x32, 0x35, 0x00, 0x00, 0x11, 0x01, power, level, linked];
        r.resize(LEN, 0);
        r[31] = r[4..31].iter().fold(0u8, |a, &b| a.wrapping_add(b));
        r
    }

    #[test]
    fn captured_reply() {
        let r = reply(0, 0x4B, 1);
        assert_eq!(r[31], 0x49);
        assert_eq!(parse(&r), Some(Info::Battery(75, false, false)));
        assert_eq!(model_code(&r), Some(*b"N625"));
    }

    #[test]
    fn report_id_zero_is_tolerated() {
        let mut raw = vec![0u8];
        raw.extend_from_slice(&reply(1, 40, 1));
        assert_eq!(parse(&raw), Some(Info::Battery(40, true, false)));
        assert_eq!(model_code(&raw), model_code(&reply(1, 40, 1)));
    }

    #[test]
    fn aj139_pro_model_name() {
        let mut r = reply(0, 88, 1);
        r[4..8].copy_from_slice(b"M139");
        r[31] = r[4..31].iter().fold(0u8, |a, &b| a.wrapping_add(b));
        assert_eq!(parse(&r), Some(Info::Battery(88, false, false)));
        assert_eq!(model_code(&r).as_ref().and_then(model_name), Some("AJAZZ AJ139 PRO"));
        assert_eq!(model_code(&reply(0, 75, 1)).as_ref().and_then(model_name), None);
    }

    #[test]
    fn states() {
        assert_eq!(parse(&reply(1, 40, 1)), Some(Info::Battery(40, true, false)));
        assert_eq!(parse(&reply(2, 100, 1)), Some(Info::Battery(100, false, true)));
        assert_eq!(parse(&reply(0, 75, 0)), Some(Info::Away)); // last level of a mouse that is away
        let mut away = vec![0u8; LEN];
        away[..2].copy_from_slice(&[0x10, 2]);
        assert_eq!(parse(&away), Some(Info::Away));
    }

    #[test]
    fn rejected() {
        let mut bad = reply(0, 75, 1);
        bad[31] ^= 1;
        assert_eq!(parse(&bad), None);
        assert_eq!(parse(&reply(0, 101, 1)), None);
        assert_eq!(parse(&request()[1..]), None); // the request read back
        let mut push = vec![0u8; LEN]; // the receiver's own announcement
        push[..3].copy_from_slice(&[0xC0, 0x01, 75]);
        assert_eq!(parse(&push), None);
    }
}
