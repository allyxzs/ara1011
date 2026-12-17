//! Minimal flat-JSON extraction (string/number fields) — no external crates.
use crate::core::Conditions;

fn find_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let start = text.find(&needle)? + needle.len();
    let rest = text[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    Some(rest)
}

pub fn get_string(text: &str, key: &str) -> Option<String> {
    let rest = find_value(text, key)?;
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

pub fn get_number(text: &str, key: &str) -> Option<f64> {
    let rest = find_value(text, key)?;
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

pub fn parse_conditions(text: &str) -> Option<Conditions> {
    Some(Conditions {
        activity: get_string(text, "activity")?,
        wind_kmh: get_number(text, "windKmh")?,
        wave_m: get_number(text, "waveM")?,
        current_knots: get_number(text, "currentKnots")?,
        visibility_km: get_number(text, "visibilityKm")?,
        water_temp_c: get_number(text, "waterTempC")?,
        experience_years: get_number(text, "experienceYears").unwrap_or(0.0),
    })
}

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
