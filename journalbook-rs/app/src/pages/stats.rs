//! Activity log + personal statistics (port of `routes/stats`).

use std::collections::{BTreeSet, HashMap};

use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::card::{Card, CardContent};
use crate::components::ui::separator::Separator;
use crate::dates::{self, StatRange};
use crate::store::{Data, TrackingQuestion, is_value_set, use_store, value_f64};

const STOP_WORDS: &[&str] = &[
    "i", "a", "and", "the", "in", "of", "to", "then", "they", "was", "for", "with", "it", "we", "on", "an", "but",
    "at", "had", "so", "went", "up", "some", "got", "my", "be", "that", "this", "i'm", "made", "out", "it's", "is",
    "did", "me", "too", "how", "off", "as",
];

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

struct WordStats {
    total: usize,
    /// (count, "word, word")
    popular: Vec<(usize, String)>,
}

fn word_stats(d: &Data, include_stop_words: bool) -> WordStats {
    let mut freq: HashMap<String, usize> = HashMap::new();
    let mut total = 0;
    let texts = d.entries.values().chain(d.tracking_entries.values().map(|e| &e.notes));
    for text in texts {
        for w in text.split(|c: char| c.is_whitespace() || c == '.' || c == ',').filter(|w| !w.is_empty()) {
            total += 1;
            let w = w.to_lowercase();
            if include_stop_words || !STOP_WORDS.contains(&w.as_str()) {
                *freq.entry(w).or_default() += 1;
            }
        }
    }
    let counts: BTreeSet<usize> = freq.values().copied().collect();
    let popular = counts
        .into_iter()
        .rev()
        .take(50)
        .map(|c| {
            let mut words: Vec<_> = freq.iter().filter(|(_, n)| **n == c).map(|(w, _)| w.as_str()).collect();
            words.sort();
            (c, words.join(", "))
        })
        .collect();
    WordStats { total, popular }
}

#[derive(Clone, PartialEq)]
struct TrackingStat {
    question: TrackingQuestion,
    stat: f64,
    has_entries: bool,
}

fn tracking_stats(d: &Data, range: StatRange) -> Vec<TrackingStat> {
    let from = range.start(dates::today()).map(dates::ymd);
    d.tracking_questions_sorted()
        .into_iter()
        .filter_map(|q| {
            let answers: Vec<_> = d
                .tracking_entries
                .values()
                .filter(|e| e.question_id == q.id && is_value_set(&e.value))
                .filter(|e| from.as_ref().is_none_or(|f| e.date_string.as_str() >= f.as_str()))
                .collect();
            let nums: Vec<f64> = answers.iter().filter_map(|e| value_f64(&e.value)).collect();
            let stat = match q.settings.calculation.as_str() {
                "average" if !nums.is_empty() => nums.iter().sum::<f64>() / nums.len() as f64,
                "total" => nums.iter().sum::<f64>(),
                "count" => answers.len() as f64,
                _ => return None,
            };
            Some(TrackingStat { stat: (stat * 1000.0).round() / 1000.0, has_entries: !answers.is_empty(), question: q })
        })
        .collect()
}

#[component]
pub fn StatsPage() -> impl IntoView {
    let store = use_store();
    let show_words = RwSignal::new(false);
    let stop_words = RwSignal::new(false);
    let range = RwSignal::new(StatRange::AllTime);

    let summary = Memo::new(move |_| {
        store.data.with(|d| {
            let filled: Vec<_> = d.entries.iter().filter(|(_, v)| !v.trim().is_empty()).collect();
            let days: BTreeSet<_> = filled.iter().map(|(k, _)| k.split('_').next().unwrap_or_default()).collect();
            (filled.len(), days.len(), d.highlights.len(), d.tracking_entries.len())
        })
    });
    let words = Memo::new(move |_| {
        let sw = stop_words.get();
        store.data.with(|d| {
            let s = word_stats(d, sw);
            (s.total, s.popular)
        })
    });
    let tracked = Memo::new(move |_| {
        let r = range.get();
        store.data.with(|d| tracking_stats(d, r))
    });

    let is_empty = move || {
        let (entries, days, _, tracking) = summary.get();
        (entries == 0 || days == 0 || words.with(|w| w.0) == 0) && tracking == 0
    };

    view! {
        <div class="max-w-xl mx-auto lift-children">
            <h1 class="text-lg mb-5">"Activity log"</h1>
            <Show
                when=move || !is_empty()
                fallback=|| {
                    view! {
                        <p>
                            "There's not quite enough data to gather stats - "
                            <a class="underline" href=dates::today_url()>"keep writing"</a>
                            "!"
                        </p>
                    }
                }
            >
                <div class="flex flex-col gap-4">
                    {move || {
                        let (entries, days, highlights, _) = summary.get();
                        let total = words.with(|w| w.0);
                        view! {
                            {(total > 0)
                                .then(|| {
                                    view! {
                                        <p>
                                            "You've written " <strong>{total}</strong> " " {if total == 1 { "word" } else { "words" }}
                                            " in " <strong>{plural(entries, "entry", "entries")}</strong> " over "
                                            <strong>{plural(days, "day", "days")}</strong> "!"
                                        </p>
                                    }
                                })}
                            {(highlights > 0)
                                .then(|| {
                                    view! {
                                        <p>
                                            "You've also highlighted " <strong>{highlights}</strong> " "
                                            {if highlights == 1 { "day. Check it out " } else { "days. Check them out " }}
                                            <a class="underline" href="/highlights/">"here"</a> "."
                                        </p>
                                    }
                                })}
                        }
                    }}

                    <Show
                        when=move || show_words.get()
                        fallback=move || {
                            view! {
                                <Show when=move || { words.with(|w| w.0) > 0 }>
                                    <Button variant=ButtonVariant::Secondary on:click=move |_| show_words.set(true)>
                                        "Show popular words"
                                    </Button>
                                </Show>
                            }
                        }
                    >
                        <p>"Your most popular words are:"</p>
                        <div class="rounded-md border overflow-hidden">
                            <table class="w-full text-sm">
                                <tbody>
                                    {move || {
                                        words
                                            .get()
                                            .1
                                            .into_iter()
                                            .map(|(n, ws)| {
                                                view! {
                                                    <tr class="border-b last:border-0">
                                                        <th class="px-3 py-2 text-left font-semibold w-12">{n}</th>
                                                        <td class="px-3 py-2 capitalize">{ws}</td>
                                                    </tr>
                                                }
                                            })
                                            .collect_view()
                                    }}
                                </tbody>
                            </table>
                        </div>
                        <Show when=move || !stop_words.get()>
                            <Button variant=ButtonVariant::Secondary on:click=move |_| stop_words.set(true)>
                                "Include stop words"
                            </Button>
                        </Show>
                    </Show>

                    <Show
                        when=move || { summary.get().3 > 0 }
                        fallback=|| {
                            view! { <Button href="/add-statistic-question/">"Add a personal statistic to track"</Button> }
                        }
                    >
                        <Separator class="my-4" />
                        <header class="flex items-center justify-between gap-4">
                            <h2 class="text-lg">"Personal Statistics"</h2>
                            <select
                                class="w-auto"
                                aria-label="Date range"
                                prop:value=move || range.get().value()
                                on:change=move |ev| range.set(StatRange::from_value(&event_target_value(&ev)))
                            >
                                {StatRange::ALL.iter().map(|(_, v, l)| view! { <option value=*v>{*l}</option> }).collect_view()}
                            </select>
                        </header>
                        <p>
                            {move || {
                                let n = summary.get().3;
                                format!("You've tracked {} on JournalBook.", plural(n, "personal statistic", "personal statistics"))
                            }}
                        </p>
                        <div class="flex flex-col gap-3 mb-10">
                            {move || {
                                tracked
                                    .get()
                                    .into_iter()
                                    .map(|t| {
                                        view! {
                                            <Card class="py-4">
                                                <CardContent class="grid grid-cols-[1fr_auto] gap-x-4 gap-y-1 px-4">
                                                    <strong dir="auto">{t.question.title.clone()}</strong>
                                                    <span class="row-span-2 self-center text-right">
                                                        <output class="block text-2xl leading-none">{t.stat}</output>
                                                        <small class="text-muted-foreground">
                                                            {format!("({})", t.question.settings.calculation)}
                                                        </small>
                                                    </span>
                                                    {t
                                                        .has_entries
                                                        .then(|| {
                                                            view! {
                                                                <a class="text-sm underline" href=format!("/entries/{}", t.question.id)>
                                                                    "See all entries"
                                                                </a>
                                                            }
                                                        })}
                                                </CardContent>
                                            </Card>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    </Show>
                </div>
            </Show>
        </div>
    }
}
