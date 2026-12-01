//! Device icons: user PNG/ICO/BMP/JPG files, plus an optional brand-logo lookup by device name.
//! Images are decoded once, resized to a small mask and cached by the taskbar renderer.
use std::path::PathBuf;
use std::sync::OnceLock;

use image::imageops::FilterType;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};

use crate::device::DeviceKind;
use crate::util::fnv1a;

#[derive(Clone)]
pub struct Icon {
    pub w: i32,
    pub h: i32,
    /// straight RGBA, row-major
    pub px: Vec<u32>,
}

impl Icon {
    /// High-quality downscale (Lanczos), preserving the aspect ratio.
    pub fn scaled(self, height: i32) -> Self {
        let h = height.max(1);
        let w = ((self.w as f64 * h as f64 / self.h as f64).round() as i32).max(1);
        if w == self.w && h == self.h {
            return self;
        }
        let mut src = image::RgbaImage::new(self.w as u32, self.h as u32);
        for y in 0..self.h {
            for x in 0..self.w {
                let p = self.px[(y * self.w + x) as usize];
                src.put_pixel(x as u32, y as u32, image::Rgba([(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]));
            }
        }
        let dst = image::imageops::resize(&src, w as u32, h as u32, FilterType::Lanczos3);
        let mut px = Vec::with_capacity((w * h) as usize);
        for p in dst.pixels() {
            let [r, g, b, a] = p.0;
            px.push((a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32);
        }
        Self { w, h, px }
    }
}

fn dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join("BatteryHub").join("Taskbar").join("icons")
}

fn safe(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .take(48)
        .collect()
}

fn image_from_bytes(bytes: &[u8]) -> Option<Icon> {
    let mut img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let max = 128u32;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    if w > max || h > max {
        let scale = max as f64 / w.max(h) as f64;
        let nw = ((w as f64 * scale).round() as u32).max(1);
        let nh = ((h as f64 * scale).round() as u32).max(1);
        img = image::imageops::resize(&img, nw, nh, FilterType::Lanczos3);
    }
    let (w, h) = (img.width() as i32, img.height() as i32);
    let mut px = Vec::with_capacity((w * h) as usize);
    for p in img.pixels() {
        let [r, g, b, a] = p.0;
        px.push((a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32);
    }
    Some(Icon { w, h, px })
}

pub fn load(path: &str) -> Option<Icon> {
    let bytes = std::fs::read(path).ok()?;
    image_from_bytes(&bytes)
}

/// Copies a user file into the app data folder (so moving the original does not break it).
pub fn store_file(key: &str, source: &std::path::Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(source).map_err(|e| e.to_string())?;
    image_from_bytes(&bytes).ok_or_else(|| "unsupported or broken image".to_string())?;
    let ext = source.extension().and_then(|s| s.to_str()).unwrap_or("png").to_ascii_lowercase();
    let ext = if ["png", "ico", "bmp", "jpg", "jpeg"].contains(&ext.as_str()) { ext } else { "png".into() };
    let d = dir();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let path = d.join(format!("{}-{:08X}.{}", safe(key), fnv1a(key), ext));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn store_bytes(key: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    image_from_bytes(bytes).ok_or_else(|| "the downloaded file is not an image".to_string())?;
    let d = dir();
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let path = d.join(format!("{}-{:08X}.png", safe(key), fnv1a(key)));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Finds a product cutout for a device name and returns it as PNG with transparency.
///
/// Yandex Images is used because it is reachable where Bing/DuckDuckGo image APIs are not. The
/// best candidate is background-removed locally, trimmed and cached by name; repeated lookups do
/// not touch the network.
pub fn fetch_by_name(name: &str) -> Result<Vec<u8>, String> {
    let cache_dir = dir().join("devices");
    let cache = cache_dir.join(format!("{}-{:08X}.png", safe(name), fnv1a(name)));
    if let Ok(bytes) = std::fs::read(&cache) {
        if image_from_bytes(&bytes).is_some() {
            return Ok(bytes);
        }
    }

    let found = search_images(name)?;
    if found.is_empty() {
        return Err("no device images found".into());
    }
    let mut best: Option<(f32, Vec<u8>)> = None;
    let mut decoded = 0;
    let mut last = "no usable device image".to_string();
    for c in found.into_iter().take(16) {
        if !(0.25..=4.0).contains(&(c.w as f32 / c.h as f32)) || c.w < 240 || c.h < 180 {
            continue;
        }
        let bytes = match crate::update::http_get_web(&c.url) {
            Ok(b) if b.len() <= 12 * 1024 * 1024 => b,
            Ok(_) => continue,
            Err(e) => {
                last = e;
                continue;
            }
        };
        let Some(img) = image::load_from_memory(&bytes).ok().map(|i| i.into_rgba8()) else {
            last = "not an image".into();
            continue;
        };
        decoded += 1;
        let Some((cut, score)) = cutout(img, &c) else { continue };
        let Some(png) = encode_png(&cut) else { continue };
        if best.as_ref().is_none_or(|(s, _)| score > *s) {
            best = Some((score, png));
        }
        if decoded >= 8 && best.is_some() {
            break;
        }
    }
    let Some((_, png)) = best else { return Err(last) };
    let _ = std::fs::create_dir_all(&cache_dir);
    let _ = std::fs::write(&cache, &png);
    Ok(png)
}

#[derive(Clone, Debug)]
struct FoundImage {
    url: String,
    w: u32,
    h: u32,
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(*b, b'-' | b'_' | b'.' | b'~') {
            out.push(*b as char);
        } else if *b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn unescape_html(s: &str) -> String {
    s.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn unescape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('/') => out.push('/'),
            Some('"') => out.push('"'),
            Some('\\') => out.push('\\'),
            Some('u') => {
                let hex: String = (0..4).filter_map(|_| it.next()).collect();
                if let Ok(v) = u32::from_str_radix(&hex, 16) {
                    if let Some(ch) = char::from_u32(v) {
                        out.push(ch);
                    }
                }
            }
            Some(c) => out.push(c),
            None => break,
        }
    }
    out
}

fn number_after(s: &str) -> Option<u32> {
    let digits: String = s.chars().skip_while(|c| *c == ':' || *c == ' ').take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// `"origWidth":942,"origHeight":887,"origUrl":"https://..."`
fn parse_found_images(page: &str) -> Vec<FoundImage> {
    let page = unescape_html(page);
    let mut out: Vec<FoundImage> = Vec::new();
    let mut pos = 0;
    while let Some(found) = page[pos..].find("\"origUrl\":\"") {
        let start = pos + found + "\"origUrl\":\"".len();
        let rest = &page[start..];
        let Some(end) = rest.find('"') else { break };
        let url = rest[..end].replace("\\/", "/");
        pos = start + end + 1;
        if !url.starts_with("https://") {
            continue;
        }
        let pre = &page[..start.saturating_sub(1)];
        let w = pre
            .rfind("\"origWidth\":")
            .and_then(|i| number_after(&pre[i + 12..]))
            .or_else(|| pre.rfind("\"width\":").and_then(|i| number_after(&pre[i + 8..])))
            .unwrap_or(0);
        let h = pre
            .rfind("\"origHeight\":")
            .and_then(|i| number_after(&pre[i + 13..]))
            .or_else(|| pre.rfind("\"height\":").and_then(|i| number_after(&pre[i + 9..])))
            .unwrap_or(0);
        let url = unescape_json(&url);
        if !out.iter().any(|c| c.url == url) {
            out.push(FoundImage { url, w, h });
        }
    }
    out
}

fn search_images(name: &str) -> Result<Vec<FoundImage>, String> {
    let query = format!("{name} png");
    let url = format!("https://yandex.ru/images/search?text={}&itype=png", url_encode(&query));
    let page = crate::update::http_get_web(&url)?;
    let page = String::from_utf8_lossy(&page);
    Ok(parse_found_images(&page))
}

fn encode_png(img: &image::RgbaImage) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
    Some(out)
}

fn color_dist(a: [u8; 3], b: [u8; 3]) -> f32 {
    let dr = a[0] as f32 - b[0] as f32;
    let dg = a[1] as f32 - b[1] as f32;
    let db = a[2] as f32 - b[2] as f32;
    (dr * dr + dg * dg + db * db).sqrt()
}

/// Most common colour on the outer border, quantized to 16 levels.
fn border_color(img: &image::RgbaImage) -> ([u8; 3], f32) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    let mut bins = vec![(0u32, 0u64, 0u64, 0u64); 4096];
    let mut add = |x: i32, y: i32| {
        let p = img.get_pixel(x as u32, y as u32).0;
        let (r, g, b) = (p[0] as u64, p[1] as u64, p[2] as u64);
        let idx = (((p[0] >> 4) as usize) << 8) | (((p[1] >> 4) as usize) << 4) | (p[2] >> 4) as usize;
        bins[idx].0 += 1;
        bins[idx].1 += r;
        bins[idx].2 += g;
        bins[idx].3 += b;
    };
    for y in 0..h {
        for t in 0..2 {
            add(t.min(w - 1), y);
            add((w - 1 - t).max(0), y);
        }
    }
    for x in 0..w {
        for t in 0..2 {
            add(x, t.min(h - 1));
            add(x, (h - 1 - t).max(0));
        }
    }
    let total: u32 = bins.iter().map(|b| b.0).sum();
    let Some(bin) = bins.into_iter().max_by_key(|b| b.0) else {
        return ([255, 255, 255], 0.0);
    };
    if bin.0 == 0 {
        return ([255, 255, 255], 0.0);
    }
    ([(bin.1 / bin.0 as u64) as u8, (bin.2 / bin.0 as u64) as u8, (bin.3 / bin.0 as u64) as u8], bin.0 as f32 / total as f32)
}

fn trim_alpha(img: &mut image::RgbaImage) -> Option<()> {
    let (w, h) = (img.width(), img.height());
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if img.get_pixel(x, y).0[3] > 8 {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x + 1);
                y1 = y1.max(y + 1);
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let pad = 1;
    let x0 = x0.saturating_sub(pad);
    let y0 = y0.saturating_sub(pad);
    let x1 = (x1 + pad).min(w);
    let y1 = (y1 + pad).min(h);
    *img = image::imageops::crop_imm(img, x0, y0, x1 - x0, y1 - y0).to_image();
    Some(())
}

/// Keeps the largest silhouette and drops tiny islands (watermarks, dust, background leftovers).
fn keep_main_silhouette(img: &mut image::RgbaImage) {
    let (w, h) = (img.width() as i32, img.height() as i32);
    let n = (w * h) as usize;
    let mut seen = vec![false; n];
    let mut comps: Vec<Vec<usize>> = Vec::new();
    let mut q = std::collections::VecDeque::new();
    for start in 0..n {
        if seen[start] || img.get_pixel((start as i32 % w) as u32, (start as i32 / w) as u32).0[3] <= 16 {
            continue;
        }
        let mut comp = Vec::new();
        seen[start] = true;
        q.push_back(start);
        while let Some(i) = q.pop_front() {
            comp.push(i);
            let (x, y) = (i as i32 % w, i as i32 / w);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                let j = (ny * w + nx) as usize;
                if !seen[j] && img.get_pixel(nx as u32, ny as u32).0[3] > 16 {
                    seen[j] = true;
                    q.push_back(j);
                }
            }
        }
        comps.push(comp);
    }
    let Some(largest) = comps.iter().map(Vec::len).max() else { return };
    for comp in comps {
        if comp.len() * 8 < largest {
            for i in comp {
                let p = img.get_pixel_mut((i as i32 % w) as u32, (i as i32 / w) as u32);
                p.0[3] = 0;
            }
        }
    }
}

/// Removes the connected background, smooths the edge and trims the result. Returns the cutout
/// plus a rough quality score, used to pick the best search hit.
fn cutout(img: image::RgbaImage, src: &FoundImage) -> Option<(image::RgbaImage, f32)> {
    let max = 384u32;
    let mut img = if img.width() > max || img.height() > max {
        let s = max as f64 / img.width().max(img.height()) as f64;
        image::imageops::resize(
            &img,
            ((img.width() as f64 * s).round() as u32).max(1),
            ((img.height() as f64 * s).round() as u32).max(1),
            FilterType::Lanczos3,
        )
    } else {
        img
    };
    let (w, h) = (img.width() as i32, img.height() as i32);
    if w < 80 || h < 60 {
        return None;
    }
    let total = (w * h) as usize;
    let transparent = img.pixels().filter(|p| p.0[3] < 250).count();
    let had_alpha = transparent * 100 / total >= 2;
    let mut coverage = 1.0 - transparent as f32 / total as f32;
    if had_alpha {
        trim_alpha(&mut img)?;
    } else {
        let (bg, uniform) = border_color(&img);
        if uniform < 0.18 {
            return None;
        }
        let lum = 0.2126 * bg[0] as f32 + 0.7152 * bg[1] as f32 + 0.0722 * bg[2] as f32;
        let tol = if lum > 170.0 { 44.0 } else { 58.0 };
        let mut removed = vec![false; total];
        let mut q = std::collections::VecDeque::new();
        let close = |p: [u8; 3]| color_dist(p, bg) <= tol;
        let push = |i: usize, removed: &mut Vec<bool>, q: &mut std::collections::VecDeque<usize>| {
            if !removed[i] {
                let (x, y) = ((i as i32 % w) as u32, (i as i32 / w) as u32);
                if close(img.get_pixel(x, y).0[..3].try_into().unwrap()) {
                    removed[i] = true;
                    q.push_back(i);
                }
            }
        };
        for x in 0..w {
            push(x as usize, &mut removed, &mut q);
            push(((h - 1) * w + x) as usize, &mut removed, &mut q);
        }
        for y in 0..h {
            push((y * w) as usize, &mut removed, &mut q);
            push((y * w + w - 1) as usize, &mut removed, &mut q);
        }
        while let Some(i) = q.pop_front() {
            let (x, y) = (i as i32 % w, i as i32 / w);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    continue;
                }
                push((ny * w + nx) as usize, &mut removed, &mut q);
            }
        }
        let removed_n = removed.iter().filter(|r| **r).count();
        coverage = 1.0 - removed_n as f32 / total as f32;
        if !(0.08..=0.92).contains(&coverage) {
            return None;
        }
        let mut alpha = vec![0u8; total];
        for i in 0..total {
            if removed[i] {
                continue;
            }
            alpha[i] = 255;
        }
        // Soften the matte: edge pixels close to the background become partly transparent.
        for i in 0..total {
            if removed[i] {
                continue;
            }
            let (x, y) = (i as i32 % w, i as i32 / w);
            let edge = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < w && ny < h && removed[(ny * w + nx) as usize]
                });
            if !edge {
                continue;
            }
            let p = img.get_pixel(x as u32, y as u32).0;
            let d = color_dist([p[0], p[1], p[2]], bg);
            alpha[i] = (((d - tol * 0.35) / (tol * 0.9)).clamp(0.0, 1.0) * 255.0) as u8;
        }
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if alpha[i] == 0 || alpha[i] == 255 {
                    continue;
                }
                let mut sum = 0u32;
                let mut n = 0u32;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx >= 0 && ny >= 0 && nx < w && ny < h {
                            sum += alpha[(ny * w + nx) as usize] as u32;
                            n += 1;
                        }
                    }
                }
                alpha[i] = (sum / n) as u8;
            }
        }
        for (i, p) in img.pixels_mut().enumerate() {
            p.0[3] = alpha[i];
        }
    }
    keep_main_silhouette(&mut img);
    trim_alpha(&mut img)?;
    let (cw, ch) = (img.width() as f32, img.height() as f32);
    let aspect = (cw / ch).max(0.01);
    let ar_penalty = (aspect.ln().abs() * 9.0).min(32.0);
    let coverage_bonus = if (0.12..=0.85).contains(&coverage) { 16.0 } else { 0.0 };
    let light_bg = if had_alpha {
        0.0
    } else {
        let (bg, _) = border_color(&img);
        let lum = 0.2126 * bg[0] as f32 + 0.7152 * bg[1] as f32 + 0.0722 * bg[2] as f32;
        if lum > 160.0 { 10.0 } else { 0.0 }
    };
    let alpha_bonus = if had_alpha { 22.0 } else { 0.0 };
    let res_bonus = ((src.w.min(src.h) as f32 / 220.0).min(3.0)) * 4.0;
    let score = 40.0 + coverage_bonus + light_bg + alpha_bonus + res_bonus - ar_penalty;
    Some((img, score))
}

/// Opens the Windows file picker and returns the selected PNG/ICO/BMP/JPG.
pub fn choose_file(owner: HWND) -> Option<PathBuf> {
    let filter: Vec<u16> = "Images (*.png;*.ico;*.bmp;*.jpg;*.jpeg)\0*.png;*.ico;*.bmp;*.jpg;*.jpeg\0All files\0*.*\0\0"
        .encode_utf16()
        .collect();
    let mut file = vec![0u16; 1024];
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        nFilterIndex: 1,
        lpstrFile: windows::core::PWSTR(file.as_mut_ptr()),
        nMaxFile: file.len() as u32,
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !unsafe { GetOpenFileNameW(&mut ofn).as_bool() } {
        return None;
    }
    let s = String::from_utf16_lossy(&file);
    let s = s.split('\0').next().unwrap_or("").to_string();
    (!s.is_empty()).then(|| PathBuf::from(s))
}

/// Built-in line-art icons for the taskbar: mouse, keyboard, headset, gamepad, phone, microphone.
/// Drawn in a 24x24 logical box with 4x supersampling, so they stay sharp from 12 to 32 px and do
/// not depend on the Segoe Fluent font. The stroke is the normal foreground (white on a dark
/// taskbar, black on a light one); the battery gauge keeps its level colour.
/// `None` for kinds without a drawing (caller falls back to the glyph).
pub fn device_icon(kind: DeviceKind, size: i32, light: bool) -> Option<Icon> {
    let size = size.clamp(8, 64);
    let (cr, cg, cb) = if light { (0u8, 0u8, 0u8) } else { (255u8, 255u8, 255u8) };
    let ss = 4u32;
    let mut px = vec![0u32; (size * size) as usize];
    let mut any = false;
    for y in 0..size {
        for x in 0..size {
            let mut n = 0u32;
            for sy in 0..ss {
                for sx in 0..ss {
                    let lx = (x as f64 + (sx as f64 + 0.5) / ss as f64) * 24.0 / size as f64;
                    let ly = (y as f64 + (sy as f64 + 0.5) / ss as f64) * 24.0 / size as f64;
                    if kind_hit(kind, lx, ly) {
                        n += 1;
                    }
                }
            }
            if n > 0 {
                any = true;
                let a = n * 255 / (ss * ss);
                px[(y * size + x) as usize] = a << 24 | (cr as u32) << 16 | (cg as u32) << 8 | cb as u32;
            }
        }
    }
    any.then_some(Icon { w: size, h: size, px })
}

fn in_rrect(x: f64, y: f64, x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> bool {
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return false;
    }
    let r = r.min((x1 - x0) * 0.5).min((y1 - y0) * 0.5).max(0.0);
    let cx = x.clamp(x0 + r, x1 - r);
    let cy = y.clamp(y0 + r, y1 - r);
    let (dx, dy) = (x - cx, y - cy);
    dx * dx + dy * dy <= r * r
}

fn rrect_stroke(x: f64, y: f64, x0: f64, y0: f64, x1: f64, y1: f64, r: f64, t: f64) -> bool {
    in_rrect(x, y, x0, y0, x1, y1, r)
        && !in_rrect(x, y, x0 + t, y0 + t, x1 - t, y1 - t, (r - t).max(0.2))
}

fn seg_dist(x: f64, y: f64, x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let len = dx * dx + dy * dy;
    let t = if len == 0.0 { 0.0 } else { (((x - x0) * dx + (y - y0) * dy) / len).clamp(0.0, 1.0) };
    ((x - (x0 + t * dx)).powi(2) + (y - (y0 + t * dy)).powi(2)).sqrt()
}

fn dot(x: f64, y: f64, cx: f64, cy: f64, r: f64) -> bool {
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}

fn ring(x: f64, y: f64, cx: f64, cy: f64, r: f64, t: f64) -> bool {
    ((x - cx).hypot(y - cy) - r).abs() <= t * 0.5
}

fn kind_hit(kind: DeviceKind, x: f64, y: f64) -> bool {
    let t = 1.8;
    match kind {
        DeviceKind::Mouse => {
            rrect_stroke(x, y, 5.0, 2.2, 19.0, 21.8, 5.0, t) || seg_dist(x, y, 12.0, 3.8, 12.0, 9.4) <= t * 0.42
        }
        DeviceKind::Keyboard => {
            rrect_stroke(x, y, 1.5, 6.8, 22.5, 17.6, 2.4, t)
                || [5.6, 8.9, 12.2, 15.5, 18.8].iter().any(|&cx| dot(x, y, cx, 10.4, 0.72))
                || [7.8, 11.0, 14.2, 17.4].iter().any(|&cx| dot(x, y, cx, 13.2, 0.62))
                || seg_dist(x, y, 7.0, 15.0, 17.0, 15.0) <= t * 0.34
        }
        DeviceKind::Headset => {
            (ring(x, y, 12.0, 11.5, 7.6, t) && y < 11.8)
                || rrect_stroke(x, y, 2.0, 10.2, 7.4, 19.8, 2.1, t)
                || rrect_stroke(x, y, 16.6, 10.2, 22.0, 19.8, 2.1, t)
        }
        DeviceKind::Gamepad => {
            rrect_stroke(x, y, 0.8, 4.8, 23.2, 20.4, 6.2, t)
                || seg_dist(x, y, 7.0, 8.8, 7.0, 16.6) <= t * 0.44
                || seg_dist(x, y, 3.4, 12.7, 10.6, 12.7) <= t * 0.44
                || dot(x, y, 16.6, 10.8, 1.0)
                || dot(x, y, 19.4, 14.2, 1.0)
        }
        DeviceKind::Phone => {
            rrect_stroke(x, y, 7.0, 2.5, 17.0, 21.5, 2.6, t)
                || seg_dist(x, y, 10.5, 5.2, 13.5, 5.2) <= t * 0.34
                || dot(x, y, 12.0, 19.2, 0.8)
        }
        DeviceKind::Microphone => {
            rrect_stroke(x, y, 8.3, 2.4, 15.7, 14.2, 3.7, t)
                || seg_dist(x, y, 5.5, 10.5, 5.5, 13.0) <= t * 0.36
                || seg_dist(x, y, 18.5, 10.5, 18.5, 13.0) <= t * 0.36
                || (y >= 12.8 && y <= 13.8 && x >= 5.5 && x <= 18.5)
                || seg_dist(x, y, 12.0, 13.8, 12.0, 19.0) <= t * 0.36
                || seg_dist(x, y, 8.5, 20.0, 15.5, 20.0) <= t * 0.36
        }
        DeviceKind::Other => false,
    }
}

static NEW_MOUSE: OnceLock<Option<Icon>> = OnceLock::new();
static NEW_KEYBOARD: OnceLock<Option<Icon>> = OnceLock::new();
static NEW_HEADSET: OnceLock<Option<Icon>> = OnceLock::new();
static NEW_GAMEPAD: OnceLock<Option<Icon>> = OnceLock::new();

fn decode_embedded(bytes: &[u8]) -> Option<Icon> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (w, h) = (img.width() as i32, img.height() as i32);
    let mut px = Vec::with_capacity((w * h) as usize);
    for p in img.pixels() {
        let [r, g, b, a] = p.0;
        px.push((a as u32) << 24 | (r as u32) << 16 | (g as u32) << 8 | b as u32);
    }
    Some(Icon { w, h, px })
}

fn new_source(kind: DeviceKind) -> Option<&'static Icon> {
    let slot = match kind {
        DeviceKind::Mouse => &NEW_MOUSE,
        DeviceKind::Keyboard => &NEW_KEYBOARD,
        DeviceKind::Headset => &NEW_HEADSET,
        DeviceKind::Gamepad => &NEW_GAMEPAD,
        _ => return None,
    };
    slot.get_or_init(|| {
        let bytes: &[u8] = match kind {
            DeviceKind::Mouse => include_bytes!("../res/icons/mouse.png"),
            DeviceKind::Keyboard => include_bytes!("../res/icons/keyboard.png"),
            DeviceKind::Headset => include_bytes!("../res/icons/headset.png"),
            DeviceKind::Gamepad => include_bytes!("../res/icons/gamepad.png"),
            _ => return None,
        };
        decode_embedded(bytes)
    })
    .as_ref()
}

/// The "New" icon set: the supplied SVGRepo outlines, pre-rendered to white PNGs and tinted to
/// the taskbar foreground at runtime. Falls back to `None` for kinds without an asset.
pub fn new_device_icon(kind: DeviceKind, size: i32, light: bool) -> Option<Icon> {
    let mut icon = new_source(kind)?.clone().scaled(size.clamp(8, 64));
    let (r, g, b) = if light { (0u32, 0u32, 0u32) } else { (255, 255, 255) };
    for p in &mut icon.px {
        *p = (*p & 0xFF00_0000) | r << 16 | g << 8 | b;
    }
    Some(icon)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yandex_results_are_parsed() {
        let page = r#"x &quot;width&quot;:1600,&quot;height&quot;:1200,&quot;origWidth&quot;:1600,&quot;origHeight&quot;:1200,&quot;origUrl&quot;:&quot;https://example.com/mouse.png&quot; y"#;
        let found = parse_found_images(page);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].url, "https://example.com/mouse.png");
        assert_eq!((found[0].w, found[0].h), (1600, 1200));
    }

    #[test]
    fn white_background_is_removed() {
        let mut img = image::RgbaImage::from_pixel(120, 100, image::Rgba([255, 255, 255, 255]));
        for y in 30..70 {
            for x in 40..80 {
                img.put_pixel(x, y, image::Rgba([180, 40, 40, 255]));
            }
        }
        let src = FoundImage { url: String::new(), w: 120, h: 100 };
        let (cut, _) = cutout(img, &src).expect("cutout");
        assert!(cut.get_pixel(0, 0).0[3] == 0);
        assert!(cut.get_pixel(cut.width() / 2, cut.height() / 2).0[3] > 200);
    }

    #[test]
    fn builtin_device_icons_render() {
        for kind in [DeviceKind::Mouse, DeviceKind::Keyboard, DeviceKind::Headset, DeviceKind::Gamepad, DeviceKind::Phone, DeviceKind::Microphone] {
            let icon = device_icon(kind, 16, false).expect("built-in icon");
            assert_eq!((icon.w, icon.h), (16, 16));
            assert!(icon.px.iter().any(|p| p >> 24 > 0), "{kind:?} is empty");
        }
        assert!(device_icon(DeviceKind::Other, 16, false).is_none());
    }

    #[test]
    fn new_icon_set_renders_and_tints() {
        for kind in [DeviceKind::Mouse, DeviceKind::Keyboard, DeviceKind::Headset, DeviceKind::Gamepad] {
            let icon = new_device_icon(kind, 20, false).expect("new icon");
            assert_eq!((icon.w, icon.h), (20, 20));
            assert!(icon.px.iter().any(|p| p >> 24 > 0), "{kind:?} is empty");
            assert!(icon.px.iter().any(|p| p & 0x00FF_FFFF == 0x00FF_FFFF), "{kind:?} is not white");
        }
        assert!(new_device_icon(DeviceKind::Other, 20, false).is_none());
    }

    #[test]
    #[ignore]
    fn network_device_cutout() {
        for name in ["AJAZZ AJ159 APEX", "DualSense", "Dark Project HS5 V2"] {
            let bytes = fetch_by_name(name).expect("device image");
            let path = std::env::temp_dir().join(format!("opencode-cutout-{}.png", safe(name)));
            std::fs::write(&path, &bytes).unwrap();
            let img = image::load_from_memory(&bytes).unwrap().into_rgba8();
            assert!(img.pixels().any(|p| p.0[3] < 250));
            eprintln!("{name}: {}x{} -> {}", img.width(), img.height(), path.display());
        }
    }
}
