//! Offline astronomical Islamic prayer time calculator for FiNotch.
//! Supports Kemenag RI (default), Muhammadiyah, and MWL conventions with
//! zero network calls and zero extra dependencies.

use chrono::{Datelike, NaiveDate};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Method {
    #[default]
    KemenagRi,
    Muhammadiyah,
    Mwl,
}

impl Method {
    /// `(fajr_angle_deg, isha_angle_deg, ihtiyati_minutes)`
    fn params(self) -> (f64, f64, f64) {
        match self {
            Method::KemenagRi => (20.0, 18.0, 2.0),
            Method::Muhammadiyah => (18.0, 18.0, 2.0),
            Method::Mwl => (18.0, 17.0, 0.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CityCoords {
    pub name: &'static str,
    pub lat: f64,
    pub lon: f64,
    pub tz_hours: f64,
}

pub const CITIES_ID: [CityCoords; 60] = [
    // Jawa & Bali
    CityCoords { name: "Jakarta", lat: -6.2088, lon: 106.8456, tz_hours: 7.0 },
    CityCoords { name: "Surabaya", lat: -7.2575, lon: 112.7521, tz_hours: 7.0 },
    CityCoords { name: "Bandung", lat: -6.9175, lon: 107.6191, tz_hours: 7.0 },
    CityCoords { name: "Bekasi", lat: -6.2383, lon: 106.9756, tz_hours: 7.0 },
    CityCoords { name: "Depok", lat: -6.4025, lon: 106.7942, tz_hours: 7.0 },
    CityCoords { name: "Tangerang", lat: -6.1783, lon: 106.6319, tz_hours: 7.0 },
    CityCoords { name: "Bogor", lat: -6.5971, lon: 106.8060, tz_hours: 7.0 },
    CityCoords { name: "Semarang", lat: -6.9667, lon: 110.4167, tz_hours: 7.0 },
    CityCoords { name: "Yogyakarta", lat: -7.7956, lon: 110.3695, tz_hours: 7.0 },
    CityCoords { name: "Surakarta", lat: -7.5755, lon: 110.8243, tz_hours: 7.0 },
    CityCoords { name: "Malang", lat: -7.9666, lon: 112.6326, tz_hours: 7.0 },
    CityCoords { name: "Sidoarjo", lat: -7.4478, lon: 112.7183, tz_hours: 7.0 },
    CityCoords { name: "Gresik", lat: -7.1567, lon: 112.6555, tz_hours: 7.0 },
    CityCoords { name: "Mojokerto", lat: -7.4664, lon: 112.4338, tz_hours: 7.0 },
    CityCoords { name: "Kediri", lat: -7.8480, lon: 112.0178, tz_hours: 7.0 },
    CityCoords { name: "Madiun", lat: -7.6298, lon: 111.5239, tz_hours: 7.0 },
    CityCoords { name: "Jember", lat: -8.1724, lon: 113.7007, tz_hours: 7.0 },
    CityCoords { name: "Banyuwangi", lat: -8.2192, lon: 114.3691, tz_hours: 7.0 },
    CityCoords { name: "Magelang", lat: -7.4797, lon: 110.2177, tz_hours: 7.0 },
    CityCoords { name: "Tegal", lat: -6.8694, lon: 109.1402, tz_hours: 7.0 },
    CityCoords { name: "Purwokerto", lat: -7.4244, lon: 109.2302, tz_hours: 7.0 },
    CityCoords { name: "Cirebon", lat: -6.7320, lon: 108.5523, tz_hours: 7.0 },
    CityCoords { name: "Tasikmalaya", lat: -7.3274, lon: 108.2207, tz_hours: 7.0 },
    CityCoords { name: "Sukabumi", lat: -6.9277, lon: 106.9300, tz_hours: 7.0 },
    CityCoords { name: "Serang", lat: -6.1104, lon: 106.1640, tz_hours: 7.0 },
    CityCoords { name: "Denpasar", lat: -8.6705, lon: 115.2126, tz_hours: 8.0 },
    // Sumatra (all 10 provinces)
    CityCoords { name: "Banda Aceh", lat: 5.5483, lon: 95.3238, tz_hours: 7.0 },
    CityCoords { name: "Medan", lat: 3.5952, lon: 98.6722, tz_hours: 7.0 },
    CityCoords { name: "Pekanbaru", lat: 0.5071, lon: 101.4478, tz_hours: 7.0 },
    CityCoords { name: "Padang", lat: -0.9471, lon: 100.4172, tz_hours: 7.0 },
    CityCoords { name: "Tanjungpinang", lat: 0.9186, lon: 104.4665, tz_hours: 7.0 },
    CityCoords { name: "Batam", lat: 1.0456, lon: 104.0305, tz_hours: 7.0 },
    CityCoords { name: "Jambi", lat: -1.6101, lon: 103.6131, tz_hours: 7.0 },
    CityCoords { name: "Palembang", lat: -2.9761, lon: 104.7754, tz_hours: 7.0 },
    CityCoords { name: "Pangkalpinang", lat: -2.1291, lon: 106.1169, tz_hours: 7.0 },
    CityCoords { name: "Bengkulu", lat: -3.8004, lon: 102.2655, tz_hours: 7.0 },
    CityCoords { name: "Bandar Lampung", lat: -5.3971, lon: 105.2668, tz_hours: 7.0 },
    // Kalimantan (all 5 provinces)
    CityCoords { name: "Pontianak", lat: -0.0263, lon: 109.3425, tz_hours: 7.0 },
    CityCoords { name: "Singkawang", lat: 0.9062, lon: 108.9857, tz_hours: 7.0 },
    CityCoords { name: "Palangkaraya", lat: -2.2161, lon: 113.9135, tz_hours: 7.0 },
    CityCoords { name: "Banjarmasin", lat: -3.3194, lon: 114.5908, tz_hours: 8.0 },
    CityCoords { name: "Balikpapan", lat: -1.2379, lon: 116.8529, tz_hours: 8.0 },
    CityCoords { name: "Samarinda", lat: -0.5022, lon: 117.1536, tz_hours: 8.0 },
    CityCoords { name: "Tanjung Selor", lat: 2.8424, lon: 117.3653, tz_hours: 8.0 },
    // Nusa Tenggara & Sulawesi (all 6 provinces)
    CityCoords { name: "Mataram", lat: -8.5833, lon: 116.1167, tz_hours: 8.0 },
    CityCoords { name: "Kupang", lat: -10.1772, lon: 123.6070, tz_hours: 8.0 },
    CityCoords { name: "Makassar", lat: -5.1477, lon: 119.4327, tz_hours: 8.0 },
    CityCoords { name: "Mamuju", lat: -2.6770, lon: 118.8866, tz_hours: 8.0 },
    CityCoords { name: "Palu", lat: -0.9003, lon: 119.8780, tz_hours: 8.0 },
    CityCoords { name: "Kendari", lat: -3.9985, lon: 122.5129, tz_hours: 8.0 },
    CityCoords { name: "Gorontalo", lat: 0.5435, lon: 123.0595, tz_hours: 8.0 },
    CityCoords { name: "Manado", lat: 1.4748, lon: 124.8421, tz_hours: 8.0 },
    // Maluku & Papua (all 6 provinces)
    CityCoords { name: "Sofifi", lat: 0.7393, lon: 127.5608, tz_hours: 9.0 },
    CityCoords { name: "Ambon", lat: -3.6954, lon: 128.1814, tz_hours: 9.0 },
    CityCoords { name: "Manokwari", lat: -0.8615, lon: 134.0620, tz_hours: 9.0 },
    CityCoords { name: "Sorong", lat: -0.8762, lon: 131.2558, tz_hours: 9.0 },
    CityCoords { name: "Jayapura", lat: -2.5916, lon: 140.6690, tz_hours: 9.0 },
    CityCoords { name: "Nabire", lat: -3.3666, lon: 135.4960, tz_hours: 9.0 },
    CityCoords { name: "Wamena", lat: -4.0981, lon: 138.9410, tz_hours: 9.0 },
    CityCoords { name: "Merauke", lat: -8.4932, lon: 140.4018, tz_hours: 9.0 },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrayerTimes {
    /// Minutes since midnight local time (0..1440).
    pub subuh: u16,
    pub terbit: u16,
    pub dzuhur: u16,
    pub ashar: u16,
    pub maghrib: u16,
    pub isya: u16,
}

impl PrayerTimes {
    pub fn as_list(self) -> [(&'static str, u16); 5] {
        [
            ("Subuh", self.subuh),
            ("Dzuhur", self.dzuhur),
            ("Ashar", self.ashar),
            ("Maghrib", self.maghrib),
            ("Isya", self.isya),
        ]
    }

    /// Returns the next prayer name, time in minutes, and minutes remaining.
    pub fn next_after(self, now_minutes: u16) -> (&'static str, u16, u16) {
        for (name, mins) in self.as_list() {
            if mins > now_minutes {
                return (name, mins, mins - now_minutes);
            }
        }
        // After Isya -> tomorrow's Subuh.
        let until = (1440 - now_minutes) + self.subuh;
        ("Subuh", self.subuh, until)
    }
}

pub fn format_hhmm(minutes: u16) -> String {
    let m = minutes % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}

pub fn find_city(name: &str) -> Option<CityCoords> {
    let q = name.trim().to_ascii_lowercase();
    if q.is_empty() {
        return None;
    }
    // Exact match first, then substring match (supports "Kota Surabaya", "Surabaya, ID", "Solo").
    let q = if q == "solo" { "surakarta".to_string() } else { q };
    CITIES_ID
        .into_iter()
        .find(|c| c.name.to_ascii_lowercase() == q)
        .or_else(|| CITIES_ID.into_iter().find(|c| q.contains(&c.name.to_ascii_lowercase()) || c.name.to_ascii_lowercase().contains(&q)))
}

/// Calculates daily prayer times using standard solar declination and equation of time.
pub fn calculate(date: NaiveDate, lat: f64, lon: f64, tz_hours: f64, method: Method) -> PrayerTimes {
    let (fajr_angle, isha_angle, ihtiyati) = method.params();
    let jd = julian_day(date.year(), date.month(), date.day());
    let d = jd - 2451545.0;

    let g = (357.529 + 0.98560028 * d).rem_euclid(360.0);
    let q = (280.459 + 0.98564736 * d).rem_euclid(360.0);
    let l = (q + 1.915 * g.to_radians().sin() + 0.020 * (2.0 * g).to_radians().sin()).rem_euclid(360.0);

    let e = 23.439 - 0.00000036 * d;
    let ra = (e.to_radians().cos() * l.to_radians().sin())
        .atan2(l.to_radians().cos())
        .to_degrees()
        .rem_euclid(360.0)
        / 15.0;
    let decl = (e.to_radians().sin() * l.to_radians().sin()).asin().to_degrees();
    let eqt = fix_hour(q / 15.0 - ra);

    let dhuhr_h = 12.0 + tz_hours - lon / 15.0 - eqt;
    let fajr_t = hour_angle(lat, decl, fajr_angle);
    let sunrise_t = hour_angle(lat, decl, 0.833);
    let sunset_t = hour_angle(lat, decl, 0.833);
    let isha_t = hour_angle(lat, decl, isha_angle);
    let asr_t = asr_hour_angle(lat, decl, 1.0); // Shafi'i (standard Indonesia/SE Asia)

    let to_min = |h: f64| -> u16 { (h * 60.0 + ihtiyati).round().clamp(0.0, 1439.0) as u16 };
    PrayerTimes {
        subuh: to_min(dhuhr_h - fajr_t),
        terbit: (dhuhr_h - sunrise_t).mul_add(60.0, 0.0).round().clamp(0.0, 1439.0) as u16,
        dzuhur: to_min(dhuhr_h),
        ashar: to_min(dhuhr_h + asr_t),
        maghrib: to_min(dhuhr_h + sunset_t),
        isya: to_min(dhuhr_h + isha_t),
    }
}

fn fix_hour(mut h: f64) -> f64 {
    h = h.rem_euclid(24.0);
    if h > 12.0 { h - 24.0 } else { h }
}

fn hour_angle(lat: f64, decl: f64, angle: f64) -> f64 {
    let num = (-angle.to_radians().sin()) - lat.to_radians().sin() * decl.to_radians().sin();
    let den = lat.to_radians().cos() * decl.to_radians().cos();
    (num / den).clamp(-1.0, 1.0).acos().to_degrees() / 15.0
}

fn asr_hour_angle(lat: f64, decl: f64, shadow_factor: f64) -> f64 {
    let alt = (1.0 / (shadow_factor + (lat - decl).abs().to_radians().tan())).atan();
    let num = alt.sin() - lat.to_radians().sin() * decl.to_radians().sin();
    let den = lat.to_radians().cos() * decl.to_radians().cos();
    (num / den).clamp(-1.0, 1.0).acos().to_degrees() / 15.0
}

fn julian_day(mut year: i32, mut month: u32, day: u32) -> f64 {
    if month <= 2 {
        year -= 1;
        month += 12;
    }
    let a = (year / 100) as f64;
    let b = 2.0 - a + (a / 4.0).floor();
    (365.25 * (year as f64 + 4716.0)).floor() + (30.6001 * (month as f64 + 1.0)).floor() + day as f64 + b - 1524.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surabaya_prayer_times_are_ordered_and_realistic() {
        let d = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
        let c = find_city("surabaya").unwrap();
        let p = calculate(d, c.lat, c.lon, c.tz_hours, Method::KemenagRi);
        assert!(p.subuh < p.terbit && p.terbit < p.dzuhur && p.dzuhur < p.ashar && p.ashar < p.maghrib && p.maghrib < p.isya);
        // Surabaya June Subuh ~04:10-04:30, Maghrib ~17:15-17:35 WIB
        assert!((240..=280).contains(&p.subuh), "subuh was {}", format_hhmm(p.subuh));
        assert!((1025..=1065).contains(&p.maghrib), "maghrib was {}", format_hhmm(p.maghrib));
    }

    #[test]
    fn december_prayer_times_do_not_clamp_to_midnight() {
        // Regression test: q > 180 deg (Sep 23 - Mar 21) previously made eqt ~24h -> 00:00.
        let d = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        let c = find_city("surabaya").unwrap();
        let p = calculate(d, c.lat, c.lon, c.tz_hours, Method::KemenagRi);
        assert!(p.subuh < p.terbit && p.terbit < p.dzuhur && p.dzuhur < p.ashar && p.ashar < p.maghrib && p.maghrib < p.isya);
        assert!((210..=270).contains(&p.subuh), "dec subuh was {}", format_hhmm(p.subuh));
        assert!((1040..=1100).contains(&p.maghrib), "dec maghrib was {}", format_hhmm(p.maghrib));
    }

    #[test]
    fn next_prayer_wraps_past_isya_to_subuh() {
        let p = PrayerTimes { subuh: 260, terbit: 340, dzuhur: 700, ashar: 900, maghrib: 1050, isya: 1120 };
        assert_eq!(p.next_after(600), ("Dzuhur", 700, 100));
        assert_eq!(p.next_after(1200), ("Subuh", 260, 500));
        assert_eq!(format_hhmm(1050), "17:30");
    }
}
