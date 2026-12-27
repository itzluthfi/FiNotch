//! Lightweight on-demand Battery Health & SSD/Disk Health reader for Windows 10/11.
//! Zero background threads and zero extra idle RAM: queries only when requested and caches
//! the result for 10 minutes.
//!
//! - **Battery Health:** uses `powercfg /batteryreport /xml` (works **without** Administrator
//!   on laptops where `root\wmi` `BatteryStaticData` returns `0x80041001`).
//! - **Disk / SSD Health:** uses native COM WMI (`root\Microsoft\Windows\Storage` ->
//!   `MSFT_PhysicalDisk`, which works without Administrator), gracefully enriching with
//!   `MSFT_StorageReliabilityCounter` (temperature, wear %) when permitted.

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket,
    CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IWbemLocator, IWbemServices, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY,
    WBEM_INFINITE, WbemLocator,
};
use windows::core::{BSTR, w};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CACHE_TTL: Duration = Duration::from_secs(600);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatteryHealth {
    pub manufacturer: String,
    pub design_mwh: u32,
    pub full_mwh: u32,
    pub cycle_count: Option<u32>,
    pub health_pct: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiskHealth {
    pub name: String,
    pub media: &'static str,
    pub size_gb: u64,
    pub status: &'static str,
    pub temp_c: Option<i32>,
    pub wear_pct: Option<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SystemHealth {
    pub battery: Option<BatteryHealth>,
    pub disks: Vec<DiskHealth>,
}

static CACHE: OnceLock<Mutex<Option<(Instant, SystemHealth)>>> = OnceLock::new();
static WARMING: AtomicBool = AtomicBool::new(false);

fn cache_cell() -> &'static Mutex<Option<(Instant, SystemHealth)>> {
    CACHE.get_or_init(|| Mutex::new(None))
}

/// Triggers a single non-blocking background health read if the cache is empty or stale.
pub fn ensure_warm_async() {
    let fresh = cache_cell()
        .lock()
        .ok()
        .is_some_and(|g| g.as_ref().is_some_and(|(at, _)| at.elapsed() < CACHE_TTL));
    if fresh || WARMING.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::Builder::new()
        .name("finotch-health-warm".into())
        .spawn(|| {
            let snap = read_fresh();
            if let Ok(mut g) = cache_cell().lock() {
                *g = Some((Instant::now(), snap));
            }
            WARMING.store(false, Ordering::Release);
        })
        .ok();
}

/// Returns the cached battery health percentage immediately without blocking (`None` if not yet read).
pub fn cached_battery_pct() -> Option<u8> {
    cache_cell()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().and_then(|(_, h)| h.battery.as_ref().map(|b| b.health_pct)))
}

/// Reads full battery & disk health with a 10-minute in-memory cache.
pub fn read_cached() -> SystemHealth {
    if let Ok(g) = cache_cell().lock()
        && let Some((at, snap)) = g.as_ref()
        && at.elapsed() < CACHE_TTL
    {
        return snap.clone();
    }
    let snap = read_fresh();
    if let Ok(mut g) = cache_cell().lock() {
        *g = Some((Instant::now(), snap.clone()));
    }
    snap
}

/// Reads fresh Battery Health + Physical Disk Health directly from Windows.
pub fn read_fresh() -> SystemHealth {
    SystemHealth {
        battery: read_battery_report(),
        disks: read_physical_disks(),
    }
}

fn xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = s + xml[s..].find(&close)?;
    let val = xml[s..e].trim();
    (!val.is_empty()).then(|| val.to_string())
}

pub fn parse_battery_xml(xml: &str) -> Option<BatteryHealth> {
    let block = xml
        .find("<Batteries>")
        .and_then(|s| xml[s..].find("</Batteries>").map(|len| &xml[s..s + len]))
        .unwrap_or(xml);
    let design_mwh: u32 = xml_tag(block, "DesignCapacity")?.parse().ok()?;
    let full_mwh: u32 = xml_tag(block, "FullChargeCapacity")?.parse().ok()?;
    if design_mwh == 0 {
        return None;
    }
    let pct = ((full_mwh as f64 * 100.0) / design_mwh as f64).round().clamp(1.0, 100.0) as u8;
    let cycle_count = xml_tag(block, "CycleCount").and_then(|c| c.parse::<u32>().ok()).filter(|&c| c > 0);
    let manufacturer = xml_tag(block, "Manufacturer").unwrap_or_default();
    Some(BatteryHealth { manufacturer, design_mwh, full_mwh, cycle_count, health_pct: pct })
}

fn read_battery_report() -> Option<BatteryHealth> {
    let pid = std::process::id();
    let tmp = std::env::temp_dir().join(format!("finotch_batrep_{pid}.xml"));
    let status = Command::new("powercfg")
        .args(["/batteryreport", "/xml", "/output"])
        .arg(&tmp)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .ok()?;
    let xml = if status.success() { std::fs::read_to_string(&tmp).ok() } else { None };
    let _ = std::fs::remove_file(&tmp);
    xml.as_deref().and_then(parse_battery_xml)
}

pub fn media_label(code: u32) -> &'static str {
    match code {
        3 => "HDD",
        4 => "SSD",
        5 => "SCM",
        _ => "Disk",
    }
}

pub fn health_label(code: u32) -> &'static str {
    match code {
        0 => "Healthy",
        1 => "Warning",
        2 => "Unhealthy",
        _ => "Unknown",
    }
}

fn variant_string(v: &VARIANT) -> Option<String> {
    BSTR::try_from(v).ok().map(|b| String::from_utf16_lossy(&b).trim().to_string()).filter(|s| !s.is_empty())
}

fn variant_u64(v: &VARIANT) -> Option<u64> {
    u64::try_from(v).ok().or_else(|| {
        // WMI often returns Size as VT_BSTR string of digits.
        variant_string(v).and_then(|s| s.parse::<u64>().ok())
    })
}

fn variant_u32(v: &VARIANT) -> Option<u32> {
    u32::try_from(v).ok().or_else(|| i32::try_from(v).ok().and_then(|x| u32::try_from(x).ok()))
}

fn connect_storage_wmi() -> windows::core::Result<IWbemServices> {
    unsafe {
        let loc: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let svc = loc.ConnectServer(
            &BSTR::from(r"root\Microsoft\Windows\Storage"),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None,
        )?;
        CoSetProxyBlanket(
            &svc,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;
        Ok(svc)
    }
}

fn read_physical_disks() -> Vec<DiskHealth> {
    let mut out = Vec::new();
    unsafe {
        let co_hr = CoInitializeEx(None, COINIT_MULTITHREADED);
        let need_uninit = co_hr.is_ok();
        let res = (|| -> windows::core::Result<()> {
            let svc = connect_storage_wmi()?;
            // Optional admin-only reliability counters (temperature / wear %).
            let mut counters: std::collections::HashMap<String, (Option<i32>, Option<u8>)> = std::collections::HashMap::new();
            if let Ok(cit) = svc.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT DeviceId, Temperature, Wear FROM MSFT_StorageReliabilityCounter"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            ) {
                loop {
                    let mut row = [None];
                    let mut got = 0u32;
                    if cit.Next(WBEM_INFINITE, &mut row, &mut got).is_err() || got == 0 {
                        break;
                    }
                    if let Some(obj) = row[0].take() {
                        let (mut did, mut tv, mut wv) = (VARIANT::default(), VARIANT::default(), VARIANT::default());
                        let _ = obj.Get(w!("DeviceId"), 0, &mut did, None, None);
                        let _ = obj.Get(w!("Temperature"), 0, &mut tv, None, None);
                        let _ = obj.Get(w!("Wear"), 0, &mut wv, None, None);
                        if let Some(id) = variant_string(&did) {
                            let temp = variant_u32(&tv).filter(|&t| t > 0 && t < 150).map(|t| t as i32);
                            let wear = variant_u32(&wv).filter(|&w| w <= 100).map(|w| w as u8);
                            counters.insert(id, (temp, wear));
                        }
                    }
                }
            }

            let it = svc.ExecQuery(
                &BSTR::from("WQL"),
                &BSTR::from("SELECT DeviceId, FriendlyName, MediaType, HealthStatus, Size FROM MSFT_PhysicalDisk"),
                WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                None,
            )?;
            loop {
                let mut row = [None];
                let mut got = 0u32;
                if it.Next(WBEM_INFINITE, &mut row, &mut got).is_err() || got == 0 {
                    break;
                }
                if let Some(obj) = row[0].take() {
                    let (mut dv, mut nv, mut mv, mut hv, mut sv) = (
                        VARIANT::default(),
                        VARIANT::default(),
                        VARIANT::default(),
                        VARIANT::default(),
                        VARIANT::default(),
                    );
                    let _ = obj.Get(w!("DeviceId"), 0, &mut dv, None, None);
                    let _ = obj.Get(w!("FriendlyName"), 0, &mut nv, None, None);
                    let _ = obj.Get(w!("MediaType"), 0, &mut mv, None, None);
                    let _ = obj.Get(w!("HealthStatus"), 0, &mut hv, None, None);
                    let _ = obj.Get(w!("Size"), 0, &mut sv, None, None);
                    let name = variant_string(&nv).unwrap_or_else(|| "Physical Disk".into());
                    let media = variant_u32(&mv).map(media_label).unwrap_or("Disk");
                    let status = variant_u32(&hv).map(health_label).unwrap_or("Unknown");
                    let size_gb = variant_u64(&sv).map(|b| b / (1u64 << 30)).unwrap_or(0);
                    let (temp_c, wear_pct) = variant_string(&dv).and_then(|id| counters.get(&id).copied()).unwrap_or((None, None));
                    out.push(DiskHealth { name, media, size_gb, status, temp_c, wear_pct });
                }
            }
            Ok(())
        })();
        if let Err(e) = res {
            crate::log::debug(&format!("health: storage WMI unavailable ({e})"));
        }
        if need_uninit {
            CoUninitialize();
        }
    }
    out
}

/// Formats a compact multi-line summary for Ask FiNotch chat bubbles.
pub fn format_summary(h: &SystemHealth) -> String {
    let mut lines = Vec::new();
    match &h.battery {
        Some(b) => {
            let cyc = b.cycle_count.map(|c| format!(" · {c} cycle")).unwrap_or_default();
            let mfr = if b.manufacturer.is_empty() { String::new() } else { format!(" {}", b.manufacturer) };
            lines.push(format!("Baterai{mfr}: {}% sehat ({} / {} mWh{cyc})", b.health_pct, b.full_mwh, b.design_mwh));
        }
        None => lines.push("Baterai: Tidak terdeteksi (desktop / AC)".into()),
    }
    if h.disks.is_empty() {
        lines.push("Disk: Tidak ada data WMI tersedia".into());
    } else {
        for d in h.disks.iter().take(4) {
            let mut extra = String::new();
            if let Some(t) = d.temp_c {
                extra.push_str(&format!(" · {t}°C"));
            }
            if let Some(w) = d.wear_pct {
                extra.push_str(&format!(" · sisa {}%", 100u8.saturating_sub(w)));
            }
            lines.push(format!("• {} ({} {} GB): {}{extra}", d.name, d.media, d.size_gb, d.status));
        }
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_powercfg_battery_xml_cleanly() {
        let sample = r#"
        <BatteryReport>
          <Batteries>
            <Battery>
              <Id>BIF0_9</Id>
              <Manufacturer>MSI</Manufacturer>
              <DesignCapacity>51300</DesignCapacity>
              <FullChargeCapacity>43651</FullChargeCapacity>
              <CycleCount>142</CycleCount>
            </Battery>
          </Batteries>
        </BatteryReport>"#;
        let b = parse_battery_xml(sample).unwrap();
        assert_eq!(b.manufacturer, "MSI");
        assert_eq!(b.design_mwh, 51300);
        assert_eq!(b.full_mwh, 43651);
        assert_eq!(b.health_pct, 85);
        assert_eq!(b.cycle_count, Some(142));
    }

    #[test]
    fn clamps_battery_health_and_formats_summary() {
        let over = parse_battery_xml("<Batteries><Battery><DesignCapacity>50000</DesignCapacity><FullChargeCapacity>52000</FullChargeCapacity><CycleCount>0</CycleCount></Battery></Batteries>").unwrap();
        assert_eq!(over.health_pct, 100);
        assert_eq!(over.cycle_count, None);

        let sum = format_summary(&SystemHealth {
            battery: Some(BatteryHealth { manufacturer: "MSI".into(), design_mwh: 51300, full_mwh: 43651, cycle_count: None, health_pct: 85 }),
            disks: vec![DiskHealth { name: "KINGSTON NVMe".into(), media: "SSD", size_gb: 477, status: "Healthy", temp_c: Some(41), wear_pct: Some(6) }],
        });
        assert!(sum.contains("85% sehat"));
        assert!(sum.contains("KINGSTON NVMe (SSD 477 GB): Healthy · 41°C · sisa 94%"));
    }

    #[test]
    fn maps_media_and_health_codes() {
        assert_eq!(media_label(3), "HDD");
        assert_eq!(media_label(4), "SSD");
        assert_eq!(health_label(0), "Healthy");
        assert_eq!(health_label(1), "Warning");
        assert_eq!(health_label(2), "Unhealthy");
    }
}
