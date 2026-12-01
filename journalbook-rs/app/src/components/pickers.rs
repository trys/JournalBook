//! Answer widgets for personal statistics (Star / Number / Plus / Range /
//! Select / Checkbox / Yes-No), built on Rust/UI primitives.

use icons::{Minus, Plus, Star};
use leptos::prelude::*;
use serde_json::{Value, json};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::switch::Switch;
use crate::store::{TrackingSettings, num, value_f64, value_strings};

const NUM_INPUT: &str = "border-input dark:bg-input/30 h-9 rounded-md border bg-transparent px-3 text-base shadow-xs outline-none md:text-sm focus-visible:ring-2 focus-visible:ring-ring/50";

fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") }
}

/// Renders the right widget for `settings.kind`.
#[component]
pub fn AnswerPicker(
    #[prop(into)] id: String,
    settings: TrackingSettings,
    /// Current value (entry value or the question default).
    #[prop(into)] value: Signal<Value>,
    #[prop(into)] on_change: Callback<Value>,
) -> impl IntoView {
    match settings.kind.as_str() {
        "star" => view! { <StarPicker id value on_change /> }.into_any(),
        "number" => view! { <NumberPicker id settings value on_change plus=false /> }.into_any(),
        "plus" => view! { <NumberPicker id settings value on_change plus=true /> }.into_any(),
        "range" => view! { <RangePicker id settings value on_change /> }.into_any(),
        "select" => view! { <SelectPicker id settings value on_change /> }.into_any(),
        "checkbox" | "radio" => view! { <CheckboxPicker settings value on_change /> }.into_any(),
        "lightswitch" => view! { <TogglePicker id value on_change /> }.into_any(),
        other => view! { <p class="text-sm text-muted-foreground">{format!("Unsupported type: {other}")}</p> }.into_any(),
    }
}

#[component]
fn StarPicker(id: String, value: Signal<Value>, on_change: Callback<Value>) -> impl IntoView {
    let current = move || value.with(value_f64).unwrap_or(0.0);
    view! {
        <div id=id class="flex gap-1" role="radiogroup">
            {(1..=5)
                .map(|n| {
                    let on = move || current() >= n as f64;
                    view! {
                        <button
                            type="button"
                            role="radio"
                            aria-checked=move || (current() == n as f64).to_string()
                            aria-label=format!("{n} stars")
                            class=move || {
                                format!(
                                    "p-1 transition-transform active:scale-90 {}",
                                    if on() { "text-primary [&_svg]:fill-primary" } else { "text-muted-foreground/40" },
                                )
                            }
                            on:click=move |_| on_change.run(num(n as f64))
                        >
                            <Star class="size-7" />
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

#[component]
fn NumberPicker(
    id: String,
    settings: TrackingSettings,
    value: Signal<Value>,
    on_change: Callback<Value>,
    plus: bool,
) -> impl IntoView {
    let text = RwSignal::new(value.with_untracked(value_f64).map(fmt_num).unwrap_or_default());
    let step = settings.step.unwrap_or(1.0);
    let (min, max) = (settings.min, settings.max);
    let default = StoredValue::new(settings.default.clone());

    let commit = move |raw: String| {
        text.set(raw.clone());
        match raw.trim().parse::<f64>() {
            Ok(v) => on_change.run(num(v)),
            Err(_) if raw.trim().is_empty() => on_change.run(default.get_value()),
            Err(_) => {}
        }
    };
    let bump = move |dir: f64| {
        let cur = text.get_untracked().trim().parse::<f64>().unwrap_or(0.0);
        let mut v = cur + dir * step;
        if let Some(m) = min {
            v = v.max(m);
        }
        if let Some(m) = max {
            v = v.min(m);
        }
        commit(fmt_num(v));
    };
    let bump2 = bump;

    view! {
        <div class="flex items-center gap-2">
            <input
                id=id
                type="number"
                inputmode="decimal"
                autocomplete="off"
                class=format!("{NUM_INPUT} {}", if plus { "w-24 text-center" } else { "w-full" })
                min=min.map(fmt_num)
                max=max.map(fmt_num)
                step=settings.step.map(fmt_num)
                prop:value=move || text.get()
                on:input=move |ev| commit(event_target_value(&ev))
            />
            {plus
                .then(|| {
                    view! {
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Icon attr:aria-label="Remove" on:click=move |_| bump(-1.0)>
                            <Minus />
                        </Button>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Icon attr:aria-label="Add" on:click=move |_| bump2(1.0)>
                            <Plus />
                        </Button>
                    }
                })}
        </div>
    }
}

#[component]
fn RangePicker(id: String, settings: TrackingSettings, value: Signal<Value>, on_change: Callback<Value>) -> impl IntoView {
    let min = settings.min.unwrap_or(1.0);
    let max = settings.max.unwrap_or(10.0);
    let current = move || value.with(value_f64);
    view! {
        <div class="flex items-center gap-4">
            <input
                id=id
                type="range"
                class="flex-1 h-2 cursor-pointer"
                min=fmt_num(min)
                max=fmt_num(max)
                step=settings.step.map(fmt_num).unwrap_or_else(|| "1".into())
                prop:value=move || fmt_num(current().unwrap_or((min + max) / 2.0))
                on:input=move |ev| {
                    if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                        on_change.run(num(v));
                    }
                }
            />
            <span class="min-w-24 rounded-full bg-muted px-3 py-1.5 text-center text-sm font-bold">
                {move || current().map(fmt_num).unwrap_or_else(|| "Not yet set".into())}
            </span>
        </div>
    }
}

#[component]
fn SelectPicker(id: String, settings: TrackingSettings, value: Signal<Value>, on_change: Callback<Value>) -> impl IntoView {
    let current = move || value.with(value_strings).into_iter().next().unwrap_or_default();
    let options = settings.options.unwrap_or_default();
    view! {
        <select
            id=id
            prop:value=current
            on:change=move |ev| on_change.run(json!([event_target_value(&ev)]))
        >
            <option value="" disabled=true selected=move || current().is_empty()>
                "Choose…"
            </option>
            {options.into_iter().map(|o| view! { <option value=o.clone()>{o.clone()}</option> }).collect_view()}
        </select>
    }
}

#[component]
fn CheckboxPicker(settings: TrackingSettings, value: Signal<Value>, on_change: Callback<Value>) -> impl IntoView {
    let radio = settings.kind == "radio";
    let options = settings.options.unwrap_or_default();
    view! {
        <div class="flex flex-col gap-3 pt-1">
            {options
                .into_iter()
                .map(|opt| {
                    let o1 = opt.clone();
                    let o2 = opt.clone();
                    let checked = Signal::derive(move || value.with(value_strings).contains(&o1));
                    view! {
                        <label class="flex items-center gap-3 text-sm cursor-pointer">
                            <Checkbox
                                aria_label=opt.clone()
                                checked=checked
                                on_checked_change=Callback::new(move |on: bool| {
                                    let mut cur = value.with_untracked(value_strings);
                                    if radio {
                                        cur = vec![o2.clone()];
                                    } else if on {
                                        cur.push(o2.clone());
                                    } else {
                                        cur.retain(|x| x != &o2);
                                    }
                                    on_change.run(json!(cur));
                                })
                            />
                            <span dir="auto">{opt}</span>
                        </label>
                    }
                })
                .collect_view()}
        </div>
    }
}

#[component]
fn TogglePicker(id: String, value: Signal<Value>, on_change: Callback<Value>) -> impl IntoView {
    let on = Signal::derive(move || value.with(|v| v.as_array().is_some_and(|a| a.contains(&Value::Bool(true)))));
    view! {
        <Switch
            id=id
            aria_label="Yes / No"
            checked=on
            on_checked_change=Callback::new(move |yes: bool| on_change.run(if yes { json!([true]) } else { json!([]) }))
        />
    }
}
