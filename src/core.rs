//! Ocean Guide core: suitability of sea conditions per activity.
//! Simple, auditable penalty formulas — every point lost has a named reason.

#[derive(Debug, Clone)]
pub struct Conditions {
    pub activity: String, // fishing | diving | conservation | navigation
    pub wind_kmh: f64,
    pub wave_m: f64,
    pub current_knots: f64,
    pub visibility_km: f64,
    pub water_temp_c: f64,
    pub experience_years: f64,
}

#[derive(Debug, Clone)]
pub struct Guidance {
    pub activity: String,
    pub score: f64,        // 0-100 suitability
    pub verdict: String,   // go | caution | no-go
    pub reasons: Vec<String>,   // codes, translated by the UI
    pub checklist: Vec<String>, // codes
}

pub const ACTIVITIES: [&str; 4] = ["fishing", "diving", "conservation", "navigation"];

fn clamp(v: f64) -> f64 {
    (v.clamp(0.0, 100.0) * 10.0).round() / 10.0
}

/// Per-activity tolerance: (wind, wave, current, min visibility, min temp)
fn tolerance(activity: &str) -> (f64, f64, f64, f64, f64) {
    match activity {
        "diving" => (25.0, 1.2, 1.0, 0.05, 16.0),
        "fishing" => (35.0, 2.0, 2.0, 1.0, 10.0),
        "conservation" => (30.0, 1.6, 1.5, 0.5, 12.0),
        _ => (45.0, 2.8, 3.0, 2.0, 8.0), // navigation
    }
}

pub fn guide(c: &Conditions) -> Guidance {
    let (wind_max, wave_max, current_max, vis_min, temp_min) = tolerance(&c.activity);
    let mut score = 100.0;
    let mut reasons: Vec<String> = Vec::new();
    if c.wind_kmh > wind_max {
        score -= (c.wind_kmh - wind_max) * 1.6;
        reasons.push("strongWind".into());
    } else if c.wind_kmh > wind_max * 0.75 {
        score -= 8.0;
        reasons.push("freshWind".into());
    }
    if c.wave_m > wave_max {
        score -= (c.wave_m - wave_max) * 22.0;
        reasons.push("highWaves".into());
    } else if c.wave_m > wave_max * 0.75 {
        score -= 8.0;
        reasons.push("moderateWaves".into());
    }
    if c.current_knots > current_max {
        score -= (c.current_knots - current_max) * 18.0;
        reasons.push("strongCurrent".into());
    }
    if c.visibility_km < vis_min {
        score -= 25.0;
        reasons.push("lowVisibility".into());
    }
    if c.water_temp_c < temp_min {
        score -= (temp_min - c.water_temp_c) * 3.0;
        reasons.push("coldWater".into());
    }
    if c.experience_years < 1.0 {
        score -= 10.0;
        reasons.push("lowExperience".into());
    } else if c.experience_years >= 5.0 {
        score += 5.0;
    }
    let score = clamp(score);
    let verdict = if score >= 70.0 {
        "go"
    } else if score >= 45.0 {
        "caution"
    } else {
        "no-go"
    }
    .to_string();
    if reasons.is_empty() {
        reasons.push("conditionsFine".into());
    }
    let mut checklist: Vec<String> = vec!["checkForecast".into(), "tellSomeone".into(), "lifeJacket".into()];
    match c.activity.as_str() {
        "diving" => checklist.extend(["divePlan".into(), "buddyCheck".into(), "surfaceMarker".into()]),
        "fishing" => checklist.extend(["licence".into(), "sizeLimits".into(), "noProtectedArea".into()]),
        "conservation" => checklist.extend(["permit".into(), "noTouchWildlife".into(), "recordData".into()]),
        _ => checklist.extend(["charts".into(), "fuelReserve".into(), "radioCheck".into()]),
    }
    if verdict != "go" {
        checklist.push("considerPostponing".into());
    }
    Guidance { activity: c.activity.clone(), score, verdict, reasons, checklist }
}

pub fn demo_conditions() -> Conditions {
    Conditions {
        activity: "diving".into(),
        wind_kmh: 20.0,
        wave_m: 1.0,
        current_knots: 0.6,
        visibility_km: 8.0,
        water_temp_c: 24.0,
        experience_years: 3.0,
    }
}

pub fn reason_text_en(code: &str) -> &'static str {
    match code {
        "strongWind" => "Wind above the comfortable limit for this activity",
        "freshWind" => "Fresh wind — near the limit",
        "highWaves" => "Waves above the limit for this activity",
        "moderateWaves" => "Moderate waves — near the limit",
        "strongCurrent" => "Current stronger than advisable",
        "lowVisibility" => "Visibility below the safe minimum",
        "coldWater" => "Cold water — thermal protection matters",
        "lowExperience" => "Little experience — go with someone seasoned",
        "conditionsFine" => "Conditions within comfortable limits",
        _ => "Unknown",
    }
}

pub fn checklist_text_en(code: &str) -> &'static str {
    match code {
        "checkForecast" => "Check the official marine forecast and warnings",
        "tellSomeone" => "Tell someone ashore your plan and return time",
        "lifeJacket" => "Life jacket / flotation for everyone aboard",
        "divePlan" => "Dive plan: depth, time, gas, abort signals",
        "buddyCheck" => "Buddy check before entering the water",
        "surfaceMarker" => "Surface marker buoy and boat cover",
        "licence" => "Valid fishing licence for everyone fishing",
        "sizeLimits" => "Respect minimum sizes and closed seasons",
        "noProtectedArea" => "Confirm you are outside protected/no-take areas",
        "permit" => "Research/conservation permit in hand",
        "noTouchWildlife" => "Observe wildlife without touching or chasing",
        "recordData" => "Record data and photos with location/time",
        "charts" => "Updated charts and known hazards on the route",
        "fuelReserve" => "Fuel reserve of at least one third",
        "radioCheck" => "VHF radio check and emergency contacts",
        "considerPostponing" => "Seriously consider postponing or choosing a sheltered spot",
        _ => "Unknown",
    }
}
