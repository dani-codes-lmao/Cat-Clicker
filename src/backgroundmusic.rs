use rodio::{Decoder, OutputStream, Sink, Source};
use std::io::Cursor;

const MUSIC_BYTES: &[u8] = include_bytes!("../assets/sounds/backgroundmusic.mp3");
pub const SONG_LIST_JSON: &str = include_str!("../assets/sounds/songlist.json");

pub struct BackgroundMusic {
    _stream: Option<OutputStream>,
    _sink: Option<Sink>,
}

impl BackgroundMusic {
    pub fn new() -> Self {
        let Ok((stream, handle)) = OutputStream::try_default() else {
            return Self {
                _stream: None,
                _sink: None,
            };
        };

        let Ok(sink) = Sink::try_new(&handle) else {
            return Self {
                _stream: Some(stream),
                _sink: None,
            };
        };

        if let Ok(source) = Decoder::new(Cursor::new(MUSIC_BYTES)) {
            sink.set_volume(0.35);
            sink.append(source.repeat_infinite());
            sink.play();
        }

        Self {
            _stream: Some(stream),
            _sink: Some(sink),
        }
    }
}
