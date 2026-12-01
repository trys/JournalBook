//! Preset personal-statistic questions (port of `getPresetQuestions`).

use serde_json::{Value, json};

use crate::store::{Notes, TrackingQuestion, TrackingSettings, new_id, now_ms};

pub const PRESETS: [(&str, &str); 12] = [
    ("Sleep tracking", "sleep"),
    ("Medicine log", "medicine"),
    ("Panic attack", "panic"),
    ("Musical instrument", "musical"),
    ("Running", "running"),
    ("Asthma log", "asthma"),
    ("Mood", "mood"),
    ("Discomfort", "discomfort"),
    ("Workout", "workout"),
    ("Custom numerical", "number"),
    ("Custom choices", "choices"),
    ("Yes/No switch", "tickbox"),
];

struct Spec {
    title: &'static str,
    kind: &'static str,
    notes: Notes,
    widget: &'static str,
    calc: &'static str,
    default: Value,
    options: Option<&'static [&'static str]>,
    range: Option<(f64, f64)>,
}

fn n(title: &'static str, widget: &'static str, calc: &'static str, notes: Notes) -> Spec {
    Spec { title, kind: "number", notes, widget, calc, default: Value::Null, options: None, range: None }
}

fn o(title: &'static str, widget: &'static str, calc: &'static str, notes: Notes, options: Option<&'static [&'static str]>) -> Spec {
    Spec { title, kind: "options", notes, widget, calc, default: json!([]), options, range: None }
}

fn yes() -> Notes {
    Notes::Flag(true)
}
fn no() -> Notes {
    Notes::Flag(false)
}
fn label(s: &str) -> Notes {
    Notes::Label(s.into())
}

fn specs(preset: &str) -> Vec<Spec> {
    match preset {
        "sleep" => vec![
            n("How did you sleep?", "star", "average", yes()),
            n("How many hours did you sleep for?", "number", "average", no()),
        ],
        "medicine" => vec![o("Have you taken your antibiotics?", "checkbox", "", yes(), Some(&["9am", "1pm", "5pm"]))],
        "panic" => vec![o("Did you have a panic attack today?", "lightswitch", "count", label("What happened?"), None)],
        "musical" => vec![n("How long did you practice your guitar for? (mins)", "number", "total", label("What did you work on?"))],
        "running" => vec![
            n("How far did you run today? (km)", "number", "total", no()),
            n("How long did you run for? (mins)", "number", "total", yes()),
        ],
        "asthma" => vec![
            n("How many inhaler puffs did you require?", "plus", "average", no()),
            o("Did you have an asthma attack today?", "lightswitch", "count", label("What happened?"), None),
        ],
        "mood" => vec![Spec { range: Some((1.0, 10.0)), ..n("Rate your mood today", "range", "average", yes()) }],
        "discomfort" => vec![Spec {
            range: Some((1.0, 10.0)),
            ..n("Rate your level of pain/discomfort today", "range", "average", yes())
        }],
        "workout" => vec![
            n("How long did you work out for? (mins)", "number", "average", no()),
            o("What did you work on?", "select", "", yes(), Some(&["Endurance", "Strength", "Balance", "Flexibility"])),
        ],
        "number" => vec![n("Custom question", "number", "total", yes())],
        "choices" => vec![o("Custom question", "select", "", yes(), Some(&["Custom option"]))],
        "tickbox" => vec![o("Custom question", "lightswitch", "count", yes(), None)],
        _ => vec![],
    }
}

/// Fresh questions (new ids, shared group id) for a preset key.
pub fn preset_questions(preset: &str) -> Vec<TrackingQuestion> {
    let group = new_id();
    let now = now_ms();
    specs(preset)
        .into_iter()
        .enumerate()
        .map(|(i, s)| TrackingQuestion {
            id: new_id(),
            group_id: group.clone(),
            title: s.title.into(),
            priority: 0.0,
            kind: s.kind.into(),
            created_at: now + i as f64,
            expiry_date: Value::Null,
            notes: s.notes,
            status: "live".into(),
            settings: TrackingSettings {
                kind: s.widget.into(),
                calculation: s.calc.into(),
                default: s.default,
                options: s.options.map(|o| o.iter().map(|x| x.to_string()).collect()),
                min: s.range.map(|r| r.0),
                max: s.range.map(|r| r.1),
                step: None,
            },
        })
        .collect()
}
