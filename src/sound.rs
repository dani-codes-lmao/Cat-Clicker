use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use std::io::Cursor;

const MEOW_BYTES: &[u8] = include_bytes!("../assets/sounds/meow.mp3");

pub struct SoundPlayer {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
}

impl SoundPlayer {
    pub fn new() -> Self {
        match OutputStream::try_default() {
            Ok((stream, handle)) => Self {
                _stream: Some(stream),
                handle: Some(handle),
            },
            Err(_) => Self {
                _stream: None,
                handle: None,
            },
        }
    }

    pub fn play_meow(&self, volume: f32) {
        if let Some(handle) = &self.handle {
            if let Ok(sink) = Sink::try_new(handle) {
                if let Ok(source) = Decoder::new(Cursor::new(MEOW_BYTES)) {
                    sink.set_volume(volume.clamp(0.0, 1.0));
                    sink.append(source);
                    sink.detach();
                }
            }
        }
    }
}
