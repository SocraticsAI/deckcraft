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
2. **Chrome switches for the host** (2026). `SlideApp.chrome` (`deckcraft_ui_egui::Chrome`, everything shown by
   default) lets an embedding host hide the title bar, the File tab with its Backstage and start screen (also
   Alt+F and Ctrl+P), About and Check for Updates, and the command palette and Preferences. A hidden surface's
   command (`app.home`, `app.backstage`, `app.about`, `app.checkUpdates`, `app.palette`, `app.preferences`) is
   refused as "not available here", is listed as disabled to the control channel, and leaves the menus
   (`menus::menu_tree_for`); its shortcut is left alone. With nothing open the start screen is not forced. Each
   switch works on its own: a shown title bar has no Search when the palette is hidden, and a shown File tab has
   no About page when About is hidden and no Options when the palette is hidden (`backstage::entries_for`).
   Files: `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/app/commands.rs`, `crates/ui-egui/src/backstage.rs`, `crates/ui-egui/src/control.rs`, `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/menus.rs`, `crates/ui-egui/src/ribbon.rs`, `crates/ui-egui/src/ribbon/title_bar.rs`, `crates/ui-egui/src/services.rs`, `crates/ui-egui/tests/host_chrome.rs`. Not proposed upstream.
3. **Host palette** (2026). `theme::set_host_tokens(light, dark)` replaces the light and dark palettes for the
   process; `Tokens::light()`/`Tokens::dark()` (and so `Tokens::get`) return them, and `SlideApp::restyle` makes an
   open window apply them. Files: `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/theme.rs`, `crates/ui-egui/tests/host_chrome.rs`. Not proposed upstream.
4. **Shortcut query** (2026). `deckcraft_ui_egui::is_shortcut(key, modifiers)` says, without acting, whether a key
   press is a registry command's, a UI command's or the UI's own shortcut (AltGr never is), so a host can stop the
   browser acting on it. Files: `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/app/keys.rs`, `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/menus.rs`, `crates/ui-egui/tests/host_keys.rs`. Not proposed upstream.
5. **`push_undo` public** (2026). `deckcraft_engine::push_undo` is public so a host can fold several commands into
   one undo step. Files: `crates/engine/src/lib.rs`. Not proposed upstream.
