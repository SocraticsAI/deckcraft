// Added by Socratics, 2026. See MODIFICATIONS.md.
//! A deck's video survives a save and reopen byte for byte, with or without the decoders
//! (`media-decode`).
use deckcraft_engine::{Session, cmd};
use serde_json::json;

const CLIP: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../media/tests/fixtures/clip-h264.mp4");

/// The video bytes of the only video in `doc`.
fn video_bytes(doc: &deckcraft_model::Presentation) -> Vec<u8> {
    let videos: Vec<_> = doc.media.iter().filter(|m| m.content_type.starts_with("video/")).collect();
    assert_eq!(videos.len(), 1, "{:?}", doc.media.iter().map(|m| (&m.name, &m.content_type)).collect::<Vec<_>>());
    videos[0].data.to_vec()
}

#[test]
fn a_saved_video_is_kept_byte_for_byte() {
    let clip = std::fs::read(CLIP).unwrap();
    let mut s = Session::with_new();
    let r = s.execute("insert.video", &json!({"path": CLIP})).unwrap();
    assert_eq!(r["playable"], deckcraft_engine::media::DECODE, "{r}");
    let doc = &s.active().unwrap().doc;
    assert_eq!(video_bytes(doc), clip);
    for (format, name) in [("pptx", "deck.pptx"), ("deckcraft", "deck.deckcraft")] {
        let saved = cmd::file::save_bytes(doc, format).unwrap();
        let reopened = cmd::file::open_presentation(name, &saved).unwrap();
        assert!(video_bytes(&reopened) == clip, "{format}: the video bytes changed");
    }
}

#[cfg(not(feature = "media-decode"))]
#[test]
fn playback_is_refused_without_decoders() {
    let mut s = Session::with_new();
    let r = s.execute("insert.video", &json!({"path": CLIP})).unwrap();
    assert!(r["warning"].as_str().is_some_and(|w| w.contains("not available in this build")), "{r}");
    assert!(s.active().unwrap().doc.media.iter().all(|m| !m.content_type.starts_with("image/")), "no poster frame is made");
    for cmd in ["media.play", "media.toggle", "media.posterFrame"] {
        let e = s.execute(cmd, &json!({})).unwrap_err().to_string();
        assert!(e.contains("not available in this build"), "{cmd}: {e}");
    }
    let info = s.execute("media.info", &json!({})).unwrap();
    assert!(info["probe"]["video"]["width"].as_u64().is_some_and(|w| w > 0), "probed from the headers: {info}");
}
