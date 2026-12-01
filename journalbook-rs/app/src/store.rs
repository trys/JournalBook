//! App data model + persistence.
//!
//! The model mirrors the original JournalBook IndexedDB stores so that the
//! backup JSON format stays compatible both ways:
//! `{ questions, entries, highlights, settings, trackingEntries, trackingQuestions }`.
//!
//! Everything lives in one `RwSignal<Data>`; each table is persisted to
//! `localStorage` (debounced) under `journalbook.<table>`. Data never leaves
//! the device.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use leptos::prelude::*;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::dates;

/* ========================================================== */
/*                         MODEL                              */
/* ========================================================== */

fn null_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

fn live() -> String {
    "live".into()
}

pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub slug: String,
    #[serde(default, deserialize_with = "null_default")]
    pub text: String,
    #[serde(default = "live")]
    pub status: String,
    #[serde(default, deserialize_with = "null_default")]
    pub created_at: f64,
}

impl Question {
    pub fn is_live(&self) -> bool {
        self.status == "live"
    }
}

/// `notes` on a tracking question: `false`, `true` or a custom label.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Notes {
    Flag(bool),
    Label(String),
}

impl Default for Notes {
    fn default() -> Self {
        Notes::Flag(false)
    }
}

impl Notes {
    pub fn enabled(&self) -> bool {
        matches!(self, Notes::Flag(true) | Notes::Label(_))
    }
    pub fn custom_label(&self) -> Option<&str> {
        match self {
            Notes::Label(s) => Some(s),
            _ => None,
        }
    }
    pub fn label(&self) -> String {
        self.custom_label().unwrap_or("Additional notes").to_string()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackingSettings {
    /// number | plus | star | range | select | checkbox | radio | lightswitch
    #[serde(rename = "type")]
    pub kind: String,
    /// total | average | count | ""
    #[serde(default, deserialize_with = "null_default")]
    pub calculation: String,
    #[serde(default)]
    pub default: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackingQuestion {
    pub id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub group_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub title: String,
    #[serde(default, deserialize_with = "null_default")]
    pub priority: f64,
    /// number | options
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, deserialize_with = "null_default")]
    pub created_at: f64,
    #[serde(default)]
    pub expiry_date: Value,
    #[serde(default, deserialize_with = "null_default")]
    pub notes: Notes,
    #[serde(default = "live")]
    pub status: String,
    pub settings: TrackingSettings,
}

impl TrackingQuestion {
    pub fn is_live(&self) -> bool {
        self.status == "live"
    }
    pub fn options(&self) -> Vec<String> {
        self.settings.options.clone().unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackingEntry {
    pub id: String,
    pub question_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub created_at: f64,
    pub date_string: String,
    #[serde(default)]
    pub value: Value,
    #[serde(default, deserialize_with = "null_default")]
    pub notes: String,
}

/// Port of `isAnswerValid`: arrays need at least one truthy item, null is empty.
pub fn is_value_set(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Array(items) => items.iter().any(|x| match x {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::String(s) => !s.is_empty(),
            Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
            _ => true,
        }),
        _ => true,
    }
}

pub fn value_f64(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

pub fn value_strings(v: &Value) -> Vec<String> {
    match v {
        Value::Array(items) => items.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
        Value::String(s) => vec![s.clone()],
        _ => vec![],
    }
}

pub fn num(v: f64) -> Value {
    serde_json::Number::from_f64(v).map(Value::Number).unwrap_or(Value::Null)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Data {
    #[serde(default)]
    pub questions: BTreeMap<String, Question>,
    #[serde(default)]
    pub entries: BTreeMap<String, String>,
    #[serde(default)]
    pub highlights: BTreeSet<String>,
    #[serde(default)]
    pub settings: BTreeMap<String, Value>,
    #[serde(default)]
    pub tracking_entries: BTreeMap<String, TrackingEntry>,
    #[serde(default)]
    pub tracking_questions: BTreeMap<String, TrackingQuestion>,
}

impl Data {
    pub fn questions_sorted(&self) -> Vec<Question> {
        let mut v: Vec<_> = self.questions.values().cloned().collect();
        v.sort_by(|a, b| a.created_at.total_cmp(&b.created_at));
        v
    }

    pub fn tracking_questions_sorted(&self) -> Vec<TrackingQuestion> {
        let mut v: Vec<_> = self.tracking_questions.values().cloned().collect();
        v.sort_by(|a, b| a.created_at.total_cmp(&b.created_at));
        v
    }

    pub fn entry(&self, date_key: &str, slug: &str) -> String {
        self.entries.get(&format!("{date_key}_{slug}")).cloned().unwrap_or_default()
    }

    pub fn tracking_entry(&self, date_key: &str, qid: &str) -> Option<TrackingEntry> {
        self.tracking_entries.get(&format!("{date_key}_{qid}")).cloned()
    }

    pub fn setting(&self, key: &str) -> String {
        self.settings.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string()
    }

    /// Sorted `YYYYMMDD` keys that have a valid answer for a tracking question.
    pub fn tracking_dates(&self, qid: &str) -> Vec<String> {
        let mut v: Vec<String> = self
            .tracking_entries
            .values()
            .filter(|e| e.question_id == qid && is_value_set(&e.value))
            .map(|e| e.date_string.clone())
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// Days with any content: (date key -> number of answered items)
    pub fn activity(&self) -> BTreeMap<String, u32> {
        let mut out = BTreeMap::new();
        for (k, v) in &self.entries {
            if !v.trim().is_empty() {
                *out.entry(k.split('_').next().unwrap_or_default().to_string()).or_default() += 1;
            }
        }
        for e in self.tracking_entries.values() {
            if is_value_set(&e.value) || !e.notes.trim().is_empty() {
                *out.entry(e.date_string.clone()).or_default() += 1;
            }
        }
        out
    }
}

/* ========================================================== */
/*                       PERSISTENCE                          */
/* ========================================================== */

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Table {
    Questions,
    Entries,
    Highlights,
    Settings,
    TrackingEntries,
    TrackingQuestions,
}

impl Table {
    const ALL: [Table; 6] = [
        Table::Questions,
        Table::Entries,
        Table::Highlights,
        Table::Settings,
        Table::TrackingEntries,
        Table::TrackingQuestions,
    ];

    fn key(self) -> &'static str {
        match self {
            Table::Questions => "journalbook.questions",
            Table::Entries => "journalbook.entries",
            Table::Highlights => "journalbook.highlights",
            Table::Settings => "journalbook.settings",
            Table::TrackingEntries => "journalbook.trackingEntries",
            Table::TrackingQuestions => "journalbook.trackingQuestions",
        }
    }

    fn serialize(self, d: &Data) -> String {
        let r = match self {
            Table::Questions => serde_json::to_string(&d.questions),
            Table::Entries => serde_json::to_string(&d.entries),
            Table::Highlights => serde_json::to_string(&d.highlights),
            Table::Settings => serde_json::to_string(&d.settings),
            Table::TrackingEntries => serde_json::to_string(&d.tracking_entries),
            Table::TrackingQuestions => serde_json::to_string(&d.tracking_questions),
        };
        r.unwrap_or_default()
    }
}

const ONBOARDED_KEY: &str = "journalbook_onboarded";

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn read_table<T: for<'de> Deserialize<'de> + Default>(s: &web_sys::Storage, t: Table) -> T {
    s.get_item(t.key())
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn load() -> Data {
    let Some(s) = storage() else { return Data::default() };
    Data {
        questions: read_table(&s, Table::Questions),
        entries: read_table(&s, Table::Entries),
        highlights: read_table(&s, Table::Highlights),
        settings: read_table(&s, Table::Settings),
        tracking_entries: read_table(&s, Table::TrackingEntries),
        tracking_questions: read_table(&s, Table::TrackingQuestions),
    }
}

/* ========================================================== */
/*                          STORE                             */
/* ========================================================== */

#[derive(Clone, Copy)]
pub struct Store {
    pub data: RwSignal<Data>,
    pub onboarded: RwSignal<bool>,
    /// `false` when localStorage is unavailable (e.g. some private modes).
    pub storage_ok: bool,
    dirty: StoredValue<Vec<Table>>,
    scheduled: StoredValue<bool>,
}

pub fn use_store() -> Store {
    expect_context::<Store>()
}

impl Store {
    pub fn init() -> Self {
        let storage_ok = storage().is_some();
        let onboarded = storage()
            .and_then(|s| s.get_item(ONBOARDED_KEY).ok().flatten())
            .is_some();
        let store = Store {
            data: RwSignal::new(load()),
            onboarded: RwSignal::new(onboarded),
            storage_ok,
            dirty: StoredValue::new(vec![]),
            scheduled: StoredValue::new(false),
        };

        // Flush pending writes when the app is backgrounded / closed (mobile!).
        let flush = move || store.flush();
        let handle = window_event_listener(leptos::ev::pagehide, move |_| flush());
        let handle2 = window_event_listener(leptos::ev::blur, move |_| flush());
        std::mem::forget((handle, handle2));

        provide_context(store);
        store
    }

    /// Mutate data and schedule the touched tables for persistence.
    pub fn mutate(&self, tables: &[Table], f: impl FnOnce(&mut Data)) {
        self.data.update(f);
        self.dirty.update_value(|d| {
            for t in tables {
                if !d.contains(t) {
                    d.push(*t);
                }
            }
        });
        if !self.scheduled.get_value() {
            self.scheduled.set_value(true);
            let this = *self;
            set_timeout(move || this.flush(), Duration::from_millis(300));
        }
    }

    pub fn flush(&self) {
        self.scheduled.set_value(false);
        let tables = std::mem::take(&mut *self.dirty.write_value());
        if tables.is_empty() {
            return;
        }
        let Some(s) = storage() else { return };
        self.data.with_untracked(|d| {
            for t in tables {
                let _ = s.set_item(t.key(), &t.serialize(d));
            }
        });
    }

    pub fn set_onboarded(&self, on: bool) {
        if let Some(s) = storage() {
            let _ = if on { s.set_item(ONBOARDED_KEY, "true") } else { s.remove_item(ONBOARDED_KEY) };
        }
        self.onboarded.set(on);
    }

    /* ----------------------- journal ----------------------- */

    pub fn add_question(&self, text: &str) -> Question {
        let q = Question { slug: new_id(), text: text.trim().to_string(), status: live(), created_at: now_ms() };
        let q2 = q.clone();
        self.mutate(&[Table::Questions], move |d| {
            d.questions.insert(q2.slug.clone(), q2);
        });
        self.set_onboarded(true);
        q
    }

    pub fn save_question(&self, q: Question) {
        self.mutate(&[Table::Questions], move |d| {
            d.questions.insert(q.slug.clone(), q);
        });
    }

    pub fn set_entry(&self, date_key: &str, slug: &str, text: String) {
        let key = format!("{date_key}_{slug}");
        self.mutate(&[Table::Entries], move |d| {
            d.entries.insert(key, text);
        });
    }

    pub fn set_highlight(&self, date_key: &str, on: bool) {
        let key = date_key.to_string();
        self.mutate(&[Table::Highlights], move |d| {
            if on {
                d.highlights.insert(key);
            } else {
                d.highlights.remove(&key);
            }
        });
    }

    /* ----------------------- tracking ---------------------- */

    pub fn save_tracking_question(&self, q: TrackingQuestion) {
        self.mutate(&[Table::TrackingQuestions], move |d| {
            d.tracking_questions.insert(q.id.clone(), q);
        });
    }

    pub fn add_tracking_questions(&self, qs: Vec<TrackingQuestion>) {
        self.mutate(&[Table::TrackingQuestions], move |d| {
            for q in qs {
                d.tracking_questions.insert(q.id.clone(), q);
            }
        });
        self.set_onboarded(true);
    }

    /// Create-or-update the entry for (day, question).
    pub fn update_tracking_entry(&self, date_key: &str, q: &TrackingQuestion, f: impl FnOnce(&mut TrackingEntry)) {
        let id = format!("{date_key}_{}", q.id);
        let fresh = TrackingEntry {
            id: id.clone(),
            question_id: q.id.clone(),
            created_at: now_ms(),
            date_string: date_key.to_string(),
            value: q.settings.default.clone(),
            notes: String::new(),
        };
        self.mutate(&[Table::TrackingEntries], move |d| {
            let e = d.tracking_entries.entry(id).or_insert(fresh);
            f(e);
        });
    }

    /* ----------------------- settings ---------------------- */

    pub fn set_setting(&self, key: &str, value: &str) {
        let (k, v) = (key.to_string(), value.to_string());
        self.mutate(&[Table::Settings], move |d| {
            d.settings.insert(k, Value::String(v));
        });
        self.flush();
    }

    /* -------------------- backup / restore ----------------- */

    pub fn export_json(&self) -> String {
        self.data.with_untracked(|d| serde_json::to_string(d).unwrap_or_default())
    }

    /// Merge a JournalBook backup (web or Rust version). Existing keys win,
    /// exactly like the original importer. Returns number of new records.
    pub fn import_json(&self, raw: &str) -> Result<usize, String> {
        let v: Value = serde_json::from_str(raw).map_err(|e| format!("Not a JSON file: {e}"))?;
        if !v.get("entries").is_some_and(Value::is_object)
            || !v.get("questions").is_some_and(Value::is_object)
            || !v.get("highlights").is_none_or(Value::is_array)
        {
            return Err("This doesn't look like a JournalBook backup.".into());
        }
        let incoming: Data = serde_json::from_value(v).map_err(|e| format!("Couldn't read backup: {e}"))?;

        let mut added = 0usize;
        self.mutate(&Table::ALL, |d| {
            fn merge<V>(dst: &mut BTreeMap<String, V>, src: BTreeMap<String, V>, n: &mut usize) {
                for (k, v) in src {
                    if let std::collections::btree_map::Entry::Vacant(e) = dst.entry(k) {
                        e.insert(v);
                        *n += 1;
                    }
                }
            }
            merge(&mut d.questions, incoming.questions, &mut added);
            merge(&mut d.entries, incoming.entries, &mut added);
            merge(&mut d.tracking_questions, incoming.tracking_questions, &mut added);
            merge(&mut d.tracking_entries, incoming.tracking_entries, &mut added);
            merge(&mut d.settings, incoming.settings, &mut 0);
            for h in incoming.highlights {
                if d.highlights.insert(h) {
                    added += 1;
                }
            }
        });
        self.flush();
        self.set_onboarded(true);
        Ok(added)
    }

    pub fn delete_everything(&self) {
        self.mutate(&Table::ALL, |d| *d = Data::default());
        self.flush();
        self.set_onboarded(false);
    }
}

pub fn backup_file_name() -> String {
    format!("journalbook_{}.json", dates::ymd(dates::today()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGINAL_BACKUP: &str = r#"{
      "questions": {"q1": {"slug": "q1", "text": "What happened?", "status": "live", "createdAt": 1}},
      "entries": {"20190103_q1": "A good day"},
      "highlights": ["20190103"],
      "settings": {"theme": "dark", "animation": ""},
      "trackingEntries": {"20190103_t1": {"id": "20190103_t1", "questionId": "t1", "createdAt": 2,
          "dateString": "20190103", "value": 4, "notes": null}},
      "trackingQuestions": {"t1": {"id": "t1", "groupId": "g", "title": "Sleep?", "priority": 0,
          "type": "number", "createdAt": 1, "expiryDate": null, "notes": "What happened?", "status": "live",
          "settings": {"type": "star", "calculation": "average", "default": null}}}
    }"#;

    #[test]
    fn reads_original_backup_format() {
        let d: Data = serde_json::from_str(ORIGINAL_BACKUP).unwrap();
        assert_eq!(d.entry("20190103", "q1"), "A good day");
        assert!(d.highlights.contains("20190103"));
        let t = &d.tracking_questions["t1"];
        assert_eq!(t.notes.label(), "What happened?");
        assert_eq!(t.settings.kind, "star");
        assert_eq!(d.tracking_entries["20190103_t1"].notes, "");
        assert_eq!(d.activity().get("20190103"), Some(&2));
        // round trip keeps the camelCase keys
        let s = serde_json::to_string(&d).unwrap();
        assert!(s.contains("trackingQuestions") && s.contains("dateString"));
    }

    #[test]
    fn answer_validity() {
        assert!(!is_value_set(&Value::Null));
        assert!(!is_value_set(&serde_json::json!([])));
        assert!(!is_value_set(&serde_json::json!([false])));
        assert!(is_value_set(&serde_json::json!([true])));
        assert!(is_value_set(&serde_json::json!(["9am"])));
        assert!(is_value_set(&serde_json::json!(0)));
    }
}
