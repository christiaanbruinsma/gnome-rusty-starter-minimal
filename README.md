# Gnome Rusty Starter — Minimal

Minimal Rust + GTK4 + libadwaita starter for GNOME applications. This template
provides a single application window with a header bar and the reusable
platform plumbing (identity, localization, semantic icons, build, packaging,
QA) needed to fork into a real application without re-establishing the
engineering baseline each time.

It is the minimal layout variant of the Rusty Starter suite: one window, no
sidebars, no breakpoints. See [docs/GOLDEN-STANDARD.md](docs/GOLDEN-STANDARD.md)
for the canonical engineering reference shared across the suite.

## Technical baseline

- Rust 2024 edition
- GTK4
- libadwaita
- Meson as the GNOME build layer
- Cargo for Rust compilation and tests
- GNU gettext for localization
- Flatpak with the GNOME Platform/SDK
- the `org.freedesktop.Sdk.Extension.rust-stable` SDK extension

Application-specific crates and feature modules are not part of the template.

## Layout

- `src/main.rs` — process entrypoint.
- `src/lib.rs` — module declarations.
- `src/config.rs` — application identity (app ID, version, gettext package, locale directory).
- `src/i18n.rs` — gettext initialization and translation helpers behind one boundary.
- `src/icons.rs` — centralized semantic icon names and a debug runtime audit.
- `src/application.rs` — `adw::Application` lifecycle and app actions (quit, about).
- `src/window.rs` — minimal application window with a header bar.

## Development build

Open `io.github.christiaanbruinsma.GnomeRustyStarterMinimal.Devel.yml` in GNOME
Builder and use the normal **Build** action.

Development app ID:

`io.github.christiaanbruinsma.GnomeRustyStarterMinimal.Devel`

## Release candidate

For the release identity use:

`io.github.christiaanbruinsma.GnomeRustyStarterMinimal.yml`

Release app ID:

`io.github.christiaanbruinsma.GnomeRustyStarterMinimal`

The release manifest builds with `-Dprofile=default`, which selects the
non-development app ID and Cargo release profile. The manifest currently
permits Cargo network access for dependency resolution; vendor dependencies
before publishing through a build service that requires fully offline sources.

## Engineering documentation

- [Golden Standard](docs/GOLDEN-STANDARD.md) — canonical engineering, native integration, packaging, and QA reference for the Rust GNOME app suite.
- [Native Icon Audit](docs/ICON-AUDIT.md) — audited semantic icon choices and runtime fallback policy.
- [Release Checklist](docs/RELEASE-CHECKLIST.md) — release-candidate QA gates.
