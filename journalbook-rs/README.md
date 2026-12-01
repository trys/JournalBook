# JournalBook (Rust)

A Rust port of [JournalBook](../README.md): a private, offline-first journal. It runs on the **web, macOS, Windows, Linux, iOS and Android** from one codebase.

- **UI:** [Leptos 0.8](https://leptos.dev) (client-side rendering, compiled to WebAssembly)
- **Components:** [Rust/UI](https://leptos.rust-ui.com). These are copy-paste components (Button, Card, Input, Textarea, Switch, Checkbox, Label, Separator, Badge, BottomNav) living in `app/src/components/ui/`, styled with Tailwind CSS v4.
- **Native shell:** [Tauri 2](https://tauri.app) bundles the static build, so the desktop and mobile apps work fully offline. Nothing is loaded from a server.
- **Storage:** everything stays on the device, in `localStorage` under `journalbook.*` keys.

## Features (parity with the original)

- Daily journal questions with auto-growing text areas, and highlighting a day ⭐
- Personal statistics: star rating, number, number with +/-, range slider, dropdown, checkboxes and yes/no switch, each with optional notes. Includes the 12 presets (sleep, medicine, mood, running…).
- Year and month overviews with activity counts, plus a Highlights page and a per-statistic "all entries" page. Prev/next arrows step through the set you came from.
- Stats: word and entry counts, popular words (with or without stop words), and total/average/count per statistic over a time range
- Settings: edit questions and statistics, turn them on or off, choose a theme (Default/Light/Dark/Rose) and animation setting, and delete all data with a two-step confirmation
- **Backup and import use the same JSON format as the original web app**, in both directions. Importing merges and never overwrites existing data. On desktop the backup is written to Downloads; on mobile it goes to the app's Documents folder.

## Layout

```
journalbook-rs/
├── app/                 # Leptos CSR crate (wasm32)
│   └── src/
│       ├── components/ui/   # Rust/UI components (owned source, edit freely)
│       ├── components/      # layout, form editors, answer pickers
│       ├── pages/           # routes
│       ├── store.rs         # data model, persistence, import/export
│       └── dates.rs, presets.rs, platform.rs
├── src-tauri/           # Tauri 2 shell (desktop + iOS + Android)
├── style/tailwind.css   # Tailwind v4 + Rust/UI theme tokens (JournalBook palette)
├── index.html, Trunk.toml
└── ui_config.toml       # for the Rust/UI CLI (`ui add <component>`)
```

## Prerequisites

```bash
rustup toolchain install nightly --target wasm32-unknown-unknown   # Rust/UI needs leptos "nightly"
cargo install trunk
cargo install tauri-cli --version "^2"
npm install                                                          # Tailwind CLI
```

The UI crate builds on nightly (pinned by `rust-toolchain.toml`). The Tauri shell builds on stable (`src-tauri/rust-toolchain.toml`).

## Run

```bash
# Web (http://localhost:1420)
trunk serve

# Desktop
cd src-tauri && cargo tauri dev

# iOS (macOS + Xcode)
cd src-tauri && cargo tauri ios init && cargo tauri ios dev

# Android (Android Studio + NDK)
cd src-tauri && cargo tauri android init && cargo tauri android dev
```

To test on a physical phone, serve on your LAN with `trunk serve --address 0.0.0.0`. Tauri passes the dev host through `TAURI_DEV_HOST`.

## Build

```bash
trunk build --release            # static site in dist/ (deploy anywhere, e.g. Netlify)
cd src-tauri && cargo tauri build            # .app/.dmg, .msi, .deb/.AppImage
cd src-tauri && cargo tauri ios build        # .ipa
cd src-tauri && cargo tauri android build    # .apk/.aab
```

## Tests

```bash
cargo test   # date helpers, answer validity, original backup format compatibility
```

## Adding more Rust/UI components

```bash
cargo install ui-cli
ui add dialog     # copies into app/src/components/ui (see ui_config.toml)
```

## Differences from the original

- Storage is `localStorage` instead of IndexedDB. Data in the original web app's IndexedDB is not picked up automatically, so use **Backup** there and **Import** here.
- The analytics beacon was dropped, so there are no network calls at all.
- A few original bugs are fixed: date-range stats now use real calendar dates, multi-checkbox answers store whole option strings, and empty entries no longer count as activity.
