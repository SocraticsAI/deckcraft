// Added by Socratics, 2026. See MODIFICATIONS.md.
use deckcraft_model::brand;

#[test]
fn name_defaults_then_first_set_wins() {
    assert_eq!(brand::name(), brand::DEFAULT_NAME);
    assert!(!brand::set_name("   "));
    assert!(brand::set_name("Socratics"));
    assert!(!brand::set_name("Other"));
    assert_eq!(brand::name(), "Socratics");
}
