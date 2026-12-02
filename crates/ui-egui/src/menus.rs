// Modified by Socratics, 2026: route the product name through brand; skip what a host hides; the pure shortcut query. See MODIFICATIONS.md.
//! UI-level shortcuts, the command palette, and the menu structure (shared with the native macOS
//! menu bar in the desktop app).

use deckcraft_engine::Mods;
use serde_json::json;

use crate::SlideApp;
use crate::theme::{self, Tokens};

/// Shortcuts the UI handles itself (views, show, zoom, palette, file dialogs). True when consumed.
pub fn ui_shortcut(app: &mut SlideApp, key: egui::Key, m: Mods) -> bool {
    use egui::Key::*;
    if key == A && m.cmd && !m.shift && !m.alt && app.slides_list_focused() {
        // The engine can't see which pane has focus, so the UI says so through the scope param.
        let _ = app.run("edit.selectAll", json!({"scope": "slides"}));
        return true;
    }
    let id = match (key, m.cmd, m.shift, m.alt) {
        (F5, _, false, _) => {
            app.start_show(app.show_start_index(), false);
            return true;
        }
        (F5, _, true, _) | (Enter, true, false, false) => {
            let i = app.session.active().map(|d| d.selection.slide).unwrap_or(0);
            app.start_show(i, false);
            return true;
        }
        (Enter, true, true, _) => {
            app.start_show(app.show_start_index(), false);
            return true;
        }
        (S, true, false, false) => {
            app.save();
            return true;
        }
        (S, true, true, false) => "app.saveAsDialog",
        // A surface the embedding host hides (File, the palette, Preferences) leaves its key alone.
        (F, false, false, true) | (P, true, false, false) | (P, true, true, false) | (Comma, true, false, false)
            if app.chrome.hides(hidden_by(key, m)) =>
        {
            return false;
        }
        // File tab: Alt+F opens it on Home with the keyboard in its side menu; Ctrl+P on Print.
        (F, false, false, true) => {
            app.open_backstage(crate::backstage::Page::Home);
            if let Some(b) = app.backstage.as_mut() {
                b.focus = Some(0);
            }
            return true;
        }
        (P, true, false, false) => {
            if app.session.active().is_none() {
                return false;
            }
            app.open_backstage(crate::backstage::Page::Print);
            return true;
        }
        (W, true, false, false) => {
            app.close_presentation();
            return true;
        }
        (O, true, false, false) => "app.openDialog",
        (V, true, false, true) if app.session.active().is_some() => {
            app.dialog = Some(crate::dialogs::Dialog::new("pasteSpecial"));
            return true;
        }
        (P, true, true, false) => "app.palette",
        (Comma, true, false, false) => "app.preferences",
        (Equals | Plus, true, false, false) => "view.zoomIn",
        (Minus, true, false, false) => "view.zoomOut",
        (Num0, true, false, false) => "view.fit",
        (F1, true, false, false) => "view.collapseRibbon",
        (F9, false, true, false) => "view.gridlines",
        (F9, false, false, true) => "view.guides",
        (K, true, false, false) => {
            app.dialog = Some(crate::dialogs::Dialog::new("hyperlink"));
            return true;
        }
        (F, true, false, false) => "app.find",
        (H, true, false, false) => "app.replace",
        (Num1 | Num2 | Num3 | Num4 | Num5 | Num6 | Num7 | Num8 | Num9, false, false, true) => {
            if app.session.mac_keys || app.backstage.is_some() || app.session.active().is_some_and(|d| d.selection.text.is_some()) {
                return false;
            }
            let idx = match key {
                Num1 => 0,
                Num2 => 1,
                Num3 => 2,
                Num4 => 3,
                Num5 => 4,
                Num6 => 5,
                Num7 => 6,
                Num8 => 7,
                Num9 => 8,
                _ => return false,
            };
            return crate::qat::run_index(app, idx);
        }
        _ => return false,
    };
    let _ = app.run(id, json!({}));
    true
}

/// The UI command whose surface a host may hide behind one of [`ui_shortcut`]'s keys.
fn hidden_by(key: egui::Key, m: Mods) -> &'static str {
    match (key, m.shift) {
        (egui::Key::F | egui::Key::P, false) => "app.backstage",
        (egui::Key::P, true) => "app.palette",
        (egui::Key::Comma, _) => "app.preferences",
        _ => "",
    }
}

/// Whether [`ui_shortcut`] has a meaning for this key, without acting on it or looking at the
/// app's state (an embedding host asks before the browser acts on the key). Keep it in step
/// with the match in [`ui_shortcut`].
pub(crate) fn is_ui_shortcut(key: egui::Key, m: Mods) -> bool {
    use egui::Key::*;
    (key == A && m.cmd && !m.shift && !m.alt)
        || matches!(
            (key, m.cmd, m.shift, m.alt),
            (F5, _, _, _)
                | (Enter, true, _, false)
                | (Enter, true, true, _)
                | (S, true, _, false)
                | (F, false, false, true)
                | (P, true, _, false)
                | (W, true, false, false)
                | (O, true, false, false)
                | (V, true, false, true)
                | (Comma, true, false, false)
                | (Equals | Plus, true, false, false)
                | (Minus, true, false, false)
                | (Num0, true, false, false)
                | (F1, true, false, false)
                | (F9, false, true, false)
                | (F9, false, false, true)
                | (K, true, false, false)
                | (F, true, false, false)
                | (H, true, false, false)
                | (Num1 | Num2 | Num3 | Num4 | Num5 | Num6 | Num7 | Num8 | Num9, false, false, true)
        )
}

/// The palette's entries for the lowercase query `q`. An engine command is hidden when a UI command has the same label: Open…, Save As…,
/// A UI command's label with the product name the host set in place of "DeckCraft" ("About DeckCraft").
pub(crate) fn branded(label: &str) -> String {
    label.replace(deckcraft_model::brand::DEFAULT_NAME, deckcraft_model::brand::name())
}

/// Export… and Audio/Video from File… need a `path` the palette can't give, so the one entry left opens the dialog instead of failing.
fn palette_items(session: &deckcraft_engine::Session, q: &str) -> Vec<(String, String, Option<&'static str>)> {
    let mut items: Vec<(String, String, Option<&'static str>)> = session
        .commands()
        .into_iter()
        // Commands that need a path or other value fail when the palette runs them with `{}`.
        .filter(|c| c.enabled && !crate::UI_COMMANDS.iter().any(|u| u.1 == c.label) && !deckcraft_engine::cmd::needs_arguments(c.params))
        .map(|c| (c.id.to_string(), c.label.to_string(), c.shortcut))
        .chain(crate::UI_COMMANDS.iter().filter(|c| !deckcraft_engine::cmd::needs_arguments(c.3)).map(|c| (c.0.to_string(), branded(c.1), c.2)))
        .filter(|(id, label, _)| q.is_empty() || label.to_lowercase().contains(q) || id.to_lowercase().contains(q))
        .collect();
    items.sort_by_key(|(_, l, _)| !l.to_lowercase().starts_with(q));
    items.truncate(60);
    items
}

/// ⇧⌘P: search every command by name and run it.
pub fn palette(app: &mut SlideApp, ctx: &egui::Context) {
    let Some((mut query, mut sel)) = app.palette.take() else { return };
    let t = Tokens::get(ctx);
    let mut close = false;
    let mut run: Option<String> = None;
    egui::Window::new("command_palette")
        .title_bar(false)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
        .fixed_size(egui::vec2(520.0, 380.0))
        .show(ctx, |ui| {
            let r = ui.add(egui::TextEdit::singleline(&mut query).hint_text("Search commands…").desired_width(f32::INFINITY).font(theme::font(15.0)));
            r.request_focus();
            let q = query.to_lowercase();
            let items = palette_items(&app.session, &q);
            let (down, up, enter) =
                ui.input(|i| (i.key_pressed(egui::Key::ArrowDown), i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::Enter)));
            let esc = crate::framework::escape_pressed(ui.ctx());
            if down {
                sel = (sel + 1).min(items.len().saturating_sub(1));
            }
            if up {
                sel = sel.saturating_sub(1);
            }
            if esc {
                close = true;
            }
            if enter && let Some((id, ..)) = items.get(sel) {
                run = Some(id.clone());
            }
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for (k, (id, label, sc)) in items.iter().enumerate() {
                    let r = ui.horizontal(|ui| {
                        let resp = ui.selectable_label(k == sel, label);
                        if let Some(s) = sc {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(crate::ribbon::pretty_shortcut(s)).color(t.text_faint));
                            });
                        }
                        resp
                    });
                    if r.inner.clicked() {
                        run = Some(id.clone());
                    }
                }
            });
        });
    if let Some(id) = run {
        let _ = app.run(&id, json!({}));
        close = true;
    }
    if !close {
        app.palette = Some((query, sel));
    }
}

/// The application menu tree: (menu, [(label, command id, shortcut)]), "-" = separator. Used by the
/// native macOS menu bar and as the parity catalogue's live side.
pub fn menu_tree() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    menu_tree_for(crate::Chrome::default())
}

/// [`menu_tree`] without the items an embedding host hides (About and Check for Updates, the
/// command palette); a menu left empty is dropped.
pub fn menu_tree_for(chrome: crate::Chrome) -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    let mut tree = full_menu_tree();
    for (_, items) in &mut tree {
        items.retain(|(_, id)| !chrome.hides(id));
    }
    tree.retain(|(_, items)| items.iter().any(|(label, _)| *label != "-"));
    tree
}

fn full_menu_tree() -> Vec<(&'static str, Vec<(&'static str, &'static str)>)> {
    vec![
        (
            "File",
            vec![
                ("New Presentation", "file.new"),
                ("Open…", "app.openDialog"),
                ("-", ""),
                ("Close", "app.closePresentation"),
                ("Save", "file.save"),
                ("Save As…", "app.saveAsDialog"),
                ("Export…", "app.exportDialog"),
                ("Print…", "app.print"),
                ("-", ""),
                ("Properties", "file.properties"),
            ],
        ),
        (
            "Edit",
            vec![
                ("Undo", "edit.undo"),
                ("Redo", "edit.redo"),
                ("-", ""),
                ("Cut", "edit.cut"),
                ("Copy", "edit.copy"),
                ("Paste", "edit.paste"),
                ("Paste and Match Formatting", "edit.pasteText"),
                ("Paste Special…", "app.pasteSpecial"),
                ("-", ""),
                ("Select All", "edit.selectAll"),
                ("Duplicate", "edit.duplicate"),
                ("Delete Slide", "slide.delete"),
                ("-", ""),
                ("Find…", "app.find"),
                ("Replace…", "app.replace"),
            ],
        ),
        (
            "View",
            vec![
                ("Normal", "view.normal"),
                ("Slide Sorter", "view.sorter"),
                ("Notes Page", "view.notesPage"),
                ("Outline View", "view.outline"),
                ("Reading View", "view.reading"),
                ("Slide Show", "show.start"),
                ("-", ""),
                ("Slide Master", "view.slideMaster"),
                ("Handout Master", "view.handoutMaster"),
                ("Notes Master", "view.notesMaster"),
                ("-", ""),
                ("Ruler", "view.ruler"),
                ("Gridlines", "view.gridlines"),
                ("Guides", "view.guides"),
                ("Grid Options…", "view.gridOptions"),
                ("-", ""),
                ("Zoom…", "view.zoomDialog"),
                ("Zoom In", "view.zoomIn"),
                ("Zoom Out", "view.zoomOut"),
                ("Fit to Window", "view.fit"),
                ("-", ""),
                ("New Window", "view.newWindow"),
            ],
        ),
        (
            "Insert",
            vec![
                ("New Slide", "slide.new"),
                ("Duplicate Slide", "slide.duplicate"),
                ("-", ""),
                ("Section", "section.add"),
                ("Text Box", "insert.textBox"),
                ("Decorative Text", "insert.wordArt"),
                ("Date and Time", "insert.dateTime"),
                ("Slide Number", "insert.slideNumber"),
                ("-", ""),
                ("Table…", "insert.table"),
                ("Chart", "insert.chart"),
                ("Picture from File…", "app.insertPictureDialog"),
                ("Photo Album…", "insert.photoAlbum"),
                ("Edit Photo Album…", "insert.photoAlbumEdit"),
                ("Audio from File…", "app.insertAudioDialog"),
                ("Video from File…", "app.insertVideoDialog"),
            ],
        ),
        (
            "Format",
            vec![
                ("Font…", "format.fontDialog"),
                ("Paragraph…", "format.paragraphDialog"),
                ("Bold", "format.bold"),
                ("Italic", "format.italic"),
                ("Underline", "format.underline"),
                ("-", ""),
                ("Align Left", "format.alignLeft"),
                ("Center", "format.alignCenter"),
                ("Align Right", "format.alignRight"),
                ("Justify", "format.justify"),
                ("-", ""),
                ("Size and Position…", "shape.sizePosition"),
                ("Right-to-Left Text Direction", "format.rtl"),
            ],
        ),
        (
            "Arrange",
            vec![
                ("Bring to Front", "arrange.bringToFront"),
                ("Send to Back", "arrange.sendToBack"),
                ("Bring Forward", "arrange.bringForward"),
                ("Send Backward", "arrange.sendBackward"),
                ("-", ""),
                ("Group", "arrange.group"),
                ("Ungroup", "arrange.ungroup"),
                ("Regroup", "arrange.regroup"),
                ("-", ""),
                ("Rotate Left 90°", "arrange.rotateLeft"),
                ("Rotate Right 90°", "arrange.rotateRight"),
                ("Flip Horizontal", "arrange.flipHorizontal"),
                ("Flip Vertical", "arrange.flipVertical"),
            ],
        ),
        (
            "Slide Show",
            vec![
                ("Play from Start", "show.fromStart"),
                ("Play from Current Slide", "show.fromCurrent"),
                ("-", ""),
                ("Hide Slide", "slide.hide"),
                ("Set Up Show…", "show.setup"),
            ],
        ),
        ("Help", vec![("About DeckCraft", "app.about"), ("Check for Updates…", "app.checkUpdates"), ("Command Palette", "app.palette")]),
    ]
}

#[cfg(test)]
mod tests {
    use super::palette_items;

    /// `is_ui_shortcut` (the host's pure query) answers what `ui_shortcut` consumes, key for key, with a presentation
    /// open, Windows keys and a full Quick Access Toolbar of enabled items. Left out because they depend on state a
    /// fresh app can't stand for: Ctrl+A, which `ui_shortcut` takes only while the slide list has the focus (the
    /// engine's Select All takes it otherwise, so the host still treats it as a shortcut).
    #[test]
    fn the_pure_shortcut_table_agrees_with_ui_shortcut() {
        use deckcraft_engine::Mods;
        use egui::Key::*;
        let keys = [
            A, B, F, H, K, O, P, Q, S, V, W, Z, Enter, Escape, Space, Tab, ArrowLeft, F1, F2, F5, F7, F9, Comma, Period, Equals, Plus, Minus, Num0,
            Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9,
        ];
        let m = |cmd, shift, alt| Mods { cmd, shift, alt };
        let mods = [
            m(false, false, false),
            m(false, true, false),
            m(true, false, false),
            m(true, true, false),
            m(false, false, true),
            m(false, true, true),
            m(true, false, true),
        ];
        let qat =
            ["view.fit", "view.zoomIn", "view.zoomOut", "view.gridlines", "view.guides", "view.ruler", "view.notes", "view.grayscale", "view.normal"];
        let mut checked = 0;
        for key in keys {
            for mods in mods {
                if key == A && mods == m(true, false, false) {
                    continue;
                }
                let mut app = crate::SlideApp::new(deckcraft_engine::Session::with_new(), crate::Services::default());
                app.session.mac_keys = false;
                app.ui.qat.clear();
                for id in qat {
                    app.run("app.qat", serde_json::json!({"add": id})).unwrap();
                }
                assert_eq!(app.ui.qat.len(), 9);
                let consumed = super::ui_shortcut(&mut app, key, mods);
                assert_eq!(super::is_ui_shortcut(key, mods), consumed, "{key:?} with {mods:?}");
                checked += 1;
            }
        }
        assert!(checked > 200);
    }

    /// #79: the palette listed two "Export…" entries and the first (`file.export`) failed with "missing `path`".
    #[test]
    fn palette_has_one_export_entry_that_opens_the_dialog() {
        let session = deckcraft_engine::Session::with_new();
        for query in ["exp", "export"] {
            let exports: Vec<_> = palette_items(&session, query).into_iter().filter(|(_, label, _)| label == "Export…").collect();
            assert_eq!(exports.len(), 1, "query {query}");
            assert_eq!(exports[0].0, "app.exportDialog");
        }
        // Open…, Save As…, Audio/Video from File… and Notes had the same duplicates: every UI command is the only entry with its label.
        // Commands that need a value (Set Zoom's percent) are left out of the palette.
        for (id, label, _, params) in crate::UI_COMMANDS {
            if deckcraft_engine::cmd::needs_arguments(params) {
                continue;
            }
            let same: Vec<_> = palette_items(&session, &label.to_lowercase()).into_iter().filter(|(_, l, _)| l == label).collect();
            assert_eq!(same.len(), 1, "{label}");
            assert_eq!(same[0].0, *id, "{label}");
        }
    }
}
