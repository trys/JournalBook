//! Settings: backup/restore, questions, statistics, theme, delete.

use icons::{Download, Upload};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::hooks::use_navigate;

use crate::components::fields::{QuestionRow, ScaryButton, TrackingQuestionEditor};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::label::Label;
use crate::components::ui::separator::Separator;
use crate::platform;
use crate::store::{Question, TrackingQuestion, backup_file_name, use_store};

#[component]
pub fn SettingsPage() -> impl IntoView {
    let store = use_store();
    let navigate = use_navigate();

    // backup / restore
    let status = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);
    let export = move |_| {
        busy.set(true);
        let json = store.export_json();
        spawn_local(async move {
            let msg = match platform::save_text_file(&backup_file_name(), &json).await {
                Ok(path) if platform::is_tauri() => format!("Backup saved to {path}"),
                Ok(_) => "Backup downloaded.".to_string(),
                Err(e) => format!("Backup failed: {e}"),
            };
            status.set(Some(msg));
            busy.set(false);
        });
    };
    let import_ref = NodeRef::<leptos::html::Input>::new();
    let import = move |_| {
        let Some(input) = import_ref.get() else { return };
        busy.set(true);
        spawn_local(async move {
            let msg = match platform::read_picked_file(&input).await {
                Ok(text) => match store.import_json(&text) {
                    Ok(n) => format!("Imported {n} new {}.", if n == 1 { "item" } else { "items" }),
                    Err(e) => e,
                },
                Err(e) => e,
            };
            input.set_value("");
            status.set(Some(msg));
            busy.set(false);
        });
    };

    // lists (keyed by id so inputs keep focus while typing)
    let question_ids = Memo::new(move |_| store.data.with(|d| d.questions_sorted().into_iter().map(|q| q.slug).collect::<Vec<_>>()));
    let tracking_ids = Memo::new(move |_| {
        store.data.with(|d| d.tracking_questions_sorted().into_iter().map(|q| q.id).collect::<Vec<_>>())
    });

    let theme = move || store.data.with(|d| d.setting("theme"));
    let animation = move || store.data.with(|d| d.setting("animation"));

    let delete = Callback::new(move |_| {
        store.delete_everything();
        navigate("/", Default::default());
    });

    let section = "flex flex-col gap-3";

    view! {
        <div class="flex flex-col gap-2 lift-children">
            <section class=section>
                <h2 class="text-lg">"Manage your data"</h2>
                <p class="text-sm text-muted-foreground">
                    "Everything is stored only on this device. Back up from time to time!"
                </p>
                <div class="flex flex-wrap gap-3">
                    <Button variant=ButtonVariant::Secondary on:click=export attr:disabled=move || busy.get()>
                        <Download />
                        "Backup"
                    </Button>
                    <input
                        node_ref=import_ref
                        type="file"
                        id="import"
                        class="sr-only"
                        accept="application/json,.json"
                        on:change=import
                    />
                    <label
                        for="import"
                        class="inline-flex items-center gap-2 h-9 px-4 rounded-md text-sm font-medium bg-secondary text-secondary-foreground shadow-xs hover:bg-secondary/80 cursor-pointer [&_svg]:size-4"
                    >
                        <Upload />
                        {move || if busy.get() { "Working…" } else { "Import" }}
                    </label>
                </div>
                {move || status.get().map(|s| view! { <p class="text-sm" role="status">{s}</p> })}
            </section>

            <Separator class="my-6" />

            <section class=section>
                <h2 class="text-lg mb-2">"Your journaling questions"</h2>
                <For each=move || question_ids.get().into_iter().enumerate() key=|(_, id)| id.clone() let:item>
                    {
                        let (index, slug) = item;
                        let q = Signal::derive(move || {
                            store.data.with(|d| d.questions.get(&slug).cloned()).unwrap_or_else(|| Question {
                                slug: slug.clone(),
                                text: String::new(),
                                status: "draft".into(),
                                created_at: 0.0,
                            })
                        });
                        view! {
                            <QuestionRow
                                index
                                question=q
                                show_active=true
                                on_change=Callback::new(move |q| store.save_question(q))
                            />
                        }
                    }
                </For>
                <Button variant=ButtonVariant::Secondary href="/add-journal-question/">
                    {move || if question_ids.with(|v| v.is_empty()) { "Add a question" } else { "Add another question" }}
                </Button>
            </section>

            <Separator class="my-6" />

            <section class=section>
                <h2 class="text-lg mb-2">"Your personal statistics"</h2>
                <For each=move || tracking_ids.get() key=|id| id.clone() let:id>
                    {
                        let q = Signal::derive(move || store.data.with(|d| d.tracking_questions.get(&id).cloned()));
                        view! {
                            {move || {
                                q.get()
                                    .is_some()
                                    .then(|| {
                                        let question = Signal::derive(move || q.get().unwrap_or_else(placeholder_tq));
                                        view! {
                                            <TrackingQuestionEditor
                                                question
                                                on_change=Callback::new(move |q| store.save_tracking_question(q))
                                            />
                                        }
                                    })
                            }}
                        }
                    }
                </For>
                <Button variant=ButtonVariant::Secondary href="/add-statistic-question/">
                    {move || if tracking_ids.with(|v| v.is_empty()) { "Add a question" } else { "Add another question" }}
                </Button>
            </section>

            <Separator class="my-6" />

            <section class="flex flex-col gap-5 mb-10">
                <div class="flex flex-col gap-2">
                    <Label html_for="theme" class="uppercase text-xs font-bold tracking-wide">"Theme"</Label>
                    <select id="theme" prop:value=theme on:change=move |ev| store.set_setting("theme", &event_target_value(&ev))>
                        <option value="">"Default"</option>
                        <option value="light">"Light"</option>
                        <option value="dark">"Dark"</option>
                        <option value="rose">"Rose"</option>
                    </select>
                </div>
                <div class="flex flex-col gap-2">
                    <Label html_for="animation" class="uppercase text-xs font-bold tracking-wide">"Animation"</Label>
                    <select
                        id="animation"
                        prop:value=animation
                        on:change=move |ev| store.set_setting("animation", &event_target_value(&ev))
                    >
                        <option value="">"Default"</option>
                        <option value="on">"On"</option>
                        <option value="off">"Off"</option>
                    </select>
                </div>
                <ScaryButton on_confirm=delete>"Delete your data"</ScaryButton>
            </section>
        </div>
    }
}

fn placeholder_tq() -> TrackingQuestion {
    serde_json::from_value(serde_json::json!({"id": "", "type": "number", "settings": {"type": "number"}}))
        .expect("static placeholder")
}
