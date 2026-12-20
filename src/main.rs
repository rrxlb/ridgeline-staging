use std::{env, fmt::Write, fs::OpenOptions, io::Write as _, process::ExitCode};

fn poster(theme: &str) -> Option<String> {
    let (title, number, top, horizon, ink, layers, seed) = match theme {
        "dawn" => (
            "First light",
            "01",
            "#f5ae7c",
            "#ffeabe",
            "#432332",
            [
                "#efa277", "#df7657", "#bd5044", "#893846", "#502841", "#271d36",
            ],
            2.0,
        ),
        "dusk" => (
            "Blue hour",
            "02",
            "#241c50",
            "#ee9ba2",
            "#fff2da",
            [
                "#ab799c", "#825f98", "#604e8e", "#3e3978", "#28265a", "#111832",
            ],
            7.0,
        ),
        _ => return None,
    };
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1440 900">
<title>Ridgeline — {title}</title>
<defs><linearGradient id="sky" x2="0" y2="1">
<stop stop-color="{top}"/><stop offset=".62" stop-color="{horizon}"/></linearGradient></defs>
<rect width="1440" height="900" fill="url(#sky)"/>
<circle cx="1060" cy="307" r="143" fill="#fff2cc"/>
<circle cx="1060" cy="307" r="169" fill="none" stroke="#fff2cc" stroke-opacity=".55"/>
"##
    );
    if theme == "dusk" {
        for i in 1..120 {
            let (x, y) = ((i * 613) % 1440, (i * i * 37) % 348);
            if x > 660 || y < 55 {
                writeln!(
                    svg,
                    r##"<circle cx="{x}" cy="{y}" r="1.4" fill="#fff6cf"/>"##
                )
                .unwrap();
            }
        }
    }
    for (i, color) in layers.iter().enumerate() {
        let level = i as f64;
        let phase = seed + level * 4.3;
        write!(svg, r#"<path fill="{color}" d="M0 900"#).unwrap();
        for x in (0..=1440).step_by(3) {
            let t = x as f64 / 1440.0;
            let mut y = 416.0 + 71.0 * level - 65.0 * (t * 7.0 + phase).sin();
            for octave in 0..7 {
                let scale = 2.13_f64.powi(octave);
                y += 31.0 / scale * (t * 19.0 * scale + phase * scale).sin();
            }
            write!(svg, " L{x} {y:.1}").unwrap();
        }
        svg.push_str(" L1440 900 Z\"/>\n");
    }
    write!(
        svg,
        r##"<g fill="{ink}" font-family="Arial, sans-serif">
<path d="M84 104l19-32 10 17 7-11 15 26z"/>
<text x="153" y="102" font-size="23" font-weight="bold" letter-spacing="6">RIDGELINE</text>
<text x="78" y="242" font-size="112" font-weight="bold" letter-spacing="-6">{title}</text>
<g fill="#fff2da" font-family="monospace" font-size="19" letter-spacing="3">
<text x="84" y="834">ALPINE SERIES   /   {number}</text>
<text x="1356" y="834" text-anchor="end">1440 × 900   /   SVG</text>
</g></g></svg>"##
    )
    .unwrap();
    Some(svg)
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [theme, path] = args.as_slice() else {
        return Err("Usage: ridgeline-staging <dawn|dusk> <output.svg>".into());
    };
    let svg = theme
        .to_str()
        .and_then(poster)
        .ok_or("Choose dawn or dusk.")?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|mut file| file.write_all(svg.as_bytes()))
        .map_err(|e| format!("Could not write {path:?}: {e}"))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reproducible_landscapes() {
        for theme in ["dawn", "dusk"] {
            let svg = poster(theme).unwrap();
            assert_eq!(svg, poster(theme).unwrap());
            assert_eq!(svg.matches("<path fill=").count(), 6);
            assert!(svg.ends_with("</svg>"));
        }
    }
    #[test]
    fn palette_selection() {
        assert_ne!(poster("dawn"), poster("dusk"));
        assert!(poster("unknown").is_none());
    }
}
