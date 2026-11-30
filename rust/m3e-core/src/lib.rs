//! The first slice of the progressive Rust migration: thumbnail SVG generation.
//! It owns only pure geometry and string building. The palette and widget geometry are still
//! computed in TypeScript and passed in as JSON, so this stays a drop-in replacement.

use serde::Deserialize;
use serde_json::{json, Value};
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

/* ---------- app event logic planner (slice 2) ---------- */

use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Deserialize, Clone)]
struct Variable {
    id: String,
    name: String,
    #[serde(rename = "type", default)]
    kind: String,
}

#[derive(Debug, Deserialize, Clone)]
struct LogicNode {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    state: HashMap<String, Value>,
}

#[derive(Debug, Deserialize, Clone)]
struct Wire {
    from: String,
    #[serde(rename = "fromPort")]
    from_port: String,
    to: String,
    #[serde(rename = "toPort")]
    to_port: String,
}

#[derive(Debug, Deserialize, Clone)]
struct LogicGraphInput {
    nodes: Vec<LogicNode>,
    connections: Vec<Wire>,
    variables: Vec<Variable>,
}

#[derive(Debug, Deserialize, Clone)]
struct LogicEventInput {
    #[serde(rename = "type")]
    kind: String,
    #[serde(rename = "widgetId", default)]
    widget_id: Option<String>,
    #[serde(rename = "frameId", default)]
    frame_id: Option<String>,
    #[serde(default)]
    value: Option<Value>,
}

/// JavaScript's String(value) for the JSON values the canvas stores.
fn js_string(value: Option<&Value>) -> String {
    match value {
        None => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Null) => "null".into(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

fn js_bool(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

fn js_number(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::Bool(b)) => {
            if *b { 1.0 } else { 0.0 }
        }
        Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    }
}

fn state<'a>(node: &'a LogicNode, key: &str) -> Option<&'a Value> {
    node.state.get(key)
}

fn trigger_event(kind: &str) -> Option<&'static str> {
    match kind {
        "onTap" => Some("tap"),
        "onScreenLoad" => Some("screenLoad"),
        "onValueChange" => Some("valueChange"),
        "onMediaComplete" => Some("mediaComplete"),
        _ => None,
    }
}

fn compare_values(left: &str, op: &str, right: &str) -> bool {
    match op {
        "!=" => left != right,
        ">" => js_number(Some(&Value::String(left.into()))) > js_number(Some(&Value::String(right.into()))),
        "<" => js_number(Some(&Value::String(left.into()))) < js_number(Some(&Value::String(right.into()))),
        "contains" => left.contains(right),
        "isEmpty" => left.trim().is_empty(),
        _ => left == right,
    }
}

/// Walks the graph and returns the ordered steps with the actions the UI runtime must apply.
/// Side effects stay in TypeScript; this function is pure and deterministic.
#[wasm_bindgen]
pub fn plan_logic(graph_json: &str, event_json: &str, variables_json: &str) -> String {
    let graph: LogicGraphInput = match serde_json::from_str(graph_json) {
        Ok(g) => g,
        Err(_) => return "[]".into(),
    };
    let event: LogicEventInput = match serde_json::from_str(event_json) {
        Ok(e) => e,
        Err(_) => return "[]".into(),
    };
    let mut variables: HashMap<String, Value> = serde_json::from_str(variables_json).unwrap_or_default();

    let name_of = |id: &str| -> String {
        graph
            .variables
            .iter()
            .find(|v| v.id == id)
            .map(|v| v.name.clone())
            .unwrap_or_else(|| id.to_string())
    };
    let read = |vars: &HashMap<String, Value>, id: &str| -> Option<Value> {
        vars.get(id).cloned().or_else(|| vars.get(&name_of(id)).cloned())
    };

    let starts: Vec<String> = graph
        .nodes
        .iter()
        .filter(|node| {
            if trigger_event(&node.kind) != Some(event.kind.as_str()) {
                return false;
            }
            let target = js_string(state(node, "widgetId").or_else(|| state(node, "frameId")));
            target.is_empty()
                || event.widget_id.as_deref() == Some(target.as_str())
                || event.frame_id.as_deref() == Some(target.as_str())
        })
        .map(|node| node.id.clone())
        .collect();

    let mut queue: VecDeque<(String, String, Option<Value>)> = starts
        .into_iter()
        .map(|id| (id, "next".to_string(), event.value.clone()))
        .collect();
    let mut visited: HashSet<String> = HashSet::new();
    let mut steps: Vec<Value> = Vec::new();

    while let Some((node_id, port, value)) = queue.pop_front() {
        let node = match graph.nodes.iter().find(|n| n.id == node_id) {
            Some(n) => n,
            None => continue,
        };
        let visit_key = format!("{}:{}", node.id, port);
        if !visited.insert(visit_key) {
            continue;
        }
        let mut outgoing = if port == "value" { "value" } else { "next" };
        let mut detail = String::new();
        let mut action: Value = json!({"kind": "none"});

        match node.kind.as_str() {
            "onTap" | "onScreenLoad" | "onMediaComplete" => {
                detail = format!("{} → {}", node.kind, port);
            }
            "onValueChange" => {
                detail = format!("value {}", js_string(value.as_ref()));
            }
            "ifCondition" => {
                let id = js_string(state(node, "variableId"));
                let variable = name_of(&id);
                let left = value
                    .clone()
                    .or_else(|| read(&variables, &id))
                    .unwrap_or(Value::String(String::new()));
                let op = js_string(state(node, "op"));
                let op = if op.is_empty() { "==".to_string() } else { op };
                let right = js_string(state(node, "compare"));
                let left_text = js_string(Some(&left));
                let result = compare_values(&left_text, &op, &right);
                outgoing = if result { "true" } else { "false" };
                detail = format!("{} {} {} → {}", variable, op, right, outgoing);
            }
            "setVariable" => {
                let id = js_string(state(node, "variableId"));
                let current = read(&variables, &id);
                let kind = js_string(state(node, "action"));
                let next: Value = match kind.as_str() {
                    "toggle" => Value::Bool(!js_bool(current.as_ref())),
                    "increment" => json!(js_number(current.as_ref()) + 1.0),
                    "decrement" => json!(js_number(current.as_ref()) - 1.0),
                    _ => {
                        let text = js_string(state(node, "value"));
                        let var_type = graph
                            .variables
                            .iter()
                            .find(|v| v.id == id)
                            .map(|v| v.kind.as_str())
                            .unwrap_or("string");
                        match var_type {
                            "boolean" => Value::Bool(text == "true"),
                            "number" => json!(text.parse::<f64>().unwrap_or(0.0)),
                            _ => Value::String(text),
                        }
                    }
                };
                variables.insert(id.clone(), next.clone());
                action = json!({"kind": "setVariable", "id": id, "value": next});
                detail = format!("{} = {}", name_of(&id), js_string(Some(&next)));
            }
            "delay" => {
                let raw = js_number(state(node, "durationMs"));
                let ms = if raw <= 0.0 { 0 } else { raw as u64 };
                action = json!({"kind": "wait", "ms": ms});
                detail = format!("wait {}ms", ms);
            }
            "navigate" => {
                let target = js_string(state(node, "target"));
                let transition = js_string(state(node, "transition"));
                let transition = if transition.is_empty() { "fade".to_string() } else { transition };
                action = json!({"kind": "navigate", "target": target, "transition": transition});
                detail = format!("navigate {}", js_string(state(node, "target")));
            }
            "showFeedback" => {
                let message = js_string(state(node, "message"));
                let dialog = js_string(state(node, "kind")) == "dialog";
                action = json!({"kind": "feedback", "message": message, "dialog": dialog});
                detail = format!("feedback: {}", js_string(state(node, "message")));
            }
            "controlMedia" => {
                let widget_id = js_string(state(node, "widgetId"));
                let command = js_string(state(node, "command"));
                let command = if command.is_empty() { "toggle".to_string() } else { command };
                action = json!({"kind": "controlMedia", "widgetId": widget_id, "command": command});
                detail = format!("media {}", js_string(state(node, "command")));
            }
            "mutateWidget" => {
                let widget_id = js_string(state(node, "widgetId"));
                let mutation = js_string(state(node, "action"));
                let mutation = if mutation.is_empty() { "show".to_string() } else { mutation };
                action = json!({
                    "kind": "mutateWidget",
                    "widgetId": widget_id,
                    "action": mutation,
                    "value": value,
                });
                detail = format!("widget {}", js_string(state(node, "action")));
            }
            _ => {}
        }
        steps.push(json!({
            "nodeId": node.id,
            "type": node.kind,
            "detail": detail,
            "action": action,
        }));
        for wire in graph.connections.iter().filter(|w| w.from == node.id && w.from_port == outgoing) {
            let next_port = if wire.to_port == "value" { "value" } else { "next" };
            queue.push_back((wire.to.clone(), next_port.to_string(), value.clone()));
        }
    }
    serde_json::to_string(&steps).unwrap_or_else(|_| "[]".into())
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

    #[test]
    fn a_tap_walks_the_wired_chain() {
        let graph = r##"{"version":1,"variables":[{"id":"v1","name":"cartCount","type":"number","initialValue":0}],"nodes":[{"id":"tap","type":"onTap","x":0,"y":0,"state":{"widgetId":"btn"}},{"id":"set","type":"setVariable","x":1,"y":0,"state":{"variableId":"v1","action":"increment","value":"1"}},{"id":"nav","type":"navigate","x":2,"y":0,"state":{"target":"home","transition":"fade"}}],"connections":[{"id":"a","from":"tap","fromPort":"next","to":"set","toPort":"event"},{"id":"b","from":"set","fromPort":"next","to":"nav","toPort":"event"}]}"##;
        let event = r##"{"type":"tap","widgetId":"btn"}"##;
        let steps: Value = serde_json::from_str(&plan_logic(graph, event, r##"{"v1":0}"##)).unwrap();
        let steps = steps.as_array().unwrap();
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[0]["nodeId"], "tap");
        assert_eq!(steps[1]["action"]["kind"], "setVariable");
        assert_eq!(steps[2]["action"]["kind"], "navigate");
        assert_eq!(steps[2]["action"]["target"], "home");
    }

    #[test]
    fn a_trigger_bound_to_another_widget_does_not_fire() {
        let graph = r##"{"version":1,"variables":[],"nodes":[{"id":"tap","type":"onTap","x":0,"y":0,"state":{"widgetId":"btn"}}],"connections":[]}"##;
        assert_eq!(plan_logic(graph, r##"{"type":"tap","widgetId":"other"}"##, "{}"), "[]");
    }
}
