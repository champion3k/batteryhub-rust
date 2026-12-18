//! Keychron mice on the 1K Keychron Link receivers.
//! Based on the 1K mouse read in ferloom/Wireless-Device-Battery-Monitor (64b34d0, GPL-3.0).
//! The 8K receivers and keyboard firmware use different protocols.

use crate::device::{DeviceKind, DeviceStatus, PollContext};
use crate::hid::{HidColl, HidDev};
use crate::util::{hex4, sleep_ms};

const VID: u16 = 0x3434;
const RECEIVERS: [u16; 2] = [0xD030, 0xD031];
const REPORT: u8 = 0x51;
const STATUS: u8 = 0x06;

fn mouse_name(pid: u16) -> Option<&'static str> {
    Some(match pid {
        0xD032 | 0xD033 => "Keychron M3",
        0xD035 => "Keychron M1",
        0xD036 | 0xD03E => "Keychron M3 mini",
        0xD03B => "Keychron M2",
        0xD03D => "Keychron M2 mini",
        0xD03F => "Keychron M6",
        0xD044 => "Keychron M7",
        _ => return None,
    })
}

fn parse_mouse(report: &[u8]) -> Option<(u16, &'static str, i32, bool)> {
    let &[REPORT, STATUS, 1, _, vid_lo, vid_hi, pid_lo, pid_hi, _, _, _, level, state, ..] = report else {
        return None;
    };
    if u16::from_le_bytes([vid_lo, vid_hi]) != VID || level > 100 {
        return None;
    }
    let pid = u16::from_le_bytes([pid_lo, pid_hi]);
    Some((pid, mouse_name(pid)?, i32::from(level), state == 1))
}

fn read_mouse(coll: &HidColl) -> Option<(u16, &'static str, i32, bool)> {
    let dev = HidDev::open(coll).or_else(|| HidDev::open_feature_only(coll))?;
    if !dev.set_feature(&[REPORT, STATUS]) {
        return None;
    }
    (0..5).find_map(|_| {
        sleep_ms(40);
        parse_mouse(&dev.get_feature(REPORT)?)
    })
}

pub fn poll(ctx: &mut PollContext) {
    for receiver in RECEIVERS {
        if ctx.is_claimed(VID, receiver) {
            continue;
        }
        let colls = ctx.find(VID, receiver, |c| c.page() == 0x008C && c.feat_len() >= 16);
        let Some((pid, name, percent, charging)) = colls.iter().find_map(read_mouse) else {
            continue;
        };
        ctx.add(
            DeviceStatus {
                key: format!("keychron:{}:{}", hex4(receiver), hex4(pid)),
                name: name.into(),
                kind: DeviceKind::Mouse,
                via: "2.4 GHz receiver".into(),
                hw: Some((VID, receiver)),
                percent,
                charging,
                ..Default::default()
            },
            VID,
            receiver,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_known_mouse_replies() {
        let mut reply = [0x51, 6, 1, 0, 0x34, 0x34, 0x33, 0xD0, 0, 0, 0, 76, 1];
        assert_eq!(parse_mouse(&reply), Some((0xD033, "Keychron M3", 76, true)));
        assert_eq!(parse_mouse(&reply[..12]), None);
        reply[11] = 101;
        assert_eq!(parse_mouse(&reply), None);
        reply[11] = 76;
        reply[6] = 0x55;
        assert_eq!(parse_mouse(&reply), None);
    }
}
