//! The first slice of the progressive Rust migration: thumbnail SVG generation.
//! It owns only pure geometry and string building. The palette and widget geometry are still
//! computed in TypeScript and passed in as JSON, so this stays a drop-in replacement.

use serde::Deserialize;
use wasm_bindgen::prelude::*;

const PHONE_W: f64 = 412.0;
const PHONE_H: f64 = 892.0;
const PAD: f64 = 12.0;

#[derive(Debug, Deserialize, Clone)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Debug, Deserialize, Clone)]
struct ItemRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    fill: String,
    opacity: String,
}

#[derive(Debug, Deserialize, Clone)]
struct Colors {
    surface: String,
    container: String,
    outline: String,
    #[allow(dead_code)]
    primary: String,
    /* sent as secondaryContainer by TypeScript; unused here but kept for future tones */
    #[allow(dead_code)]
    #[serde(default, rename = "secondaryContainer")]
    secondary_container: String,
    #[allow(dead_code)]
    #[serde(default)]
    high: String,
}

#[derive(Debug, Deserialize, Clone)]
struct Input {
    frames: Vec<Rect>,
    items: Vec<ItemRect>,
    colors: Colors,
    w: u32,
    h: u32,
}

/// One decimal place, rounded away from zero the way JavaScript's toFixed(1) does.
fn f1(value: f64) -> String {
    let rounded = (value * 10.0).round() / 10.0;
    format!("{:.1}", rounded)
}

fn build_svg(input: &Input) -> String {
    let mut l = f64::INFINITY;
    let mut r = f64::NEG_INFINITY;
    let mut t = f64::INFINITY;
    let mut b = f64::NEG_INFINITY;
    for frame in &input.frames {
        l = l.min(frame.x);
        t = t.min(frame.y);
        r = r.max(frame.x + frame.w);
        b = b.max(frame.y + frame.h);
    }
    if !l.is_finite() {
        l = 0.0;
        r = PHONE_W;
        t = 0.0;
        b = PHONE_H;
    }
    let world_w = (r - l).max(1.0);
    let world_h = (b - t).max(1.0);
    let width = input.w as f64;
    let height = input.h as f64;
    let scale = ((width - 2.0 * PAD) / world_w).min((height - 2.0 * PAD) / world_h);
    let ox = (width - world_w * scale) / 2.0;
    let oy = (height - world_h * scale) / 2.0;
    let x = |value: f64| (value - l) * scale + ox;
    let y = |value: f64| (value - t) * scale + oy;

    let mut parts = String::new();
    for frame in &input.frames {
        let fw = frame.w * scale;
        let fh = frame.h * scale;
        parts.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            f1(x(frame.x)),
            f1(y(frame.y)),
            f1(fw.max(2.0)),
            f1(fh.max(2.0)),
            f1((fw / 8.0).min(12.0)),
            input.colors.container,
            input.colors.outline,
        ));
    }
    for item in &input.items {
        parts.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\" opacity=\"{}\"/>",
            f1(x(item.x)),
            f1(y(item.y)),
            f1((item.w * scale).max(2.0)),
            f1((item.h * scale).max(2.0)),
            f1(((item.h * scale) / 2.0).min(4.0)),
            item.fill,
            item.opacity,
        ));
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\" role=\"img\"><rect width=\"{}\" height=\"{}\" fill=\"{}\"/>{}</svg>",
        input.w, input.h, input.w, input.h, input.w, input.h, input.colors.surface, parts,
    )
}

/// Entry point called from TypeScript. Takes one JSON string to keep the WASM ABI simple.
#[wasm_bindgen]
pub fn thumbnail_svg(input_json: &str) -> String {
    match serde_json::from_str::<Input>(input_json) {
        Ok(input) => build_svg(&input),
        Err(_) => build_svg(&Input {
            frames: vec![],
            items: vec![],
            colors: Colors {
                surface: "#FFFBFE".into(),
                container: "#F3EDF7".into(),
                outline: "#CAC4D0".into(),
                primary: "#6750A4".into(),
                secondary_container: "#E7E0EC".into(),
                high: "#E6E0E9".into(),
            },
            w: 320,
            h: 200,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_canvas_uses_the_phone_fallback() {
        let json = r##"{"frames":[],"items":[],"colors":{"surface":"#FFFBFE","container":"#F3EDF7","outline":"#CAC4D0","primary":"#6750A4","secondary_container":"#E7E0EC","high":"#E6E0E9"},"w":320,"h":200}"##;
        let svg = thumbnail_svg(json);
        assert!(svg.contains("width=\"320\" height=\"200\""));
        assert!(svg.contains("fill=\"#FFFBFE\""));
        /* with no screen, only the background is painted */
        assert!(!svg.contains("stroke="));
    }

    #[test]
    fn a_frame_and_an_item_are_drawn_in_the_scheme_colors() {
        let json = r##"{"frames":[{"x":0,"y":0,"w":412,"h":892}],"items":[{"x":16,"y":96,"w":380,"h":56,"fill":"#6750A4","opacity":"1"}],"colors":{"surface":"#FFFBFE","container":"#F3EDF7","outline":"#CAC4D0","primary":"#6750A4","secondary_container":"#E7E0EC","high":"#E6E0E9"},"w":320,"h":200}"##;
        let svg = thumbnail_svg(json);
        assert!(svg.contains("stroke=\"#CAC4D0\""));
        assert!(svg.contains("fill=\"#6750A4\" opacity=\"1\""));
    }
}
