//! ASUS ROG Pelta (A501) headset.
//!
//! The USB-C cable enumerates as 0B05:1B82, the 2.4 GHz dongle as 0B05:1B84. Both expose a
//! vendor command collection FF00:0001 with 64-byte output and input reports, report ID 0xCC.
//! Commands are read-only (`12 xx`); nothing here changes a device setting:
//!
//!     request   CC 12 07 00 ...            power info
//!     reply     CC 12 07 sleep battery low_voice ...
//!     request   CC 12 08 00 ...            charging state
//!     reply     CC 12 08 00 00 charging ...
//!     request   CC 12 00 00 01 ...         dongle: is the headset in range
//!     reply     CC 12 00 00 01 connected ...
//!
//! Battery is at reply byte 6, 0xFE or above 100 means "unknown". Charging is byte 5 of the
//! 12 08 reply and equals 1 while charging. On the cable the headset always draws power, so a
//! failed charging query there is treated as charging.
//!
//! Protocol from ASUS' AacAudioHal (`C_A501_Protocol`), as documented and verified on hardware
//! by the Pelta Control and HaloBattery projects; the same read commands are used by G-Helper
//! for the Delta II family. Commands are validated by their echo before anything is reported.
use std::time::{Duration, Instant};

use crate::device::{DeviceKind, DeviceStatus, PollContext};
use crate::hid::{self, HidDev};

const VID: u16 = 0x0B05;
const WIRED_PID: u16 = 0x1B82;
const DONGLE_PID: u16 = 0x1B84;
const PAGE: u16 = 0xFF00;
const USAGE: u16 = 0x0001;
const REPORT_ID: u8 = 0xCC;
const REPORT_LEN: usize = 64;
const CMD_CONNECTED: u8 = 0x00;
const CMD_POWER: u8 = 0x07;
const CMD_CHARGING: u8 = 0x08;
const READ_MS: u32 = 80;
const DEADLINE_MS: u64 = 500;

fn is_collection(c: &hid::HidColl) -> bool {
    c.page() == PAGE && c.usage() == USAGE && c.in_len() >= REPORT_LEN as u16 && c.out_len() >= REPORT_LEN as u16
}

fn request(cmd: u8, sub: &[u8]) -> [u8; REPORT_LEN] {
    let mut r = [0u8; REPORT_LEN];
    r[0] = REPORT_ID;
    r[1] = 0x12;
    r[2] = cmd;
    let n = sub.len().min(REPORT_LEN - 3);
    r[3..3 + n].copy_from_slice(&sub[..n]);
    r
}

/// Sends one read command and returns the first reply that echoes it.
fn transact(dev: &HidDev, cmd: u8, sub: &[u8]) -> Option<Vec<u8>> {
    dev.flush();
    if !dev.write(&request(cmd, sub)) {
        return None;
    }
    let deadline = Instant::now() + Duration::from_millis(DEADLINE_MS);
    while Instant::now() < deadline {
        let Some(reply) = dev.read(READ_MS) else { continue };
        let echo = reply.len() >= 5
            && reply[0] == REPORT_ID
            && reply[1] == 0x12
            && reply[2] == cmd
            && (sub.is_empty() || (reply.len() >= 3 + sub.len() && &reply[3..3 + sub.len()] == sub));
        if echo {
            return Some(reply);
        }
    }
    None
}

/// Battery percentage from a `12 07` reply.
fn parse_power(reply: &[u8]) -> Option<i32> {
    if reply.len() <= 6 || reply[0] != REPORT_ID || reply[1] != 0x12 || reply[2] != CMD_POWER {
        return None;
    }
    let level = reply[6];
    // 0xFE is the dongle's "no reading"; anything above 100 is not a percentage.
    (level <= 100).then_some(level as i32)
}

/// `true` when byte 5 of a `12 08` reply is 1.
fn parse_charging(reply: &[u8]) -> Option<bool> {
    if reply.len() <= 5 || reply[0] != REPORT_ID || reply[1] != 0x12 || reply[2] != CMD_CHARGING {
        return None;
    }
    Some(reply[5] == 1)
}

/// `true` when the dongle reports the headset in range.
fn parse_connected(reply: &[u8]) -> Option<bool> {
    if reply.len() <= 5 || reply[0] != REPORT_ID || reply[1] != 0x12 || reply[2] != CMD_CONNECTED {
        return None;
    }
    if reply[3] != 0x00 || reply[4] != 0x01 {
        return None;
    }
    Some(reply[5] == 1)
}

fn read_status(c: &hid::HidColl, wired: bool) -> Option<(i32, bool)> {
    let dev = HidDev::open(c)?;
    if !wired {
        // On its dongle the headset can be switched off or out of range: only a connected one
        // has a live battery reading.
        let connected = parse_connected(&transact(&dev, CMD_CONNECTED, &[0x00, 0x01])?)?;
        if !connected {
            return None;
        }
    }
    let level = parse_power(&transact(&dev, CMD_POWER, &[])?)?;
    let charging = transact(&dev, CMD_CHARGING, &[])
        .and_then(|r| parse_charging(&r))
        .unwrap_or(wired);
    Some((level, charging))
}

pub fn poll(ctx: &mut PollContext) {
    // The cable first: it answers while charging, names the headset and always draws power.
    for (pid, via, wired) in [(WIRED_PID, "USB cable", true), (DONGLE_PID, "2.4 GHz receiver", false)] {
        if ctx.is_claimed(VID, pid) {
            continue;
        }
        for c in ctx.find(VID, pid, is_collection) {
            let Some((level, charging)) = read_status(&c, wired) else { continue };
            let s = DeviceStatus {
                key: "asus:pelta".into(),
                name: "ASUS ROG Pelta".into(),
                kind: DeviceKind::Headset,
                via: via.into(),
                percent: level,
                charging,
                grace_sec: 600,
                hw: Some((VID, pid)),
                ..Default::default()
            };
            // The cable and the dongle are one headset: one icon, and the generic Bluetooth /
            // HID fallbacks must not add a second entry.
            ctx.claim(VID, WIRED_PID);
            ctx.claim(VID, DONGLE_PID);
            ctx.add(s, VID, pid);
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_carry_the_report_id_and_read_command() {
        let r = request(CMD_POWER, &[]);
        assert_eq!(&r[..3], &[0xCC, 0x12, 0x07]);
        assert!(r[3..].iter().all(|&b| b == 0));
        let c = request(CMD_CONNECTED, &[0x00, 0x01]);
        assert_eq!(&c[..5], &[0xCC, 0x12, 0x00, 0x00, 0x01]);
    }

    #[test]
    fn parses_a_captured_power_reply() {
        // CC 12 07, sleep 5 min, 77%, low-battery warning 20%, voice prompt on.
        let mut reply = [0u8; REPORT_LEN];
        reply[..9].copy_from_slice(&[0xCC, 0x12, 0x07, 0x00, 0x00, 0x05, 0x4D, 0x14, 0x01]);
        assert_eq!(parse_power(&reply), Some(77));
    }

    #[test]
    fn charging_and_connection_flags_come_from_byte_five() {
        let mut charge = [0u8; REPORT_LEN];
        charge[..6].copy_from_slice(&[0xCC, 0x12, 0x08, 0x00, 0x00, 0x01]);
        assert_eq!(parse_charging(&charge), Some(true));
        charge[5] = 0;
        assert_eq!(parse_charging(&charge), Some(false));

        let mut conn = [0u8; REPORT_LEN];
        conn[..6].copy_from_slice(&[0xCC, 0x12, 0x00, 0x00, 0x01, 0x01]);
        assert_eq!(parse_connected(&conn), Some(true));
        conn[5] = 0;
        assert_eq!(parse_connected(&conn), Some(false));
    }

    #[test]
    fn refuses_bad_frames_and_out_of_range_levels() {
        let mut r = [0u8; REPORT_LEN];
        r[..3].copy_from_slice(&[0xCC, 0x12, 0x07]);
        r[6] = 0xFE;
        assert_eq!(parse_power(&r), None);
        r[6] = 101;
        assert_eq!(parse_power(&r), None);
        r[6] = 0;
        assert_eq!(parse_power(&r), Some(0));
        r[2] = 0x08;
        assert_eq!(parse_power(&r), None);
        assert_eq!(parse_charging(&[0xCC, 0x12, 0x07, 0, 0, 1]), None);
    }
}
