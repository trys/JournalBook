//! JournalBook — private, offline-first journal.
//! Leptos (CSR) + Rust/UI components; packaged for desktop & mobile with Tauri.

mod components;
mod dates;
mod pages;
mod platform;
mod presets;
mod store;

use leptos::prelude::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use components::layout::{Header, MobileNav};
use pages::*;
use store::Store;

#[component]
fn App() -> impl IntoView {
    let store = Store::init();

    // Theme + reduced-motion preferences -> <html data-theme / class="dark" / data-reduce-motion>
    let system_dark = RwSignal::new(platform::media_matches("(prefers-color-scheme: dark)"));
    if let Ok(Some(mq)) = window().match_media("(prefers-color-scheme: dark)") {
        let cb = wasm_bindgen::closure::Closure::<dyn Fn(web_sys::MediaQueryListEvent)>::new(
            move |e: web_sys::MediaQueryListEvent| system_dark.set(e.matches()),
        );
        let _ = mq.add_event_listener_with_callback("change", wasm_bindgen::JsCast::unchecked_ref(cb.as_ref()));
        cb.forget();
    }
    Effect::new(move |_| {
        let (theme, animation) = store.data.with(|d| (d.setting("theme"), d.setting("animation")));
        let theme = match theme.as_str() {
            "" => if system_dark.get() { "dark".to_string() } else { "light".to_string() },
            t => t.to_string(),
        };
        if let Some(html) = document().document_element() {
            let _ = html.set_attribute("data-theme", &theme);
            let _ = html.class_list().toggle_with_force("dark", theme == "dark");
            match animation.as_str() {
                "off" => { let _ = html.set_attribute("data-reduce-motion", "true"); }
                "on" => { let _ = html.set_attribute("data-reduce-motion", "false"); }
                _ => { let _ = html.remove_attribute("data-reduce-motion"); }
            }
        }
    });

    view! {
        <Router>
            <Header />
            {(!store.storage_ok)
                .then(|| {
                    view! {
                        <div role="alert" class="fixed inset-x-0 top-14 z-40 bg-destructive text-white text-center text-sm p-2">
                            "Sorry! Local storage is unavailable (private window?). Nothing you write will be saved."
                        </div>
                    }
                })}
            <main class="mx-auto max-w-3xl px-5 pt-20 bottom__safe">
                <Routes fallback=|| view! { <NotFoundPage /> }>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/get-started") view=GetStartedPage />
                    <Route path=path!("/settings") view=SettingsPage />
                    <Route path=path!("/stats") view=StatsPage />
                    <Route path=path!("/about") view=AboutPage />
                    <Route path=path!("/add-journal-question") view=AddJournalQuestionPage />
                    <Route path=path!("/add-statistic-question") view=AddStatisticQuestionPage />
                    <Route path=path!("/highlights") view=HighlightsPage />
                    <Route path=path!("/entries/:question_id") view=EntriesPage />
                    <Route path=path!("/:year/:month/:day/:set?") view=DayPage />
                    <Route path=path!("/:year/:month") view=MonthPage />
                    <Route path=path!("/:year") view=YearPage />
                </Routes>
            </main>
            <MobileNav />
        </Router>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
