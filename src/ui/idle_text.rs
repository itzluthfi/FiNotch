//! Lightweight custom template formatter for the closed idle top notch.
//! Zero background threads and zero PDH overhead: reads CPU via `GetSystemTimes`,
//! RAM via `GlobalMemoryStatusEx`, and battery via `GetSystemPowerStatus`.
//!
//! Supported tokens inside `[island] idle_template`:
//! `{time}`, `{date}`, `{cpu}`, `{ram}`, `{ram_gb}`, `{bat}`, `{bat_health}`, `{disk_c}`, `{prayer}`, `{timer}`.

use std::sync::atomic::{AtomicU64, Ordering};

use chrono::Timelike;
use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;

use crate::config::ClockDate;

static PREV_IDLE: AtomicU64 = AtomicU64::new(0);
static PREV_TOTAL: AtomicU64 = AtomicU64::new(0);

fn ft_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

pub fn cpu_percent() -> u32 {
    let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    if unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.is_err() {
        return 0;
    }
    let idle_v = ft_u64(idle);
    let total_v = ft_u64(kernel).saturating_add(ft_u64(user));
    let pi = PREV_IDLE.swap(idle_v, Ordering::Relaxed);
    let pt = PREV_TOTAL.swap(total_v, Ordering::Relaxed);
    if pt == 0 || total_v <= pt {
        return 0;
    }
    let dt = total_v - pt;
    let di = idle_v.saturating_sub(pi);
    (((dt.saturating_sub(di)) as f64 * 100.0) / dt as f64).round().clamp(0.0, 100.0) as u32
}

pub fn ram_stats() -> (u32, f32, f32) {
    let mut ms = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut ms) }.is_err() || ms.ullTotalPhys == 0 {
        return (0, 0.0, 0.0);
    }
    let total_gb = ms.ullTotalPhys as f32 / (1024.0 * 1024.0 * 1024.0);
    let used_gb = ms.ullTotalPhys.saturating_sub(ms.ullAvailPhys) as f32 / (1024.0 * 1024.0 * 1024.0);
    (ms.dwMemoryLoad, used_gb, total_gb)
}

pub fn battery_percent() -> Option<u8> {
    let mut st = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut st) }.is_err() {
        return None;
    }
    (st.BatteryLifePercent <= 100).then_some(st.BatteryLifePercent)
}

pub fn needs_fast_tick(template: &str) -> bool {
    let t = template.trim();
    t.contains("{cpu}") || t.contains("{ram}") || t.contains("{ram_gb}") || t.contains("{bat}") || t.contains("{timer}")
}

/// Renders a user-defined `idle_template` using live lightweight system values.
pub fn format_custom(template: &str, date_fmt: ClockDate, countdown: Option<&str>, prayer_place: &str) -> String {
    let time = crate::taskbar::clock::clock_text().0;
    let date = crate::taskbar::clock::day_text(date_fmt);
    let cpu = if template.contains("{cpu}") { format!("{}%", cpu_percent()) } else { String::new() };
    let (ram_pct, ram_used, ram_total) = if template.contains("{ram}") || template.contains("{ram_gb}") { ram_stats() } else { (0, 0.0, 0.0) };
    let ram = format!("{ram_pct}%");
    let ram_gb = format!("{ram_used:.1}/{ram_total:.0}G");
    let bat = battery_percent().map(|p| format!("{p}%")).unwrap_or_else(|| "AC".into());
    let bat_health = if template.contains("{bat_health}") {
        crate::controls::health::ensure_warm_async();
        crate::controls::health::cached_battery_pct().map(|p| format!("{p}%")).unwrap_or_else(|| "--".into())
    } else {
        String::new()
    };
    let disk_c = if template.contains("{disk_c}") {
        crate::widgets::drives::read()
            .into_iter()
            .find(|d| d.letter == 'C')
            .map(|d| d.free)
            .unwrap_or_default()
    } else {
        String::new()
    };
    let prayer = if template.contains("{prayer}") {
        let now = chrono::Local::now();
        let mins = (now.hour() * 60 + now.minute()) as u16;
        let city = crate::prayer::find_city(prayer_place).unwrap_or(crate::prayer::CITIES_ID[0]);
        let pt = crate::prayer::calculate(now.date_naive(), city.lat, city.lon, city.tz_hours, crate::prayer::Method::KemenagRi);
        let (p_name, p_at, _) = pt.next_after(mins);
        format!("{p_name} {}", crate::prayer::format_hhmm(p_at))
    } else {
        String::new()
    };
    let timer = countdown.unwrap_or("");
    render_tokens(template, &time, &date, &cpu, &ram, &ram_gb, &bat, &prayer, timer)
        .replace("{bat_health}", &bat_health)
        .replace("{disk_c}", &disk_c)
}

pub fn render_tokens(
    template: &str,
    time: &str,
    date: &str,
    cpu: &str,
    ram: &str,
    ram_gb: &str,
    bat: &str,
    prayer: &str,
    timer: &str,
) -> String {
    template
        .replace("{time}", time)
        .replace("{date}", date)
        .replace("{cpu}", cpu)
        .replace("{ram_gb}", ram_gb)
        .replace("{ram}", ram)
        .replace("{bat}", bat)
        .replace("{prayer}", prayer)
        .replace("{timer}", timer)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Deterministic extra width (DIP) so custom templates fit beside `Pip` without clipping.
pub fn extra_width_dip(template: &str) -> f32 {
    let t = template.trim();
    if t.is_empty() {
        return 0.0;
    }
    let sample = render_tokens(t, "23:59", "31/12/2026", "99%", "99%", "15.9/32G", "100%", "Maghrib 18:10", "24:59");
    let chars = sample.chars().count() as f32;
    let est_w = chars * 6.9 + 52.0; // text + Pip + horizontal pads
    (est_w - 176.0).clamp(0.0, 220.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_custom_idle_tokens_cleanly() {
        let out = render_tokens(
            "{time} · CPU {cpu} · RAM {ram} · {bat}",
            "19:02",
            "27/12/2026",
            "14%",
            "48%",
            "7.6/16G",
            "91%",
            "Isya 19:16",
            "",
        );
        assert_eq!(out, "19:02 · CPU 14% · RAM 48% · 91%");
    }

    #[test]
    fn wide_templates_request_extra_width() {
        assert_eq!(extra_width_dip(""), 0.0);
        assert!(extra_width_dip("{time} · CPU {cpu} · RAM {ram}") > 20.0);
        assert!(needs_fast_tick("CPU {cpu}"));
        assert!(!needs_fast_tick("{time} {date}"));
    }
}
