use icons::{Activity, Calendar, House, NotebookPen, Settings};
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_location, use_navigate};

use crate::components::ui::bottom_nav::{BottomNav, BottomNavButton, BottomNavGrid, BottomNavLabel};
use crate::dates;
use crate::store::use_store;

#[derive(Clone, Copy, PartialEq)]
enum NavItem {
    Write,
    Review,
    Stats,
    Settings,
}

impl NavItem {
    const ALL: [NavItem; 4] = [NavItem::Write, NavItem::Review, NavItem::Stats, NavItem::Settings];

    fn label(self) -> &'static str {
        match self {
            NavItem::Write => "Write",
            NavItem::Review => "Review",
            NavItem::Stats => "Stats",
            NavItem::Settings => "Settings",
        }
    }

    fn href(self) -> String {
        match self {
            NavItem::Write => dates::today_url(),
            NavItem::Review => dates::year_url(chrono::Datelike::year(&dates::today())),
            NavItem::Stats => "/stats/".into(),
            NavItem::Settings => "/settings/".into(),
        }
    }

    fn icon(self) -> AnyView {
        match self {
            NavItem::Write => view! { <NotebookPen class="size-5" /> }.into_any(),
            NavItem::Review => view! { <Calendar class="size-5" /> }.into_any(),
            NavItem::Stats => view! { <Activity class="size-5" /> }.into_any(),
            NavItem::Settings => view! { <Settings class="size-5" /> }.into_any(),
        }
    }

    fn is_active(self, path: &str) -> bool {
        let first = path.trim_matches('/').split('/').next().unwrap_or_default();
        let is_date = first.len() == 4 && first.chars().all(|c| c.is_ascii_digit());
        let depth = path.trim_matches('/').split('/').filter(|s| !s.is_empty()).count();
        match self {
            NavItem::Write => is_date && depth >= 3,
            NavItem::Review => (is_date && depth < 3) || first == "highlights" || first == "entries",
            NavItem::Stats => first == "stats",
            NavItem::Settings => matches!(first, "settings" | "add-journal-question" | "add-statistic-question"),
        }
    }
}

/// Top bar (all sizes): logo + (desktop) nav icons.
#[component]
pub fn Header() -> impl IntoView {
    let store = use_store();
    let pathname = use_location().pathname;

    view! {
        <header class="jb-header fixed inset-x-0 top-0 z-50 text-white">
            <div class="flex items-center justify-between mx-auto max-w-3xl h-14 px-4">
                <A href="/" attr:aria-label="Home" attr:class="flex items-center gap-2 font-semibold">
                    <svg width="27" height="20" viewBox="0 0 27 20" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
                        <g fill="none" fill-rule="evenodd">
                            <path d="M24.9 19l-5.36-9 5.37-9H3a2 2 0 0 0-2 2v14c0 1.1.9 2 2 2h21.9z" stroke="#FFF" stroke-width="2" />
                            <path
                                d="M8.74 11.89h1.36c0 .64.45 1.06 1.11 1.06.73 0 1.13-.44 1.13-1.28V6.25h1.38v5.44c0 1.59-.94 2.5-2.5 2.5-1.48 0-2.48-.9-2.48-2.3z"
                                fill="#FFF"
                            />
                        </g>
                    </svg>
                    <span class="text-sm tracking-wide">"JournalBook"</span>
                </A>

                <Show when=move || store.onboarded.get()>
                    <nav class="hidden sm:flex items-center gap-1">
                        {NavItem::ALL
                            .into_iter()
                            .map(|item| {
                                let active = move || item.is_active(&pathname.get());
                                view! {
                                    <a
                                        href=item.href()
                                        title=item.label()
                                        aria-label=item.label()
                                        aria-current=move || if active() { "page" } else { "false" }
                                        class="flex items-center gap-2 rounded-md px-3 py-2 text-sm text-white/80 hover:text-white hover:bg-white/10 aria-[current=page]:bg-white/15 aria-[current=page]:text-white"
                                    >
                                        {item.icon()}
                                        <span>{item.label()}</span>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </nav>
                </Show>
            </div>
        </header>
    }
}

/// Rust/UI BottomNav for phones (and narrow desktop windows).
#[component]
pub fn MobileNav() -> impl IntoView {
    let store = use_store();
    let pathname = use_location().pathname;
    let navigate = use_navigate();
    let go = Callback::new(move |href: String| navigate(&href, Default::default()));

    view! {
        <Show when=move || store.onboarded.get()>
            <BottomNav class="fixed right-0 bottom-0 left-0 max-w-none sm:hidden">
                <BottomNavGrid>
                    {NavItem::ALL
                        .into_iter()
                        .map(|item| {
                            view! {
                                <BottomNavButton
                                    on:click=move |_| go.run(item.href())
                                    attr:aria-current=move || {
                                        if item.is_active(&pathname.get()) { "page" } else { "false" }
                                    }
                                >
                                    {item.icon()}
                                    <BottomNavLabel>{item.label()}</BottomNavLabel>
                                </BottomNavButton>
                            }
                        })
                        .collect_view()}
                </BottomNavGrid>
            </BottomNav>
        </Show>
    }
}

/// Page title bar with optional previous/next arrows (port of `Traverse`).
/// `prev`/`next`: `None` = hidden, `Some(None)` = disabled, `Some(Some(url))` = link.
#[component]
pub fn Traverse(
    #[prop(into)] title: ViewFn,
    #[prop(optional)] prev: Option<Option<String>>,
    #[prop(optional)] next: Option<Option<String>>,
    #[prop(optional)] center: bool,
    #[prop(optional, into)] actions: Option<ViewFn>,
) -> impl IntoView {
    let arrow = |target: Option<Option<String>>, is_next: bool| {
        target.map(|t| {
            let label = if is_next { "Next" } else { "Previous" };
            let icon = if is_next {
                view! { <icons::ChevronRight class="size-5" /> }.into_any()
            } else {
                view! { <icons::ChevronLeft class="size-5" /> }.into_any()
            };
            match t {
                Some(href) => view! {
                    <a href=href aria-label=label class="grid place-items-center size-9 rounded-md hover:bg-accent">
                        {icon}
                    </a>
                }
                .into_any(),
                None => view! {
                    <span aria-label=label aria-disabled="true" class="grid place-items-center size-9 opacity-20">
                        {icon}
                    </span>
                }
                .into_any(),
            }
        })
    };

    view! {
        <header class=format!(
            "flex items-center gap-1 border-b pb-3 mb-4 text-traverse {}",
            if center { "justify-center text-center" } else { "" },
        )>
            <h1 class=format!("text-lg font-normal {}", if center { "" } else { "mr-auto" })>{title.run()}</h1>
            {actions.map(|a| a.run())}
            {arrow(prev, false)}
            {arrow(next, true)}
        </header>
    }
}

/// Coloured tile used on the home screen.
#[component]
pub fn LinkPanel(href: &'static str, title: &'static str, gradient: &'static str, children: Children) -> impl IntoView {
    view! {
        <a
            href=href
            class="flex flex-col gap-4 rounded-lg p-4 text-left text-white shadow-sm transition-shadow hover:shadow-lg [&_svg]:size-7"
            style=format!("background: var({gradient})")
        >
            {children()}
            <strong>{title}</strong>
        </a>
    }
}

#[component]
pub fn HomeIcon() -> impl IntoView {
    view! { <House class="size-7" /> }
}
