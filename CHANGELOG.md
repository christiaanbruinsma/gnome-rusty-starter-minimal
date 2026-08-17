# Changelog

## 0.1.0 — 2026-08-17

- Establish Gnome Rusty Starter Minimal as the minimal layout template of the Rust + GTK4 + libadwaita starter suite.
- Provide a single application window with an `AdwHeaderBar` as the reference minimal layout (one pane, no sidebars, no breakpoints).
- Add reusable platform plumbing: `config.rs` identity, `i18n.rs` gettext boundary, `icons.rs` centralized semantic icon module with a debug runtime audit.
- Add `application.rs` with `quit` and `about` app actions and accelerators.
- Add Meson build with a `default`/`development` profile that drives a consistent application ID across desktop, MetaInfo, icon installation, About, and runtime registration.
- Add a `clippy` Meson run target using `-D warnings` across all targets and features.
- Add stable and development Flatpak manifests with minimal, justified runtime permissions.
- Add native GNU gettext localization for English (fallback), Dutch, German, French, Spanish, Italian, and Portuguese, with localized desktop and AppStream metadata.
- Add the suite-standard application icon pair (main and symbolic) and bundled `hicolor` fallbacks for the semantic UI icons that cannot be relied on in every runtime/theme.
- Add engineering documentation: Golden Standard, Native Icon Audit, and a Release Checklist.
