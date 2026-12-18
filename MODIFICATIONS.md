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
6. **`media-decode` feature** (2026). Audio and video decoding is optional: `deckcraft-media`'s `decode` feature
   (symphonia, craft-video, craft-audio) and `media-decode` on `deckcraft-engine`, `deckcraft-ui-egui`, `deckcraft`,
   `deckcraft-web` and `deckcraft-cli`, all on by default, so upstream builds are unchanged. The workspace
   dependencies on `deckcraft-media`, `deckcraft-engine` and `deckcraft-ui-egui` set `default-features = false` and each
   member asks for the feature (the pptx, ppt and mcp tests keep it on). Off, none of the three decoders is in the
   graph: media bytes are kept and saved unchanged, probing reads the container headers alone and reports nothing
   decodable, every decode path (`audio::decode`, `VideoDecoder::open`, `VideoFeed::new`, poster frames) returns
   `MediaError::Unavailable` ("playback is not available in this build", `decode_unavailable()`), `media.play`,
   `media.toggle` and `media.posterFrame` are refused, inserting media warns that it can't be played, and the UI
   host starts nothing, so a media object shows its poster frame or the renderer's placeholder.
   Files: `Cargo.toml`, `apps/deckcraft/Cargo.toml`, `apps/deckcraft-cli/Cargo.toml`, `apps/deckcraft-web/Cargo.toml`, `crates/engine/Cargo.toml`, `crates/engine/src/cmd/insert/picture.rs`, `crates/engine/src/cmd/media.rs`, `crates/engine/tests/media_kept.rs`, `crates/mcp/Cargo.toml`, `crates/media/Cargo.toml`, `crates/media/src/audio.rs`, `crates/media/src/lib.rs`, `crates/media/src/player/tests.rs`, `crates/media/src/probe.rs`, `crates/media/src/video.rs`, `crates/media/tests/it/main.rs`, `crates/media/tests/no_decode.rs`, `crates/ppt/Cargo.toml`, `crates/pptx/Cargo.toml`, `crates/ui-egui/Cargo.toml`, `crates/ui-egui/src/media.rs`. Not proposed upstream.
7. **Ribbon switch** (2026). `Chrome::ribbon` (default true) hides the ribbon (tab row and body) and the quick access
   toolbar in the title bar; the canvas takes the space. The status bar, menus, shortcuts (Alt+F included; DeckCraft has
   no keytips), panes and thumbnails stay, and it is independent of the other switches.
   Files: `crates/ui-egui/src/app.rs`, `crates/ui-egui/src/ribbon/title_bar.rs`, `crates/ui-egui/src/services.rs`, `crates/ui-egui/tests/host_chrome.rs`. Not proposed upstream.
8. **Source links** (2026). `Chrome::sources` (default false) and `Services::source_click` let an embedding host
   show the source links it writes: field runs of type `socratics-link-<id>`, in shapes and table cells of the current
   slide. With the switch on, each gets a dotted accent underline (1 px, a dot every 3 px), and a plain click that
   leaves the caret in one calls `source_click` with the id and its first line on screen. When the host sets
   `Services::sources_switch`, the status bar shows a Sources switch (drawn as the spreadsheet's) beside Notes: a click
   flips `Chrome::sources` and reports the new state to the host. The underlines are measured once per change to the
   presentation, the selection or the loaded fonts (`SlideApp::source_links`, keyed on `DocState::revision` and the new
   `FontDb::face_count`), not every frame, and each table once for all its linked cells (the new
   `cmd::text::table_range_underlines`, which `cell_range_underlines` now calls).
   Files: `crates/engine/src/cmd/text.rs`, `crates/engine/src/cmd/text/ime.rs`, `crates/fonts/src/fontdb.rs`,
   `crates/ui-egui/src/{app.rs,canvas.rs,canvas/input.rs,canvas/overlays.rs,canvas/source_links.rs,lib.rs,services.rs,status.rs}`,
   `crates/ui-egui/tests/host_chrome.rs`. Not proposed upstream.
