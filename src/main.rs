use ara1011::core::{checklist_text_en, demo_conditions, guide, reason_text_en, Conditions};
use ara1011::grafico::grafico_svg;
use ara1011::json::parse_conditions;
use ara1011::web::serve;
use std::process::exit;

fn print_guidance(c: &Conditions) {
    let g = guide(c);
    println!(
        "{}: wind {:.0} km/h · waves {:.1} m · current {:.1} kn · visibility {:.1} km · water {:.0} °C · experience {:.0} yr",
        c.activity, c.wind_kmh, c.wave_m, c.current_knots, c.visibility_km, c.water_temp_c, c.experience_years
    );
    println!("score {:.1} · verdict: {}", g.score, g.verdict.to_uppercase());
    for r in &g.reasons {
        println!("  - {}", reason_text_en(r));
    }
    println!("checklist:");
    for item in &g.checklist {
        println!("  [ ] {}", checklist_text_en(item));
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    // --lang accepted; CLI text is English (primary), UI/READMEs cover EN/PT/ES.
    let mut args: Vec<String> = Vec::new();
    let mut skip = false;
    for a in raw {
        if skip {
            skip = false;
        } else if a == "--lang" {
            skip = true;
        } else {
            args.push(a);
        }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1011 1.0.0"),
        "demo" => {
            println!("ARA 1011 — Ocean Guide · demo (fictional conditions, 2026-12-17)");
            print_guidance(&demo_conditions());
        }
        "guide" | "orientar" => {
            let path = match args.get(1) {
                Some(p) => p,
                None => {
                    eprintln!("usage: ara1011 guide <file.json>");
                    exit(2);
                }
            };
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("{}", e);
                exit(1);
            });
            match parse_conditions(&text) {
                Some(c) => print_guidance(&c),
                None => {
                    eprintln!("expected conditions JSON (activity, windKmh, waveM, currentKnots, visibilityKm, waterTempC)");
                    exit(1);
                }
            }
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, grafico_svg()).unwrap_or_else(|e| {
                eprintln!("{}", e);
                exit(1);
            });
            println!("wrote {}", out);
        }
        "serve" => {
            if let Err(e) = serve() {
                eprintln!("{}", e);
                exit(1);
            }
        }
        _ => {
            eprintln!("commands: demo | guide <file.json> | grafico [out.svg] | serve | --version");
            exit(2);
        }
    }
}
