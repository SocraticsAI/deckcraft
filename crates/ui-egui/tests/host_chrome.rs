// Added by Socratics, 2026. See MODIFICATIONS.md.
//! An embedding host's switches: what DeckCraft's own chrome shows, and the host's palette.
use deckcraft_engine::Session;
use deckcraft_ui_egui::{Chrome, Services, SlideApp};
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

const HIDDEN: Chrome = Chrome { title_bar: false, backstage: false, about: false, palette: false, ribbon: true, sources: false };

fn app(chrome: Chrome) -> SlideApp {
    let mut app = SlideApp::new(Session::new(), Services::default());
    app.chrome = chrome;
    app
}

fn harness(chrome: Chrome) -> Harness<'static, SlideApp> {
    Harness::builder().with_context_setup(deckcraft_ui_egui::framework::install_headless).with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SlideApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app(chrome),
    )
}

fn with_presentation(chrome: Chrome) -> Harness<'static, SlideApp> {
    let mut h = harness(chrome);
    h.state_mut().run("file.new", json!({})).unwrap();
    h.state_mut().session.mac_keys = false;
    h.run_steps(3);
    h
}

#[test]
fn backstage_about_and_palette_commands_are_refused_when_hidden() {
    let mut a = app(HIDDEN);
    for id in ["app.home", "app.backstage", "app.about", "app.checkUpdates", "app.palette", "app.preferences"] {
        let err = a.run(id, json!({})).unwrap_err();
        assert!(err.contains("not available"), "{id}: {err}");
    }
    assert!(a.backstage.is_none());
    assert!(a.dialog.is_none());
    assert!(a.palette.is_none());
}

#[test]
fn no_start_screen_without_documents_when_backstage_hidden() {
    let mut shown = harness(Chrome::default());
    shown.run_steps(3);
    assert!(shown.state().backstage.is_some(), "upstream shows the start screen with nothing open");
    let mut h = harness(HIDDEN);
    h.run_steps(3);
    assert!(h.state().backstage.is_none(), "sync_backstage must not force the start screen");
}

#[test]
fn hidden_title_bar_and_file_tab_are_not_drawn() {
    let shown = with_presentation(Chrome::default());
    assert!(shown.query_by_label("Window title bar").is_some());
    assert!(shown.query_by_label("File").is_some());
    let h = with_presentation(HIDDEN);
    assert!(h.query_by_label("Window title bar").is_none(), "the title bar is hidden");
    assert!(h.query_by_label("File").is_none(), "the File tab is hidden");
    assert!(h.query_by_label("Home").is_some(), "the other ribbon tabs stay");
}

#[test]
fn file_palette_and_preferences_shortcuts_do_nothing_when_hidden() {
    let ctrl = Modifiers::COMMAND;
    let presses = [(Modifiers::ALT, Key::F), (ctrl, Key::P), (ctrl | Modifiers::SHIFT, Key::P), (ctrl, Key::Comma)];
    let mut shown = with_presentation(Chrome::default());
    shown.key_press_modifiers(Modifiers::ALT, Key::F);
    shown.run_steps(2);
    assert!(shown.state().backstage_open(), "upstream Alt+F opens the File tab");
    let mut h = with_presentation(HIDDEN);
    for (m, k) in presses {
        h.key_press_modifiers(m, k);
        h.run_steps(2);
        let a = h.state();
        assert!(a.backstage.is_none() && a.palette.is_none() && a.dialog.is_none(), "{m:?}+{k:?} opened something");
    }
}

#[test]
fn hidden_about_and_palette_leave_the_menu_tree() {
    let labels = |chrome: Chrome| -> Vec<&'static str> {
        deckcraft_ui_egui::menus::menu_tree_for(chrome).into_iter().flat_map(|(_, items)| items.into_iter().map(|(_, id)| id)).collect()
    };
    let all = labels(Chrome::default());
    let hidden = labels(HIDDEN);
    for id in ["app.about", "app.checkUpdates", "app.palette"] {
        assert!(all.contains(&id), "{id} is in the default menus");
        assert!(!hidden.contains(&id), "{id} is hidden");
    }
}

#[test]
fn defaults_keep_everything() {
    assert_eq!(Chrome::default(), Chrome { title_bar: true, backstage: true, about: true, palette: true, ribbon: true, sources: false });
}

#[test]
fn host_tokens_replace_light_and_dark() {
    use deckcraft_ui_egui::theme::{self, Tokens};
    let mut light = Tokens::light();
    light.accent = egui::Color32::from_rgb(0x10, 0x7C, 0x41);
    let mut dark = Tokens::dark();
    dark.accent = egui::Color32::from_rgb(0x5C, 0xC5, 0x87);
    let upstream = Tokens::light().accent;
    assert_ne!(upstream, light.accent, "upstream colours before the host sets its own");
    let mut h = harness(HIDDEN);
    h.run_steps(3);
    let accent = |h: &Harness<'_, SlideApp>| h.ctx.global_style().visuals.hyperlink_color;
    assert_eq!(accent(&h), upstream);
    theme::set_host_tokens(light, dark);
    assert_eq!(Tokens::light().accent, light.accent);
    assert_eq!(Tokens::dark().accent, dark.accent);
    // An open window picks them up on its next pass once the host asks for a restyle.
    h.state_mut().restyle();
    h.run_steps(2);
    assert_eq!(accent(&h), light.accent);
}

const SEARCH: &str = "Search commands (⇧⌘P)";

#[test]
fn a_shown_title_bar_has_no_search_when_the_palette_is_hidden() {
    let shown = with_presentation(Chrome::default());
    assert!(shown.query_by_label(SEARCH).is_some(), "upstream title bar has Search");
    let h = with_presentation(Chrome { palette: false, ..Chrome::default() });
    assert!(h.query_by_label("Window title bar").is_some(), "the title bar stays");
    assert!(h.query_by_label(SEARCH).is_none(), "Search opens the palette, so it goes with it");
}

fn file_tab(chrome: Chrome) -> Harness<'static, SlideApp> {
    let mut h = with_presentation(chrome);
    h.state_mut().run("app.backstage", json!({})).unwrap();
    h.run_steps(3);
    assert!(h.state().backstage_open());
    h
}

#[test]
fn a_shown_file_tab_has_no_about_when_about_is_hidden() {
    let shown = file_tab(Chrome::default());
    assert!(shown.query_all_by_label("About").next().is_some(), "upstream File tab has About");
    let mut h = file_tab(Chrome { about: false, ..Chrome::default() });
    assert!(h.query_all_by_label("About").next().is_none(), "no About in the side menu");
    assert!(h.query_all_by_label("Options").next().is_some(), "Options stays");
    let err = h.state_mut().run("app.backstage", json!({"page": "about"})).unwrap_err();
    assert!(err.contains("not available"), "{err}");
    // Walking the side menu by keyboard never lands on it either.
    for _ in 0..12 {
        h.key_press(Key::ArrowDown);
        h.run_steps(1);
        assert_ne!(h.state().backstage.as_ref().map(|b| b.page.id()), Some("about"));
    }
}

#[test]
fn a_shown_file_tab_has_no_options_when_the_palette_is_hidden() {
    let shown = file_tab(Chrome::default());
    assert!(shown.query_all_by_label("Options").next().is_some(), "upstream File tab has Options");
    let h = file_tab(Chrome { palette: false, ..Chrome::default() });
    assert!(h.query_all_by_label("Options").next().is_none(), "Options opens Preferences, so it goes with it");
    assert!(h.query_all_by_label("About").next().is_some(), "About stays");
}

#[test]
fn hidden_ribbon_takes_tabs_body_and_quick_access_out() {
    let shown = with_presentation(Chrome::default());
    assert!(shown.query_by_label("Home").is_some(), "upstream shows the ribbon tabs");
    assert!(shown.query_by_label("Customize Quick Access Toolbar").is_some(), "upstream shows the quick access toolbar");
    let h = with_presentation(Chrome { ribbon: false, ..Chrome::default() });
    for tab in ["Home", "Insert", "File", "View"] {
        assert!(h.query_by_label(tab).is_none(), "{tab} tab is hidden");
    }
    assert!(h.query_by_label("Customize Quick Access Toolbar").is_none(), "the quick access toolbar is hidden");
    assert!(h.query_by_label("Window title bar").is_some(), "the title bar stays");
    assert!(h.query_by_label(SEARCH).is_some(), "Search stays");
}

#[test]
fn hidden_ribbon_leaves_shortcuts_and_commands_alone() {
    let mut h = with_presentation(Chrome { ribbon: false, ..Chrome::default() });
    h.key_press_modifiers(Modifiers::ALT, Key::F);
    h.run_steps(2);
    assert!(h.state().backstage_open(), "Alt+F is a shortcut, not the ribbon");
    assert!(h.state_mut().run("app.palette", json!({})).is_ok(), "commands still run");
}

#[test]
fn the_ribbon_switch_is_independent_of_the_others() {
    let h = with_presentation(Chrome { title_bar: false, backstage: false, about: false, palette: false, ribbon: true, sources: false });
    assert!(h.query_by_label("Home").is_some(), "the ribbon stays when everything else is hidden");
    assert!(h.query_by_label("Window title bar").is_none());
    let h = with_presentation(Chrome { ribbon: false, ..Chrome::default() });
    assert!(h.query_by_label("Window title bar").is_some() && h.state().chrome.about && h.state().chrome.palette);
}
