//! Form building blocks shared by pages (ports of the original components).

use icons::{Plus, X};
use leptos::html;
use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::switch::{Switch, SwitchLabel};
use crate::components::ui::textarea::Textarea;
use crate::store::{Notes, Question, TrackingQuestion};

fn autosize(el: &web_sys::HtmlTextAreaElement) {
    let style = web_sys::HtmlElement::style(el);
    let _ = style.set_property("height", "auto");
    let _ = style.set_property("height", &format!("{}px", el.scroll_height() + 2));
}

/// Auto-growing journal textarea (Rust/UI `Textarea`).
#[component]
pub fn JournalTextarea(
    #[prop(into)] id: String,
    #[prop(into)] label: Signal<String>,
    /// Initial text (read once).
    #[prop(into)] initial: String,
    #[prop(into)] on_input: Callback<String>,
) -> impl IntoView {
    let text = RwSignal::new(initial);
    let node = NodeRef::<html::Textarea>::new();
    Effect::new(move |_| {
        if let Some(el) = node.get() {
            autosize(&el);
        }
    });

    view! {
        <div class="flex flex-col gap-2 py-4">
            <Label html_for=id.clone() class="uppercase text-xs font-bold tracking-wide">
                <span dir="auto">{move || label.get()}</span>
            </Label>
            <Textarea
                id=id
                placeholder="Start writing..."
                class="min-h-36 max-h-[60vh] resize-none text-base leading-relaxed"
                bind_value=text
                node_ref=node
                attr:dir="auto"
                on:input=move |_| {
                    if let Some(el) = node.get() {
                        autosize(&el);
                    }
                    on_input.run(text.get_untracked());
                }
            />
        </div>
    }
}

/// "Write your own question" form. `inline` = text field + icon button.
#[component]
pub fn AddQuestionForm(
    #[prop(into, default = "Write your own question".into())] label: String,
    #[prop(optional)] inline: bool,
    #[prop(into)] on_add: Callback<String>,
) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let t = text.get_untracked();
        if !t.trim().is_empty() {
            on_add.run(t);
            text.set(String::new());
        }
    };

    view! {
        <form on:submit=submit class=if inline { "flex items-end gap-2 my-8" } else { "flex flex-col gap-4 pt-4" }>
            <div class="flex flex-col gap-2 flex-1">
                <Label html_for="add-question" class="uppercase text-xs font-bold tracking-wide">
                    {label}
                </Label>
                <Input
                    id="add-question"
                    required=true
                    autocomplete="off"
                    placeholder="e.g. What are you grateful for?"
                    bind_value=text
                />
            </div>
            {if inline {
                view! {
                    <Button size=ButtonSize::Icon attr:r#type="submit" attr:aria-label="Add question">
                        <Plus />
                    </Button>
                }
                    .into_any()
            } else {
                view! { <Button attr:r#type="submit" class="self-start">"Add question"</Button> }.into_any()
            }}
        </form>
    }
}

/// Editable journal question row (`QuestionList` item).
#[component]
pub fn QuestionRow(
    index: usize,
    #[prop(into)] question: Signal<Question>,
    #[prop(into)] on_change: Callback<Question>,
    #[prop(optional)] show_active: bool,
) -> impl IntoView {
    let id = question.with_untracked(|q| format!("{}_title", q.slug));
    let text = RwSignal::new(question.with_untracked(|q| q.text.clone()));
    let id2 = id.clone();

    view! {
        <div class="flex flex-col gap-2 mb-5">
            <div class="flex items-center justify-between">
                <Label html_for=id.clone() class="uppercase text-xs font-bold tracking-wide">
                    {format!("Q{}", index + 1)}
                </Label>
                {show_active
                    .then(|| {
                        view! {
                            <label class="flex items-center gap-2">
                                <SwitchLabel class="text-muted-foreground font-normal">"Active"</SwitchLabel>
                                <Switch
                                    id=format!("{id2}_active")
                                    aria_label="Active"
                                    checked=Signal::derive(move || question.with(|q| q.is_live()))
                                    on_checked_change=Callback::new(move |on: bool| {
                                        let mut q = question.get_untracked();
                                        q.status = if on { "live" } else { "draft" }.into();
                                        on_change.run(q);
                                    })
                                />
                            </label>
                        }
                    })}
            </div>
            <Input
                id=id
                autocomplete="off"
                bind_value=text
                on:input=move |_| {
                    let mut q = question.get_untracked();
                    q.text = text.get_untracked();
                    on_change.run(q);
                }
            />
        </div>
    }
}

/// Port of `TrackingQuestionList` item: edit a personal-statistic question.
#[component]
pub fn TrackingQuestionEditor(
    #[prop(into)] question: Signal<TrackingQuestion>,
    #[prop(into)] on_change: Callback<TrackingQuestion>,
    #[prop(optional)] hide_active: bool,
) -> impl IntoView {
    let qid = question.with_untracked(|q| q.id.clone());
    let edit = move |f: &dyn Fn(&mut TrackingQuestion)| {
        let mut q = question.get_untracked();
        f(&mut q);
        on_change.run(q);
    };

    let title = RwSignal::new(question.with_untracked(|q| q.title.clone()));
    let notes_label = RwSignal::new(question.with_untracked(|q| q.notes.custom_label().unwrap_or_default().to_string()));
    let is_number = move || question.with(|q| q.kind == "number");
    let options = move || question.with(|q| q.options());
    let shows_options = move || question.with(|q| q.kind == "options" && q.settings.kind != "lightswitch");

    let notes_id = format!("{qid}_notes");
    let field = "flex flex-col gap-2";
    let lbl = "uppercase text-xs font-bold tracking-wide";

    view! {
        <div class="flex flex-col gap-5 rounded-xl border bg-card p-4 sm:p-6 mb-6 shadow-xs">
            <div class=field>
                <div class="flex items-center justify-between">
                    <Label html_for=format!("{qid}_title") class=lbl>"Question"</Label>
                    {(!hide_active)
                        .then(|| {
                            view! {
                                <label class="flex items-center gap-2">
                                    <SwitchLabel class="text-muted-foreground font-normal">"Active"</SwitchLabel>
                                    <Switch
                                        aria_label="Active"
                                        checked=Signal::derive(move || question.with(|q| q.is_live()))
                                        on_checked_change=Callback::new(move |on: bool| {
                                            edit(&|q| q.status = if on { "live" } else { "draft" }.into())
                                        })
                                    />
                                </label>
                            }
                        })}
                </div>
                <Input
                    id=format!("{qid}_title")
                    autocomplete="off"
                    bind_value=title
                    on:input=move |_| {
                        let t = title.get_untracked();
                        edit(&|q| q.title = t.clone())
                    }
                />
            </div>

            <label class="flex items-center gap-3 text-sm cursor-pointer">
                <Checkbox
                    aria_label="Allow additional notes"
                    checked=Signal::derive(move || question.with(|q| q.notes.enabled()))
                    on_checked_change=Callback::new(move |on: bool| {
                        edit(&|q| q.notes = Notes::Flag(on));
                        notes_label.set(String::new());
                    })
                />
                "Allow additional notes?"
            </label>

            <Show when=move || question.with(|q| q.notes.enabled())>
                <div class=field>
                    <Label html_for=notes_id.clone() class=lbl>"Custom notes label"</Label>
                    <Input
                        id=notes_id.clone()
                        autocomplete="off"
                        placeholder="e.g. What happened?"
                        bind_value=notes_label
                        on:input=move |_| {
                            let v = notes_label.get_untracked();
                            edit(&|q| q.notes = if v.is_empty() { Notes::Flag(true) } else { Notes::Label(v.clone()) })
                        }
                    />
                </div>
            </Show>

            <div class=field>
                <Label html_for=format!("{qid}_type") class=lbl>"Type"</Label>
                <select
                    id=format!("{qid}_type")
                    prop:value=move || question.with(|q| q.settings.kind.clone())
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        edit(&|q| q.settings.kind = v.clone())
                    }
                >
                    {move || {
                        let opts: &[(&str, &str)] = if is_number() {
                            &[("number", "Number"), ("plus", "Number with +/-"), ("star", "Star rating"), ("range", "Range slider")]
                        } else {
                            &[("select", "Dropdown"), ("checkbox", "Checkboxes"), ("lightswitch", "Yes/No switch")]
                        };
                        let current = question.with_untracked(|q| q.settings.kind.clone());
                        opts.iter()
                            .map(|(v, l)| view! { <option value=*v selected=current == *v>{*l}</option> })
                            .collect_view()
                    }}
                </select>
            </div>

            <Show when=shows_options>
                <div class=field>
                    <span class=lbl>"Options"</span>
                    <For each=move || 0..options().len() key=|i| *i let:i>
                        <div class="flex items-center gap-1">
                            <input
                                type="text"
                                dir="auto"
                                aria-label=format!("Option {}", i + 1)
                                class="border-input dark:bg-input/30 h-9 w-full rounded-md border bg-transparent px-3 text-base shadow-xs outline-none md:text-sm focus-visible:ring-2 focus-visible:ring-ring/50"
                                prop:value=move || options().get(i).cloned().unwrap_or_default()
                                on:input=move |ev| {
                                    let v = event_target_value(&ev);
                                    edit(&|q| {
                                        if let Some(o) = q.settings.options.get_or_insert_default().get_mut(i) {
                                            *o = v.clone();
                                        }
                                    })
                                }
                            />
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Icon
                                attr:aria-label="Remove option"
                                on:click=move |_| {
                                    edit(&|q| {
                                        let opts = q.settings.options.get_or_insert_default();
                                        if i < opts.len() {
                                            opts.remove(i);
                                        }
                                    })
                                }
                            >
                                <X />
                            </Button>
                        </div>
                    </For>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        class="self-end"
                        on:click=move |_| edit(&|q| q.settings.options.get_or_insert_default().push(String::new()))
                    >
                        <Plus />
                        {move || if options().is_empty() { "Add an option" } else { "Add another option" }}
                    </Button>
                </div>
            </Show>

            <div class=field>
                <Label html_for=format!("{qid}_calc") class=lbl>"Statistic calculation"</Label>
                <select
                    id=format!("{qid}_calc")
                    prop:value=move || question.with(|q| q.settings.calculation.clone())
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        edit(&|q| q.settings.calculation = v.clone())
                    }
                >
                    {move || {
                        let opts: &[(&str, &str)] = if is_number() {
                            &[("", "Select a calculation"), ("total", "Total/Sum"), ("average", "Average")]
                        } else {
                            &[("", "Select a calculation"), ("count", "Count")]
                        };
                        let current = question.with_untracked(|q| q.settings.calculation.clone());
                        opts.iter()
                            .map(|(v, l)| view! { <option value=*v selected=current == *v>{*l}</option> })
                            .collect_view()
                    }}
                </select>
            </div>
        </div>
    }
}

/// Two-step destructive button (port of `ScaryButton`).
#[component]
pub fn ScaryButton(#[prop(into)] on_confirm: Callback<()>, children: ChildrenFn) -> impl IntoView {
    let armed = RwSignal::new(false);
    view! {
        <div class="flex flex-wrap items-center justify-between gap-3">
            <Show when=move || armed.get()>
                <Button variant=ButtonVariant::Secondary on:click=move |_| armed.set(false)>
                    "Cancel and return to safety"
                </Button>
            </Show>
            <Button
                variant=ButtonVariant::Destructive
                on:click=move |_| {
                    if armed.get_untracked() { on_confirm.run(()) } else { armed.set(true) }
                }
            >
                {move || if armed.get() { "Are you certain?".into_any() } else { children().into_any() }}
            </Button>
        </div>
    }
}
