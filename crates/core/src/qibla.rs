//! Harmony Islamic Center — Qibla Direction & Distance Calculator.
//!
//! Independently authored for Harmony Taskbar. Computes the exact spherical great-circle
//! initial bearing and Haversine distance from any geographic coordinate to the Kaaba
//! in Makkah (21.4225° N, 39.8262° E), while explicitly distinguishing calculated
//! location-based bearings from live compass sensor headings.

use crate::i18n::tr_h;
use std::f64::consts::PI;

/// Geographic coordinates of the Kaaba in Masjid al-Haram, Makkah.
pub const KAABA_LAT: f64 = 21.4225;
pub const KAABA_LON: f64 = 39.8262;
const EARTH_RADIUS_KM: f64 = 6371.0088;

/// Explicitly identifies how the Qibla direction was obtained (never fabricates sensor readings).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QiblaSource {
    /// Approximate bearing computed mathematically from configured latitude/longitude (true North = 0°).
    CalculatedFromCoordinates,
    /// Live magnetic/true heading supplied by an onboard Windows compass sensor.
    DeviceSensorHeading,
}

impl QiblaSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::CalculatedFromCoordinates => tr_h("Calculated bearing from location (True North = 0°)", "اتجاه محسوب من الموقع الجغرافي (الشمال الحقيقي = ٠°)"),
            Self::DeviceSensorHeading => tr_h("Live compass sensor reading", "قراءة مباشرة من مستشعر البوصلة"),
        }
    }
}

/// Result of a Qibla calculation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QiblaInfo {
    /// Clockwise bearing from True North in degrees `[0.0..360.0)`.
    pub bearing_deg: f64,
    /// Great-circle distance to the Kaaba in kilometers.
    pub distance_km: f64,
    /// Whether this reading comes from coordinates or an active hardware compass.
    pub source: QiblaSource,
}

impl QiblaInfo {
    /// 8-point compass direction label (e.g. `SE`, `جنوب شرق`).
    pub fn cardinal(&self) -> &'static str {
        let idx = (((self.bearing_deg + 22.5) / 45.0).floor() as usize) % 8;
        match idx {
            0 => tr_h("N", "شمال"),
            1 => tr_h("NE", "شمال شرق"),
            2 => tr_h("E", "شرق"),
            3 => tr_h("SE", "جنوب شرق"),
            4 => tr_h("S", "جنوب"),
            5 => tr_h("SW", "جنوب غرب"),
            6 => tr_h("W", "غرب"),
            _ => tr_h("NW", "شمال غرب"),
        }
    }
}

/// Compute exact great-circle Qibla bearing (degrees clockwise from True North) and distance in km.
pub fn calculate(lat_deg: f64, lon_deg: f64) -> QiblaInfo {
    let lat1 = lat_deg.clamp(-90.0, 90.0) * PI / 180.0;
    let lon1 = lon_deg.clamp(-180.0, 180.0) * PI / 180.0;
    let lat2 = KAABA_LAT * PI / 180.0;
    let lon2 = KAABA_LON * PI / 180.0;

    let dlon = lon2 - lon1;
    let y = dlon.sin() * lat2.cos();
    let x = lat1.cos() * lat2.sin() - lat1.sin() * lat2.cos() * dlon.cos();
    let bearing_deg = (y.atan2(x) * 180.0 / PI).rem_euclid(360.0);

    let dlat = lat2 - lat1;
    let a = (dlat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().min(1.0).asin();
    let distance_km = EARTH_RADIUS_KM * c;

    QiblaInfo { bearing_deg, distance_km, source: QiblaSource::CalculatedFromCoordinates }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_cities_match_expected_qibla_bearings() {
        // Amman -> Makkah is roughly SSE (~160°)
        let amman = calculate(31.9454, 35.9284);
        assert!((155.0..=166.0).contains(&amman.bearing_deg), "Amman bearing = {}", amman.bearing_deg);
        assert!((1200.0..=1300.0).contains(&amman.distance_km));

        // London -> Makkah is roughly ESE (~119°)
        let london = calculate(51.5074, -0.1278);
        assert!((115.0..=123.0).contains(&london.bearing_deg), "London bearing = {}", london.bearing_deg);

        // New York -> Makkah is roughly ENE (~58°)
        let ny = calculate(40.7128, -74.0060);
        assert!((55.0..=62.0).contains(&ny.bearing_deg), "NY bearing = {}", ny.bearing_deg);

        // Jakarta -> Makkah is roughly WNW (~295°)
        let jakarta = calculate(-6.2088, 106.8456);
        assert!((292.0..=298.0).contains(&jakarta.bearing_deg), "Jakarta bearing = {}", jakarta.bearing_deg);
    }

    #[test]
    fn makkah_distance_is_zero() {
        let m = calculate(KAABA_LAT, KAABA_LON);
        assert!(m.distance_km < 0.01);
        assert_eq!(m.source, QiblaSource::CalculatedFromCoordinates);
    }
}
