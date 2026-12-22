# BatteryHub v1.9.11 (Rust)

An ultra-lightweight Rust implementation of BatteryHub for Windows, a recode of [krisgfx9/Wireless-Device-Battery-Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor). Device drivers and several features are borrowed from [ferloom/Wireless-Device-Battery-Monitor](https://github.com/ferloom/Wireless-Device-Battery-Monitor) (GPL-3.0). All credit for the original idea, look and device protocols goes to the original projects.

## Download

| File | |
|---|---|
| `BatteryHub-Taskbar-Setup-v1.9.11.exe` | Setup: Install / Update / Uninstall |
| `SHA256SUMS.txt` | Checksum |

Already installed? Use *Check for updates...* in the right-click menu (v1.1 and later), or run the new setup and choose **[2] Update**. Your settings and autostart choice are kept.

## New in v1.9.11

- **Logitech G435 LIGHTSPEED** — both 2.4 GHz dongles: `046D:0ADF` (CRC-16 framed PA commands) and `046D:0ACB` (dongle bridge, read only while the headset's playback and microphone are silent via WASAPI peak meters; audio is restored after every session). Voltage curve gives the level and can estimate charging from a sustained voltage rise.
- **Logitech G PRO X 2 LIGHTSPEED / G522 LIGHTSPEED / ASTRO A20 X** — Centurion protocol over the vendor collection (`046D:0AF7`, `046D:0B18`, `046D:0B35`; G522 USB cable `046D:0B19`). Covers level, charging and charged state.
- **Razer BlackShark V2 Pro (2023) / Xbox** — HyperSpeed dongle `1532:0555` and `1532:0A49` through the PA remote protocol.
- **DAREU EM901X / Sharkoon Skiller SGM50W / Fantech Helios Go XD5 / iRocks M31R** — 17-byte feature protocol (`260D:1074` / `1090`, `260D:1125`, `25A7:FA7C` / `FA7B`, `14A5:0000`).
- **Attack Shark `1D57:FA61`** — added the sibling receiver PID to the existing Xenta driver (same passive battery frames as `1D57:FA60`).
- **201 unit tests pass.**

Everything from v1.9.10 is included.

# BatteryHub v1.9.10 (Rust)

An ultra-lightweight Rust implementation of BatteryHub for Windows, a recode of [krisgfx9/Wireless-Device-Battery-Monitor](https://github.com/krisgfx9/Wireless-Device-Battery-Monitor). All credit for the original idea, look and device protocols goes to the original project.

## Download

| File | |
|---|---|
| `BatteryHub-Taskbar-Setup-v1.9.10.exe` | Setup: Install / Update / Uninstall |
| `SHA256SUMS.txt` | Checksum |

Already installed? Use *Check for updates...* in the right-click menu (v1.1 and later), or run the new setup and choose **[2] Update**. Your settings and autostart choice are kept.

## New in v1.9.10

- **AJAZZ AJ139 PRO / AJ179 wired and wireless** — added the `0x10` info read on interface 2 (`0001:0000`, 33-byte reports; also `FF01:0010`): level, charging / full and link status. Covers the USB cable IDs `248A:5C2E`, `248A:5D2E`, `248A:5E2E` and the 2.4 GHz receiver `249A:5C2F`; the AJ139 PRO model tag `M139` is named explicitly. Not yet tested on the reporter's hardware.
- **Delux / AJAZZ receiver names** — model tags `M139`, `M620`, `M184` on `248A:5B2F` now name the AJAZZ models instead of Delux.
- **175 unit tests pass.**

## New in v1.9.9

- **New BatteryHub logo** — the new blue-teal battery monogram with the lightning bolt replaces the old icon everywhere: the executable and installer icon (multi-size ICO), the README header, the history dashboard header and the social preview.
- Everything from v1.9.8 is included.

## New in v1.9.8

- **Borrowed device support from upstream BatteryHub** — Philips Evnia SPK9418, MCHOSE V9 Pro / X9 / V9 Turbo, HECATE G5 Max, IO Graphite 2 Pro Wireless, Cidoo / PMO / URX keyboards on the `36B0:3002` dongle, Havit H2039BG, ATK N9 V2, Keychron, HyperX, Corsair Void, Audeze Maxwell, Jabra, JBL Quantum 800, ASUS ROG mice, ZOWIE, VAXEE, Endgame Gear, Finalmouse, Ninjutso, Pulsar, Scyrox, WAIZOWL, Delux, Darmoshark, Sonix, Akko, NuPhy, iKBC, Rapoo V700, DAREU, CHERRY and over 100 CompX mice (including Ardor Gaming Impact `3554:F5D5` and the R5 Ultra `373E:0046`).
- **Rename device** — each device submenu has *Rename device...*: the custom name is shown on the taskbar, in menus, notifications and new history entries; the device itself is unchanged.
- **Keep on the taskbar when disconnected** — a per-device toggle: the icon stays dimmed with the last level when the receiver is unplugged or the device is switched off.
- **Pause battery reads in fullscreen** — optional toggle: no reads while a fullscreen app or game has focus; reading resumes after leaving it.
- **Notify when fully charged** — separate toggle (on by default) next to *Do not disturb*.
- **History CSV export** — the live dashboard can download the selected device and range as CSV (UTC timestamps).
- **`batteryhub-json` console utility** — prints one JSON array of the current device readings for scripts.
- **WEIKAV NUT108**, Keychron Link 1K mice, SCYROX V12M Ultra and VAXEE receivers from the previous upstream sync are included.
- **170 unit tests pass.**

## New in v1.9.7

- **Attack Shark R1 on its charging cable** — the mouse leaves the radio and appears as `1D57:2155`. BatteryHub now keeps the same icon, shows the charging bolt and reports no percentage instead of "no devices".

## New in v1.9.6

- **Attack Shark R1 frame layout** ? the R1 sends `03 MM 40 NN ST` (level before state), while older Xenta mice send `03 MM 40 ST NN`. The parser now detects the order from the values, fixing the 1?10% reading and the missing charging state.

## New in v1.9.5

- **IO Aurora charging fix** ? CompX power byte 3 is now treated as "on power", matching the receiver's charging state.

## New in v1.9.4

- **VXE Mouse 1K Dongle** (`3554:F58E`) ? battery and charging through the shared CompX report-8 query, same icon family as the other VXE mice. Not yet verified on hardware.

## New in v1.9.3

- **Native Windows toasts** — low battery, charging started and fully charged now go to the Windows notification center as real toasts, registered under a per-app AUMID. If the system refuses them, the old tray balloon is still used.
- **Five new interface languages** — French, Polish, Portuguese, Chinese and Japanese join English, Russian, Ukrainian, German and Spanish. Menus, tooltips, notifications, the history dashboard and the device request window use the selected language.
- **Time to full** — the live dashboard shows *Time to full* instead of *Time to empty* while a device is charging, estimated from the current charging segment.

## New in v1.9.2

- **Icon set labels** — the menu now says simply *Old* and *New* (Старые / Новые), without the 1.8.0 version tag.

## New in v1.9.1

- **Charge indicator menu** — *Charge indicator* offers three modes: percentage, battery gauge, and battery + percentage. The device icon stays next to it in every mode.
- **Battery gauge** — outline plus a fill that follows the state: green above 50%, amber up to 50%, red at the warning level, green while charging, blue when full. It matches the taskbar theme and DPI.
- **Built-in white line icons** for mouse, keyboard, headset, gamepad, phone and microphone. They no longer depend on the Segoe Fluent font, stay sharp from 12 to 32 px, and custom PNG/ICO icons still override them; the battery gauge keeps its level colour.
- **Icon set menu** — switch between the old v1.8.0 Segoe glyphs (*Old*) and the new outline icons built from the supplied SVGs (*New*).
- **Hide and reorder devices** — every device submenu gets *Hide device* / *Show device* and *Move up* / *Move down*. Hidden devices disappear from the taskbar but stay in the menu so they can be brought back. Order and visibility are saved.
- **History opens in the widget language** — the menu now passes the current app language to the page, so an old cookie from a previous visit no longer opens it in another language. The selector on the page still overrides it until the next open from the menu.

## New in v1.8.0

- **Ukrainian, German and Spanish** join English and Russian: five UI languages in the right-click menu, saved in the registry. The first run follows the Windows display language.
- **Language switch on the battery history page** — a selector in the header of the live dashboard. It changes the page only, instant and without a reload, and is remembered in a cookie separately from the widget.
- All dashboard strings, including the heatmap, event labels and collapse buttons, are translated for every language.
- The history page starts in the app language; pick another one and it stays that way for that browser.

## New in v1.7.1

- **ASUS ROG Pelta** headset over its 2.4 GHz dongle (`0B05:1B84`) or USB-C cable (`0B05:1B82`). Battery and charging state are read through the read-only `0xCC` command channel on `FF00:0001`; nothing is written to the headset.
- Protocol from the ASUS A501 HID protocol as documented by the Pelta Control and HaloBattery projects. Not verified on hardware yet — reports welcome in [#1](https://github.com/champion3k/batteryhub-rust/issues/1).

## New in v1.7.0

- **Amber at 30–50%** — between the normal colour and the red warning level, so a half-empty device no longer looks fine.
- **Pulsing charging bolt** — fades 100 ↔ 180 while a device charges. Follows the Windows "Animation effects" setting and costs nothing in idle; can be switched off in the menu.
- **Month at a glance** — a 24 hours × 30 days heatmap in the live dashboard: see at which hours the battery drains.
- **Charge events on the chart** — dashed markers and labels for *on power* and *unplugged*.
- **Smooth range switch** — 24 h / 7 / 30 days crossfades instead of jumping, respecting reduced motion.
- **Collapsible panels** — collapse *Battery level* and *Month at a glance* with the chevron; the choice is remembered.
- **Light and dark taskbar previews** plus an animated pulse demo in the README; a GitHub social preview image is in `docs/`.

## New in v1.6.3

- **WOBKEY Rainy 75 Pro** keyboard over its USB cable or 2.4 GHz receiver.
- **IO by Red Square Aurora** mouse over its receiver or charging cable.
- **VXE R1 SE+** mouse over its receiver or cable; the VXE R1 Pro Max and VGN Dragonfly 4K use the same protocol and are read too.
- **VXE V1 / Siren V1** headset over Bluetooth, using the level Windows reports. Its 2.4 GHz audio dongle has no battery channel, so no percentage is available there.

## New in v1.6.1

- Right-click menu only, no separate settings window: warning levels, icons, position, language and updates live in the menu.
- Live ETA in the tooltip: about how long until the device is empty, based on the local history.
- The tray icon and the taskbar strip use the same warning levels and refresh choice.

## New in v1.5.0

- Notifications: low battery, charging started, fully charged; a *Do not disturb* switch.
- Battery history: 24 hours / 7 days / 30 days, discharge rate and time to empty in the live dashboard.
- Russian and English UI, switchable from the menu.
- Update check moved to `champion3k/batteryhub-rust`.

## New in v1.4.1

- Built with the Rust 2024 edition (was 2021). No change in behaviour.

## New in v1.4

- **Install updates silently** (menu, with the automatic check): new versions install in the background without asking or showing anything.
- **Razer BlackShark V3** also over its USB cable.

## New in v1.3.4

- **WLMOUSE** Beast X / Mini / Mini Pro / Max mice.
- **Razer BlackShark V3** headset over its HyperSpeed dongle.

## New in v1.3.3

- **Attack Shark mice:** fixed the mouse not showing up (e.g. X1); now also shows when it is on power.
- **`--listen VID:PID`** diagnostic: records what a device sends, for device requests.

## New in v1.3.2

- **Attack Shark mice** (e.g. X1) on the Xenta 2.4 GHz receiver (1D57:FA60): battery level and *Charging*, shown as asleep while the mouse is off. Protocol from [Attack Shark Battery KDE](https://gitlab.com/gabriel17166/Attack-Shark-Battery-KDE) by Gabriel Marques Ferrarezi (MIT). Not yet confirmed on hardware under Windows; please report in [#2](https://github.com/ferloom/Wireless-Device-Battery-Monitor/issues/2) whether it works for you.

## Fixed in v1.3.1

- **Request support for a device:** the issue it opens showed the version as `vv1.3`; it now says `v1.3.1`.

## New in v1.3

- **New black-and-white icon** for the program, the setup and the shortcuts.
- **Position on the taskbar** now moves the widget in 20 px steps (20 to 200 px).
- **Height on the taskbar:** new menu to move the widget 5 / 10 / 15 px up or down.
- **Listed in Settings → Apps:** BatteryHub now shows up under *Installed apps* with its version, and *Uninstall* there removes it cleanly. The setup keeps a copy of itself in the program folder for this. This also prepares BatteryHub for winget.
- **No Visual C++ Redistributable needed:** the program and the setup now start on a clean Windows. Before, they needed `VCRUNTIME140.dll`, which most PCs have but some don't.
- **Faster automatic update check:** about 2 s after start instead of 20 s. If the network is not up yet (e.g. right after sign-in), it tries again every 15 s, up to 8 times.

## New in v1.2.2

- **Update finished:** after an update (from the menu or with the setup), BatteryHub says once which version it was updated from and to.
- **No flash on the main taskbar** at start-up when the widget is set to show only on another monitor.

## New in v1.2.1

- **Show widget on** (right-click menu, with more than one monitor), like the original: *All monitors*, *Main monitor only*, or *Display 2 (left) only* for any other monitor. The monitor is remembered by its identity; while it is unplugged, the widget is on the main taskbar.
- **Position on the taskbar:** next to the notification area or 40 / 80 / 120 / 160 / 200 px from it, to make room for other taskbar widgets (e.g. an iCUE sensor).
- **Background behind taskbar text (for translucent taskbars):** optional rounded plate in the taskbar's colour, off by default.

## New in v1.2

- **ROCCAT Syn Max Air** headset (1E7D:3A3F) over its 2.4 GHz receiver: level from the battery voltage, *Charging* / *Full* on the dock, disappears when switched off. Contributed by [BrooklynBanana](https://github.com/BrooklynBanana). ROCCAT Swarm must not run at the same time (it holds the receiver).
- **Request support for a device...** (right-click menu): lists every device BatteryHub can see (HID, USB, Bluetooth). Pick the one that is not shown, check its name and type, add notes, and *Send* opens a GitHub issue in your browser, filled in with exactly what the window shows (name, type, notes, vendor / product id, HID and USB interface summary, Windows build). You submit it there; nothing is sent from the app. *Copy full report* copies the same plus the list of all devices. Also `batteryhub-taskbar.exe --report`. Light or dark, following the Windows app theme.
- **Automatically start with Windows** (menu): switch the autostart entry on or off without the setup.
- **Automatically check for updates** (menu, off by default): checks once when BatteryHub starts and, if there is a new version, asks whether to update.
- **Shorter tooltip:** `PRO 2 LIGHTSPEED: 96%` (plus charging / full / asleep).
- **Setup:** the autostart line shows the registry entry (`HKCU\...\Run\BatteryHub Taskbar`) instead of the program path.

## v1.1

- **Check for updates** (right-click menu): asks GitHub for the latest release and shows "No new updates" or "A new update is available: v1.1 -> v1.x - update now?". On *Yes* the setup is downloaded, verified against the release's SHA-256 checksum and started; it updates and restarts BatteryHub.
- **About 0.2 MB of RAM when idle** (Task Manager "Memory" column; was about 1.1 MB): memory that is only needed for a moment is handed back to Windows after every read and Bluetooth check, and settings are cached instead of read from the registry every second.
- **Setup:** when it is done (install, update, uninstall or exit), it thanks you, links to the project for a star and closes itself after 5 seconds. On an error it stays open.

## Fixes since v1.0 (v1.0.1 / v1.0.1.1)

- Unplugged receiver / cable: its device disappears at once instead of showing "asleep".
- Bluetooth devices (AirPods...) disappear / appear right when they disconnect / connect; AirPods only while connected to this PC.
- Headsets switched on or off on a 2.4 GHz dongle, and mice waking up behind a receiver, show within ~10 s.
- No duplicate, garbled strip after an Explorer restart (seen on the small Windows 10 taskbar of ExplorerPatcher).
- Safe fallback to notification-area icons on a vertical taskbar or an unknown Explorer layout; unit tests and CI.

Windows may show a SmartScreen warning because the file is not code-signed: click *More info* -> *Run anyway*.
