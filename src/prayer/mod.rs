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

pub const CITIES_ID: [CityCoords; 8] = [
    CityCoords { name: "Surabaya", lat: -7.2575, lon: 112.7521, tz_hours: 7.0 },
    CityCoords { name: "Jakarta", lat: -6.2088, lon: 106.8456, tz_hours: 7.0 },
    CityCoords { name: "Bandung", lat: -6.9175, lon: 107.6191, tz_hours: 7.0 },
    CityCoords { name: "Yogyakarta", lat: -7.7956, lon: 110.3695, tz_hours: 7.0 },
    CityCoords { name: "Semarang", lat: -6.9667, lon: 110.4167, tz_hours: 7.0 },
    CityCoords { name: "Medan", lat: 3.5952, lon: 98.6722, tz_hours: 7.0 },
    CityCoords { name: "Makassar", lat: -5.1477, lon: 119.4327, tz_hours: 8.0 },
    CityCoords { name: "Denpasar", lat: -8.6705, lon: 115.2126, tz_hours: 8.0 },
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
    CITIES_ID.into_iter().find(|c| c.name.to_ascii_lowercase() == q)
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
    let eqt = q / 15.0 - fix_hour(ra);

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
    fn next_prayer_wraps_past_isya_to_subuh() {
        let p = PrayerTimes { subuh: 260, terbit: 340, dzuhur: 700, ashar: 900, maghrib: 1050, isya: 1120 };
        assert_eq!(p.next_after(600), ("Dzuhur", 700, 100));
        assert_eq!(p.next_after(1200), ("Subuh", 260, 500));
        assert_eq!(format_hhmm(1050), "17:30");
    }
}
