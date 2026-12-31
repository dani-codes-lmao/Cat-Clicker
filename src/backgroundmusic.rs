use rodio::{Decoder, OutputStream, Sink, Source};
use std::io::Cursor;
use std::time::{Duration, Instant};

const MUSIC_BYTES: &[u8] = include_bytes!("../assets/sounds/backgroundmusic.mp3");

pub struct BackgroundMusic {
    _stream: Option<OutputStream>,
    sink: Option<Sink>,
    started_at: Instant,
    total_duration: Duration,
}

impl BackgroundMusic {
    pub fn new() -> Self {
        let total_duration = Decoder::new(Cursor::new(MUSIC_BYTES))
            .ok()
            .and_then(|d| d.total_duration())
            .unwrap_or(Duration::from_secs(1560));

        let Ok((stream, handle)) = OutputStream::try_default() else {
            return Self {
                _stream: None,
                sink: None,
                started_at: Instant::now(),
                total_duration,
            };
        };

        let Ok(sink) = Sink::try_new(&handle) else {
            return Self {
                _stream: Some(stream),
                sink: None,
                started_at: Instant::now(),
                total_duration,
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
            started_at: Instant::now(),
            total_duration,
        }
    }

    pub fn set_volume(&self, volume: f32) {
        if let Some(sink) = &self.sink {
            sink.set_volume(volume.clamp(0.0, 1.0));
        }
    }

    pub fn elapsed_seconds(&self) -> u64 {
        let total_secs = self.total_duration.as_secs().max(1);
        self.started_at.elapsed().as_secs() % total_secs
    }
}
