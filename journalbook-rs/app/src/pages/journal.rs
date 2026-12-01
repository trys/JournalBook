//! Day / Month / Year / Highlights / Entries pages.

use std::collections::BTreeMap;

use chrono::{Datelike, Duration, NaiveDate};
use icons::{MessageSquarePlus, Star};
use leptos::prelude::*;
use leptos_router::components::{A, Redirect};
use leptos_router::hooks::use_params_map;
use serde_json::Value;

use crate::components::fields::JournalTextarea;
use crate::components::layout::Traverse;
use crate::components::pickers::AnswerPicker;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::dates::{self, day_url, month_name, month_url, ordinal, short_date, ymd, year_url};
use crate::pages::NotFoundPage;
use crate::store::{Notes, TrackingQuestion, use_store};

fn param<T: std::str::FromStr>(p: &leptos_router::params::ParamsMap, k: &str) -> Option<T> {
    p.get(k).and_then(|v| v.parse().ok())
}

/* ========================================================== */
/*                           DAY                              */
/* ========================================================== */

#[component]
pub fn DayPage() -> impl IntoView {
    let params = use_params_map();
    let route = Memo::new(move |_| {
        params.with(|p| {
            let date = NaiveDate::from_ymd_opt(param(p, "year")?, param(p, "month")?, param(p, "day")?)?;
            let set = p.get("set").filter(|s| !s.is_empty());
            Some((date, set))
        })
    });

    move || match route.get() {
        None => view! { <Redirect path=dates::today_url() /> }.into_any(),
        Some((date, set)) => untrack(|| view! { <DayView date set /> }).into_any(),
    }
}

/// Prev/next links. Inside a "set" (highlights or a statistic's entries) we
/// jump between dates in that set, like the original.
fn neighbours(date: NaiveDate, set: Option<&str>) -> (Option<String>, Option<String>) {
    let Some(set) = set else {
        return (Some(day_url(date - Duration::days(1), None)), Some(day_url(date + Duration::days(1), None)));
    };
    let store = use_store();
    let dataset: Vec<String> = store.data.with_untracked(|d| {
        if set == "highlights" { d.highlights.iter().cloned().collect() } else { d.tracking_dates(set) }
    });
    let goal: i64 = ymd(date).parse().unwrap_or_default();
    let Some(idx) = dataset
        .iter()
        .enumerate()
        .min_by_key(|(_, k)| (k.parse::<i64>().unwrap_or_default() - goal).abs())
        .map(|(i, _)| i)
    else {
        return (None, None);
    };
    let link = |i: Option<usize>| {
        i.and_then(|i| dataset.get(i)).and_then(|k| dates::parse_ymd(k)).map(|d| day_url(d, Some(set)))
    };
    (link(idx.checked_sub(1)), link(Some(idx + 1)))
}

#[component]
fn DayView(date: NaiveDate, set: Option<String>) -> impl IntoView {
    let store = use_store();
    let key = ymd(date);
    let (prev, next) = neighbours(date, set.as_deref());

    // Snapshot which questions to show (live ones + any answered on this day).
    let (questions, tracking) = store.data.with_untracked(|d| {
        let qs: Vec<_> = d
            .questions_sorted()
            .into_iter()
            .filter(|q| q.is_live() || !d.entry(&key, &q.slug).is_empty())
            .collect();
        let ts: Vec<_> = d
            .tracking_questions_sorted()
            .into_iter()
            .filter(|q| q.is_live() || d.tracking_entry(&key, &q.id).is_some())
            .collect();
        (qs, ts)
    });
    let empty = questions.is_empty() && tracking.is_empty();

    let k = key.clone();
    let highlighted = Memo::new(move |_| store.data.with(|d| d.highlights.contains(&k)));
    let k = key.clone();
    let star = move || {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="Highlight this day"
                attr:aria-pressed=move || highlighted.get().to_string()
                class=Signal::derive(move || {
                    if highlighted.get() { "text-primary [&_svg]:fill-primary".to_string() } else { "text-muted-foreground".to_string() }
                })
                on:click={
                    let k = k.clone();
                    move |_| store.set_highlight(&k, !highlighted.get_untracked())
                }
            >
                <Star class="size-5" />
            </Button>
        }
    };

    let title = move || {
        view! {
            <span>
                {format!("{} {} ", dates::day_name(date), ordinal(date.day()))}
                <A href=month_url(date.year(), date.month()) attr:class="underline-offset-4 hover:underline">
                    {month_name(date.month())}
                </A>
                " "
                <A href=year_url(date.year()) attr:class="underline-offset-4 hover:underline">
                    {date.year()}
                </A>
            </span>
        }
    };

    view! {
        <div class="lift-children">
            <Traverse title=title actions=star prev=prev next=next />

            <div>
                {questions
                    .into_iter()
                    .map(|q| {
                        let slug = q.slug.clone();
                        let k = key.clone();
                        let s = slug.clone();
                        let label = Signal::derive(move || {
                            store.data.with(|d| d.questions.get(&s).map(|q| q.text.clone()).unwrap_or_default())
                        });
                        let initial = store.data.with_untracked(|d| d.entry(&key, &slug));
                        view! {
                            <JournalTextarea
                                id=slug.clone()
                                label=label
                                initial=initial
                                on_input=Callback::new(move |text: String| store.set_entry(&k, &slug, text))
                            />
                        }
                    })
                    .collect_view()}
            </div>

            <div class="flex flex-col divide-y">
                {tracking.into_iter().map(|q| view! { <TrackingRow date_key=key.clone() question=q /> }).collect_view()}
            </div>

            {empty
                .then(|| {
                    view! {
                        <div class="mt-10 text-center">
                            <Button href="/get-started/">"Write your first question"</Button>
                        </div>
                    }
                })}
        </div>
    }
}

#[component]
fn TrackingRow(date_key: String, question: TrackingQuestion) -> impl IntoView {
    let store = use_store();
    let qid = question.id.clone();
    let (k, id) = (date_key.clone(), qid.clone());
    let entry = Memo::new(move |_| store.data.with(|d| d.tracking_entry(&k, &id)));
    let default = question.settings.default.clone();
    let value = Signal::derive(move || entry.with(|e| e.as_ref().map(|e| e.value.clone()).unwrap_or(default.clone())));
    let show_notes = RwSignal::new(entry.with_untracked(|e| e.as_ref().is_some_and(|e| !e.notes.is_empty())));
    let notes_enabled = question.notes.enabled();
    let notes_prompt = matches!(question.notes, Notes::Label(_));
    let is_switch = question.settings.kind == "lightswitch";

    let q = StoredValue::new(question.clone());
    let k = StoredValue::new(date_key.clone());
    let on_change = Callback::new(move |v: Value| {
        q.with_value(|q| k.with_value(|k| store.update_tracking_entry(k, q, |e| e.value = v)));
        if notes_prompt && !show_notes.get_untracked() {
            show_notes.set(true);
        }
    });
    let on_notes = Callback::new(move |text: String| {
        q.with_value(|q| k.with_value(|k| store.update_tracking_entry(k, q, |e| e.notes = text)));
    });

    let settings = StoredValue::new(question.settings.clone());
    let qid_s = StoredValue::new(qid.clone());
    let picker = move || {
        view! { <AnswerPicker id=qid_s.get_value() settings=settings.get_value() value on_change /> }
    };
    let notes_button = notes_enabled.then(|| {
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Add notes"
                attr:aria-pressed=move || show_notes.get().to_string()
                class=Signal::derive(move || {
                    if show_notes.get() { "bg-accent text-accent-foreground".to_string() } else { "text-muted-foreground".to_string() }
                })
                on:click=move |_| show_notes.update(|s| *s = !*s)
            >
                <MessageSquarePlus />
            </Button>
        }
    });

    let initial_notes = entry.with_untracked(|e| e.as_ref().map(|e| e.notes.clone()).unwrap_or_default());
    let notes_label = question.notes.label();

    view! {
        <section class="py-5" data-question-type=question.settings.kind.clone()>
            <header class="flex items-center gap-3 mb-3">
                <label for=qid.clone() dir="auto" class="flex-1 uppercase text-xs font-bold tracking-wide">
                    {question.title.clone()}
                </label>
                {is_switch.then(picker)}
                {notes_button}
            </header>
            {(!is_switch).then(picker)}
            <Show when=move || show_notes.get()>
                <JournalTextarea
                    id=format!("{qid}_notes")
                    label=notes_label.clone()
                    initial=initial_notes.clone()
                    on_input=on_notes
                />
            </Show>
        </section>
    }
}

/* ========================================================== */
/*                      MONTH / YEAR                          */
/* ========================================================== */

#[component]
fn DateTile(href: String, #[prop(into)] label: String, count: u32) -> impl IntoView {
    view! {
        <li>
            <a
                href=href
                class=format!(
                    "relative flex items-center justify-between gap-2 rounded-md px-4 py-3 text-sm whitespace-nowrap bg-accent text-accent-foreground transition-shadow hover:shadow-md {}",
                    if count > 0 { "" } else { "opacity-60" },
                )
            >
                <span>{label}</span>
                <span class="grid place-items-center min-w-6 h-6 px-1.5 rounded-full bg-count text-white text-xs font-bold">
                    {count}
                </span>
            </a>
        </li>
    }
}

const GRID: &str = "grid gap-3 grid-cols-[repeat(auto-fill,minmax(150px,1fr))] py-4";

#[component]
pub fn MonthPage() -> impl IntoView {
    let params = use_params_map();
    let store = use_store();
    let ym = Memo::new(move |_| {
        params.with(|p| {
            let (y, m): (i32, u32) = (param(p, "year")?, param(p, "month")?);
            NaiveDate::from_ymd_opt(y, m, 1).map(|_| (y, m))
        })
    });

    move || {
        let Some((year, month)) = ym.get() else { return view! { <NotFoundPage /> }.into_any() };
        let (py, pm) = dates::add_months(year, month, -1);
        let (ny, nm) = dates::add_months(year, month, 1);
        let prefix = format!("{year}{month:02}");
        let counts = Memo::new(move |_| {
            store.data.with(|d| {
                d.activity().into_iter().filter(|(k, _)| k.starts_with(&prefix)).collect::<BTreeMap<_, _>>()
            })
        });
        let title = move || {
            view! {
                <span>
                    {month_name(month)} " "
                    <A href=year_url(year) attr:class="underline-offset-4 hover:underline">{year}</A>
                </span>
            }
        };
        view! {
            <div class="lift-children">
                <Traverse title prev=Some(month_url(py, pm)) next=Some(month_url(ny, nm)) />
                <ul class=GRID>
                    {move || {
                        (1..=dates::days_in_month(year, month))
                            .filter_map(|day| NaiveDate::from_ymd_opt(year, month, day))
                            .map(|date| {
                                let count = counts.with(|c| c.get(&ymd(date)).copied().unwrap_or(0));
                                view! { <DateTile href=day_url(date, None) label=short_date(date) count /> }
                            })
                            .collect_view()
                    }}
                </ul>
            </div>
        }
        .into_any()
    }
}

#[component]
pub fn YearPage() -> impl IntoView {
    let params = use_params_map();
    let store = use_store();
    let year = Memo::new(move |_| params.with(|p| p.get("year").filter(|y| y.len() == 4).and_then(|y| y.parse::<i32>().ok())));

    move || {
        let Some(year) = year.get() else { return view! { <NotFoundPage /> }.into_any() };
        let counts = Memo::new(move |_| {
            store.data.with(|d| {
                let mut months = [0u32; 12];
                for (k, n) in d.activity() {
                    if let Some(date) = dates::parse_ymd(&k).filter(|d| d.year() == year) {
                        months[date.month0() as usize] += n;
                    }
                }
                months
            })
        });
        view! {
            <div class="lift-children">
                <Traverse
                    title=move || year.to_string()
                    prev=Some(year_url(year - 1))
                    next=Some(year_url(year + 1))
                />
                <ul class=GRID>
                    {move || {
                        (1..=12u32)
                            .map(|m| {
                                let count = counts.with(|c| c[(m - 1) as usize]);
                                view! { <DateTile href=month_url(year, m) label=month_name(m) count /> }
                            })
                            .collect_view()
                    }}
                </ul>
                <div class="text-center">
                    <Button variant=ButtonVariant::Secondary href="/highlights/">
                        <Star />
                        "Highlights"
                    </Button>
                </div>
            </div>
        }
        .into_any()
    }
}

/* ========================================================== */
/*                  HIGHLIGHTS / ENTRIES                      */
/* ========================================================== */

/// Dates grouped by year (newest year first), each linking into a "set".
#[component]
fn DatesByYear(dates_list: Vec<String>, set: String) -> impl IntoView {
    let mut years: BTreeMap<i32, Vec<NaiveDate>> = BTreeMap::new();
    for k in dates_list {
        if let Some(d) = dates::parse_ymd(&k) {
            years.entry(d.year()).or_default().push(d);
        }
    }
    years
        .into_iter()
        .rev()
        .map(|(year, mut ds)| {
            ds.sort();
            let set = set.clone();
            view! {
                <div class="mt-6 text-center">
                    <h2 class="text-lg mb-2">{year}</h2>
                    <ul class="flex flex-wrap justify-center gap-3 py-2">
                        {ds
                            .into_iter()
                            .map(|d| {
                                view! {
                                    <li>
                                        <Button variant=ButtonVariant::Accent href=day_url(d, Some(&set))>
                                            {short_date(d)}
                                        </Button>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>
            }
        })
        .collect_view()
}

#[component]
pub fn HighlightsPage() -> impl IntoView {
    let store = use_store();
    let list = move || store.data.with(|d| d.highlights.iter().cloned().collect::<Vec<_>>());
    view! {
        <div class="lift-children">
            <Traverse title=|| "Highlights" center=true />
            <p class="text-center mt-4">"Take a look back on the year, and reflect on your top moments."</p>
            {move || {
                let l = list();
                if l.is_empty() {
                    view! {
                        <p class="text-center text-muted-foreground">
                            "No highlights just yet? Not to worry, keep your chin up, and keep writing! 😊"
                        </p>
                    }
                        .into_any()
                } else {
                    view! { <DatesByYear dates_list=l set="highlights".into() /> }.into_any()
                }
            }}
        </div>
    }
}

#[component]
pub fn EntriesPage() -> impl IntoView {
    let store = use_store();
    let params = use_params_map();
    let qid = Memo::new(move |_| params.with(|p| p.get("question_id").unwrap_or_default()));
    let title = move || {
        store.data.with(|d| d.tracking_questions.get(&qid.get()).map(|q| q.title.clone()))
            .unwrap_or_else(|| "Personal stats".into())
    };
    view! {
        <div class="lift-children">
            <Traverse title=title center=true />
            {move || {
                let id = qid.get();
                let l = store.data.with(|d| d.tracking_dates(&id));
                view! { <DatesByYear dates_list=l set=id /> }
            }}
        </div>
    }
}
