use ara1011::core::{demo_conditions, guide, Conditions, ACTIVITIES};
use ara1011::grafico::grafico_svg;
use ara1011::json::parse_conditions;
use ara1011::pagina::PAGINA_HTML;
use ara1011::web::{handle, PORTA};
use std::collections::BTreeSet;

fn rough(activity: &str) -> Conditions {
    Conditions {
        activity: activity.into(),
        wind_kmh: 70.0,
        wave_m: 4.0,
        current_knots: 3.5,
        visibility_km: 0.2,
        water_temp_c: 10.0,
        experience_years: 0.0,
    }
}

#[test]
fn demo_is_go_and_rough_sea_is_no_go() {
    let g = guide(&demo_conditions());
    assert_eq!(g.verdict, "go");
    assert!(g.score >= 70.0 && g.score <= 100.0);
    for act in ACTIVITIES {
        let g = guide(&rough(act));
        assert_eq!(g.verdict, "no-go", "{} should be no-go", act);
        assert!(g.checklist.iter().any(|c| c == "considerPostponing"));
        assert!(!g.reasons.is_empty());
    }
}

#[test]
fn same_sea_different_activities() {
    // 2 m waves: fine-ish for navigation, too much for diving.
    let mut c = demo_conditions();
    c.wave_m = 2.0;
    c.activity = "diving".into();
    let dive = guide(&c);
    c.activity = "navigation".into();
    let nav = guide(&c);
    assert!(nav.score > dive.score);
    assert!(dive.reasons.iter().any(|r| r == "highWaves"));
}

#[test]
fn grafico_deterministic() {
    let svg = grafico_svg();
    assert!(svg.starts_with("<svg"));
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("Diving"));
}

#[test]
fn api_routes() {
    assert_eq!(PORTA, 10110);
    let (status, _, body) = handle("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"agente\":\"ara1011\"") && body.contains("\"porta\":10110"));
    let (status, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(status, 200);
    assert!(body.contains("\"verdict\":\"go\""));
    let payload = r#"{"activity":"fishing","windKmh":60,"waveM":3.5,"currentKnots":2.5,"visibilityKm":0.5,"waterTempC":20,"experienceYears":1}"#;
    let (status, _, body) = handle("POST", "/api/guide", payload);
    assert_eq!(status, 200);
    assert!(body.contains("no-go") || body.contains("caution"));
    let (status, _, _) = handle("POST", "/api/guide", "{}");
    assert_eq!(status, 400);
    assert!(parse_conditions(payload).is_some());
}

#[test]
fn trilingual_page_and_readmes() {
    let mut sets: Vec<BTreeSet<String>> = Vec::new();
    for lang in ["en", "pt", "es"] {
        let start = PAGINA_HTML
            .find(&format!("\"{}\":{{", lang))
            .unwrap_or_else(|| panic!("missing {} dictionary", lang));
        let rest = &PAGINA_HTML[start..];
        let end = rest.find('}').unwrap();
        let block = &rest[..end];
        let mut keys = BTreeSet::new();
        for part in block.split('"') {
            // keys are followed by '":' in the source; collect candidates then filter below
            let _ = part;
        }
        // simpler: scan for "key":
        let bytes: Vec<char> = block.chars().collect();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == '"' {
                let mut j = i + 1;
                while j < bytes.len() && bytes[j] != '"' {
                    j += 1;
                }
                if j + 1 < bytes.len() && bytes[j + 1] == ':' {
                    let key: String = bytes[i + 1..j].iter().collect();
                    if key.chars().all(|c| c.is_ascii_alphabetic() || c == '-') {
                        keys.insert(key);
                    }
                }
                i = j + 1;
            } else {
                i += 1;
            }
        }
        keys.remove(lang);
        sets.push(keys);
    }
    assert_eq!(sets[0], sets[1], "en/pt dictionary keys differ");
    assert_eq!(sets[0], sets[2], "en/es dictionary keys differ");
    for want in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1011-lang"] {
        assert!(PAGINA_HTML.contains(want), "page missing {}", want);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} missing {}", f, link);
        }
    }
}
