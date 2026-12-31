use rodio::{Decoder, OutputStream, Sink, Source};
use std::io::Cursor;

const MUSIC_BYTES: &[u8] = include_bytes!("../assets/sounds/backgroundmusic.mp3");
pub const SONG_LIST_JSON: &str = include_str!("../assets/sounds/songlist.json");

pub struct BackgroundMusic {
    _stream: Option<OutputStream>,
    sink: Option<Sink>,
}

impl BackgroundMusic {
    pub fn new() -> Self {
        let Ok((stream, handle)) = OutputStream::try_default() else {
            return Self {
                _stream: None,
                sink: None,
            };
        };

        let Ok(sink) = Sink::try_new(&handle) else {
            return Self {
                _stream: Some(stream),
                sink: None,
            };
        };

        if let Ok(source) = Decoder::new(Cursor::new(MUSIC_BYTES)) {
            sink.set_volume(0.35);
            sink.append(source.repeat_infinite());
            sink.play();
        }

        Self {
            _stream: Some(stream),
            sink: Some(sink),
        }
    }

    pub fn set_volume(&self, volume: f32) {
        if let Some(sink) = &self.sink {
            sink.set_volume(volume.clamp(0.0, 1.0));
        }
    }
}
