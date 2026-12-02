// Added by Socratics, 2026. See MODIFICATIONS.md.
use deckcraft_engine::{Session, cmd};

#[test]
fn saved_files_carry_the_host_name() {
    assert!(deckcraft_model::brand::set_name("Socratics"));
    let mut s = Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let doc = &s.active().unwrap().doc;
    let pptx = cmd::file::save_bytes(doc, "pptx").unwrap();
    // docProps/app.xml is stored deflated; read it through the zip crate the pptx crate uses.
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(&pptx)).unwrap();
    let mut app = String::new();
    std::io::Read::read_to_string(&mut z.by_name("docProps/app.xml").unwrap(), &mut app).unwrap();
    assert!(app.contains("<Application>Socratics</Application>"), "{app}");
    assert!(!app.contains("DeckCraft"), "{app}");
    let pdf = cmd::file::save_bytes(doc, "pdf").unwrap();
    assert!(String::from_utf8_lossy(&pdf).contains("Socratics"));
}

#[test]
fn the_old_theme_name_still_finds_the_branded_theme() {
    deckcraft_model::brand::set_name("Socratics");
    let mut s = Session::new();
    s.execute("file.new", &serde_json::json!({"theme": "DeckCraft"})).unwrap();
    assert_eq!(s.active().unwrap().doc.masters[0].theme.name, deckcraft_model::brand::name());
    s.execute("design.theme", &serde_json::json!({"name": "DeckCraft"})).unwrap();
}
