# Modifications by Socratics

Each `socratics-vX.Y.Z` tag of the [SocraticsAI/deckcraft](https://github.com/SocraticsAI/deckcraft) fork is
DeckCraft vX.Y.Z as released upstream ([storytold/deckcraft](https://github.com/storytold/deckcraft), Apache-2.0
OR MIT), plus the changes below. Socratics builds its presentation editor from these tags. Every file the changes
touch carries a notice on its first line.

## Changes

1. **Product name set by the host** (2026). A new `deckcraft_model::brand` module holds the product name
   shown and saved, "DeckCraft" by default; an embedding host sets it once at startup. The interface's app
   name and About title, `docProps/app.xml`'s `<Application>`, the PDF creator and producer and the built-in
   theme's name read it (a theme, colour scheme or effect scheme stored as "DeckCraft" still resolves to it).
   Files: `Cargo.lock`, `apps/deckcraft/src/main.rs`, `crates/engine/Cargo.toml`, `crates/engine/src/cmd/design.rs`, `crates/engine/src/cmd/design/colors.rs`, `crates/engine/src/cmd/file.rs`, `crates/engine/src/cmd/format/painter.rs`, `crates/engine/src/cmd/insert/album.rs`, `crates/engine/src/sample.rs`, `crates/engine/src/templates.rs`, `crates/engine/tests/host_brand.rs`, `crates/format/src/chart_parts.rs`, `crates/format/src/lib.rs`, `crates/model/src/brand.rs`, `crates/model/src/lib.rs`, `crates/model/src/theme.rs`, `crates/model/tests/brand.rs`, `crates/pdf/src/lib.rs`, `crates/pptx/src/lib.rs`, `crates/ui-egui/src/app/files.rs`, `crates/ui-egui/src/backstage/files.rs`, `crates/ui-egui/src/backstage/info.rs`, `crates/ui-egui/src/backstage/print.rs`, `crates/ui-egui/src/control.rs`, `crates/ui-egui/src/dialogs.rs`, `crates/ui-egui/src/dialogs/find.rs`, `crates/ui-egui/src/dialogs/photo_album.rs`, `crates/ui-egui/src/flavor.rs`, `crates/ui-egui/src/framework.rs`, `crates/ui-egui/src/menus.rs`, `crates/ui-egui/src/os_window.rs`, `crates/ui-egui/src/ribbon/title_bar.rs`, `crates/ui-egui/src/show/presenter.rs`. Not proposed upstream.
