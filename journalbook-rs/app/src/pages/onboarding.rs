//! Home, Get started, Add question pages, About, Not found.

use icons::{Activity, Download, Info};
use leptos::prelude::*;
use leptos_router::hooks::use_navigate;

use crate::components::fields::{AddQuestionForm, QuestionRow, TrackingQuestionEditor};
use crate::components::layout::{LinkPanel, Traverse};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::dates;
use crate::presets::{PRESETS, preset_questions};
use crate::store::{TrackingQuestion, use_store};

const INTRO: &str = "JournalBook is a private, offline-first personal journal.";

#[component]
pub fn HomePage() -> impl IntoView {
    let store = use_store();
    move || {
        if store.onboarded.get() {
            view! {
                <div class="flex flex-col items-center text-center max-w-md mx-auto lift-children">
                    <a href=dates::today_url() class="flex flex-col items-center">
                        <h1 class="text-xl">"Welcome back!"</h1>
                        <img src="/images/study.svg" alt="" class="illustration w-4/5 max-w-sm my-8" />
                        <Button size=ButtonSize::Lg class="uppercase tracking-wide font-bold">"Start writing"</Button>
                    </a>
                    <aside class="grid grid-cols-2 gap-4 w-full mt-8 [&>:first-child]:col-span-2">
                        <LinkPanel href="/stats/" title="Statistics & Reporting" gradient="--panel-peach">
                            <Activity />
                        </LinkPanel>
                        <LinkPanel href="/settings/" title="Backup" gradient="--panel-purple">
                            <Download />
                        </LinkPanel>
                        <LinkPanel href="/about/" title="About JB" gradient="--panel-rose">
                            <Info />
                        </LinkPanel>
                    </aside>
                </div>
            }
            .into_any()
        } else {
            view! {
                <div class="flex flex-col items-center text-center max-w-md mx-auto lift-children">
                    <a href="/get-started/" class="flex flex-col items-center">
                        <h1 class="text-xl">"Welcome to JournalBook"</h1>
                        <img src="/images/study.svg" alt="" class="illustration w-4/5 max-w-sm my-8" />
                        <Button size=ButtonSize::Lg class="uppercase tracking-wide font-bold">"Get started"</Button>
                    </a>
                    <div class="my-6 flex flex-col gap-4 text-left">
                        <h2 class="text-lg">"What's JournalBook?"</h2>
                        <p>{INTRO}</p>
                        <p>
                            "Your notes are " <strong>"only"</strong>
                            " stored on your device, they're never even sent to a server. You don't even need to sign-in to use it! It works offline, so you can reflect upon your day on the slow train journey home."
                        </p>
                        <p>
                            "As well as traditional written entries, you can use JournalBook to track sleep, medicines, anxiety, exercise, habits, or just about anything else you fancy."
                        </p>
                        <p>"It runs on the web, desktop (macOS, Windows, Linux), iOS and Android."</p>
                    </div>
                </div>
            }
            .into_any()
        }
    }
}

const DEFAULT_QUESTIONS: [&str; 6] = [
    "What's happened today?",
    "What are you thankful for?",
    "What would you change about today?",
    "Notes and musings",
    "What did you work on yesterday?",
    "What are you planning on working on today?",
];

#[component]
pub fn GetStartedPage() -> impl IntoView {
    let store = use_store();
    let ids = Memo::new(move |_| store.data.with(|d| d.questions_sorted().into_iter().map(|q| q.slug).collect::<Vec<_>>()));
    let has_questions = move || ids.with(|v| !v.is_empty());
    let start = move || {
        view! {
            <Show when=has_questions>
                <div class="text-center my-6">
                    <Button size=ButtonSize::Lg href=dates::today_url()>"Start writing!"</Button>
                </div>
            </Show>
        }
    };

    view! {
        <div class="flex flex-col">
            <img src="/images/welcome.svg" alt="" class="illustration w-4/5 max-w-sm mx-auto my-6" />
            <h1 class="text-center text-lg mb-6">"Here are a few popular daily questions to get you started:"</h1>

            <div class="grid gap-4 sm:grid-cols-2">
                {DEFAULT_QUESTIONS
                    .iter()
                    .map(|q| {
                        let taken = move || store.data.with(|d| d.questions.values().any(|x| x.text == *q));
                        view! {
                            <button
                                type="button"
                                class="rounded-md bg-accent text-accent-foreground px-5 py-4 text-center transition-shadow hover:shadow-md disabled:opacity-30 disabled:cursor-not-allowed"
                                disabled=taken
                                on:click=move |_| {
                                    store.add_question(q);
                                }
                            >
                                {*q}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>

            {start()}

            <AddQuestionForm label="Or write your own!" inline=true on_add=Callback::new(move |t: String| { store.add_question(&t); }) />

            <div class="flex flex-wrap gap-3 mb-8">
                <Button
                    variant=ButtonVariant::Secondary
                    href="/settings/"
                    on:click=move |_| store.set_onboarded(true)
                >
                    "Import an existing JournalBook"
                </Button>
                <Button variant=ButtonVariant::Secondary href="/add-statistic-question/">
                    "Add a personal statistic to track"
                </Button>
            </div>

            <For each=move || ids.get().into_iter().enumerate() key=|(_, id)| id.clone() let:item>
                {
                    let (index, slug) = item;
                    let q = Signal::derive(move || store.data.with(|d| d.questions.get(&slug).cloned()).unwrap_or_default_question());
                    view! { <QuestionRow index question=q on_change=Callback::new(move |q| store.save_question(q)) /> }
                }
            </For>

            {start()}
        </div>
    }
}

trait OrDefaultQuestion {
    fn unwrap_or_default_question(self) -> crate::store::Question;
}
impl OrDefaultQuestion for Option<crate::store::Question> {
    fn unwrap_or_default_question(self) -> crate::store::Question {
        self.unwrap_or(crate::store::Question { slug: String::new(), text: String::new(), status: "draft".into(), created_at: 0.0 })
    }
}

#[component]
pub fn AddJournalQuestionPage() -> impl IntoView {
    let store = use_store();
    let navigate = use_navigate();
    view! {
        <div class="lift-children">
            <Traverse title=|| "Add a journaling question" center=true />
            <AddQuestionForm on_add=Callback::new(move |t: String| {
                store.add_question(&t);
                navigate("/settings/", Default::default());
            }) />
        </div>
    }
}

#[component]
pub fn AddStatisticQuestionPage() -> impl IntoView {
    let store = use_store();
    let navigate = use_navigate();
    let preset = RwSignal::new(String::new());
    let questions = RwSignal::new(Vec::<TrackingQuestion>::new());

    let ids = Memo::new(move |_| questions.with(|qs| qs.iter().map(|q| q.id.clone()).collect::<Vec<_>>()));
    let choose = move |p: &str| {
        preset.set(p.to_string());
        questions.set(preset_questions(p));
    };

    let go_settings = Callback::new(move |_: ()| navigate("/settings/", Default::default()));
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        store.add_tracking_questions(questions.get_untracked());
        go_settings.run(());
    };

    view! {
        <div>
            <Traverse title=|| "Add a personal statistic to track" center=true />
            <p class="mb-2">"Choose a preset, or create a custom statistic:"</p>
            <div class="flex flex-wrap justify-center gap-3 py-4">
                {PRESETS
                    .iter()
                    .map(|(label, key)| {
                        view! {
                            <Button
                                variant=Signal::derive(move || {
                                    if preset.get() == *key { ButtonVariant::Default } else { ButtonVariant::Secondary }
                                })
                                attr:disabled=move || { let p = preset.get(); !p.is_empty() && p != *key }
                                on:click=move |_| choose(key)
                            >
                                {*label}
                            </Button>
                        }
                    })
                    .collect_view()}
            </div>

            <Show when=move || !preset.get().is_empty()>
                <form on:submit=submit class="mt-4">
                    <For each=move || ids.get() key=|id| id.clone() let:id>
                        {
                            let id2 = id.clone();
                            let q = Signal::derive(move || {
                                questions.with(|qs| qs.iter().find(|q| q.id == id).cloned()).expect("question in list")
                            });
                            view! {
                                <TrackingQuestionEditor
                                    question=q
                                    hide_active=true
                                    on_change=Callback::new(move |updated: TrackingQuestion| {
                                        questions.update(|qs| {
                                            if let Some(slot) = qs.iter_mut().find(|q| q.id == id2) {
                                                *slot = updated;
                                            }
                                        })
                                    })
                                />
                            }
                        }
                    </For>
                    <div class="flex items-center gap-4 mb-10">
                        <Button attr:r#type="submit">
                            {move || if questions.with(|q| q.len()) == 1 { "Add question" } else { "Add questions" }}
                        </Button>
                        <Button variant=ButtonVariant::Ghost on:click=move |_| choose("")>"Reset"</Button>
                    </div>
                </form>
            </Show>
        </div>
    }
}

#[component]
pub fn AboutPage() -> impl IntoView {
    view! {
        <div class="max-w-xl mx-auto flex flex-col gap-4 lift-children">
            <h1 class="text-lg">"About JournalBook"</h1>
            <p>{INTRO}</p>
            <p>"A journal is a personal thing, so JournalBook strives to be the most private journal out there."</p>
            <p>
                "Your notes are " <strong>"only"</strong>
                " stored on your device, they're never even sent to a server. You don't even need to sign-in to use it! It works offline, so you can reflect upon your day on the slow train journey home."
            </p>
            <p>
                "This does mean there's " <strong>"no online backup"</strong>
                " of your entries should you lose your phone/computer. However, you can import and export your data from "
                <a class="underline" href="/settings/">"the settings area"</a>
                " and we'd encourage you to do that from time to time!"
            </p>
            <p>
                "As well as traditional written entries, you can use JournalBook to track sleep, medicines, anxiety, exercise, habits, or just about anything else you fancy."
            </p>
            <p>
                "This version is written in Rust with " <a class="underline" href="https://leptos.dev">"Leptos"</a> ", "
                <a class="underline" href="https://leptos.rust-ui.com">"Rust/UI"</a> " and "
                <a class="underline" href="https://tauri.app">"Tauri"</a>
                ". The original is developed in the open on "
                <a class="underline" href="https://github.com/trys/JournalBook">"GitHub"</a> "."
            </p>
            <p class="mb-6">
                <small>"Originally created by " <a class="underline" href="https://trysmudford.com">"Trys"</a></small>
            </p>
        </div>
    }
}

#[component]
pub fn NotFoundPage() -> impl IntoView {
    let store = use_store();
    let href = move || if store.onboarded.get() { dates::today_url() } else { "/get-started/".into() };
    view! {
        <div class="flex flex-col items-center text-center lift-children">
            <h1 class="text-xl">"Page not found"</h1>
            <a href=href class="flex flex-col items-center">
                <img src="/images/not-found.svg" alt="" class="illustration w-4/5 max-w-sm my-8" />
                <Button size=ButtonSize::Lg>"Start writing"</Button>
            </a>
        </div>
    }
}
