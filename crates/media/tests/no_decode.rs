// Added by Socratics, 2026. See MODIFICATIONS.md.
#![cfg(not(feature = "decode"))]

#[test]
fn playback_is_refused_without_decoders() {
    let err = deckcraft_media::decode_unavailable();
    assert!(err.contains("not available"));
}

fn fixture(name: &str) -> deckcraft_media::Bytes {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::sync::Arc::new(std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
}

#[test]
fn videos_are_probed_from_their_headers_but_not_playable() {
    for name in ["clip-h264.mp4", "clip-vp9.webm"] {
        let info = deckcraft_media::probe(&fixture(name)).unwrap();
        let video = info.video.as_ref().unwrap_or_else(|| panic!("{name}: no video"));
        assert!(video.width > 0 && video.height > 0 && info.duration_ms > 0, "{name}: {info:?}");
        assert!(!video.decodable && !info.playable(), "{name}: {info:?}");
    }
}

#[test]
fn audio_is_probed_from_its_headers_but_not_playable() {
    let opus = deckcraft_media::probe(&fixture("tone.opus")).unwrap();
    let a = opus.audio.as_ref().unwrap();
    assert_eq!((a.codec.as_str(), a.sample_rate, a.decodable), ("Opus", 48_000, false));
    assert!(a.channels > 0 && opus.duration_ms > 0, "{opus:?}");
    let mp3 = deckcraft_media::probe(&fixture("tone.mp3")).unwrap();
    assert_eq!(mp3.audio.as_ref().map(|a| (a.codec.as_str(), a.decodable)), Some(("MP3", false)));
    assert!(!mp3.playable());
}

#[test]
fn every_decode_path_says_playback_is_not_available() {
    let clip = fixture("clip-h264.mp4");
    let want = deckcraft_media::decode_unavailable();
    assert_eq!(deckcraft_media::audio::decode(&clip).unwrap_err().to_string(), want);
    assert_eq!(deckcraft_media::VideoDecoder::open(clip.clone()).err().map(|e| e.to_string()), Some(want.clone()));
    assert_eq!(deckcraft_media::poster_png(&clip, 0.0).unwrap_err().to_string(), want);
    assert_eq!(deckcraft_media::VideoFeed::new(clip).err().map(|e| e.to_string()), Some(want));
}
