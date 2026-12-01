mod journal;
mod onboarding;
mod settings;
mod stats;

pub use journal::{DayPage, EntriesPage, HighlightsPage, MonthPage, YearPage};
pub use onboarding::{
    AboutPage, AddJournalQuestionPage, AddStatisticQuestionPage, GetStartedPage, HomePage, NotFoundPage,
};
pub use settings::SettingsPage;
pub use stats::StatsPage;
