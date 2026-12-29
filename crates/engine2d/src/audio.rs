use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::io::Cursor;

pub struct Audio {
    music: Option<Channel>,
    variable: Option<Channel>,
    // El flujo debe seguir vivo mientras se usen sus canales.
    output: Option<(OutputStream, OutputStreamHandle)>,
}

struct Channel {
    wav: &'static [u8],
    sink: Sink,
}

impl Audio {
    pub(super) fn open() -> Self {
        Self {
            music: None,
            variable: None,
            output: OutputStream::try_default().ok(),
        }
    }

    /// Reproduce un efecto independiente, sin interrumpir los anteriores.
    pub fn play(&mut self, wav: &'static [u8], volume: f32) {
        let Some((_, output)) = &self.output else {
            return;
        };
        if let Ok(source) = Decoder::new_wav(Cursor::new(wav)) {
            let _ = output.play_raw(source.convert_samples().amplify(volume.clamp(0.0, 1.0)));
        }
    }

    pub fn music(&mut self, wav: &'static [u8], volume: f32) {
        Self::update_loop(&mut self.music, &self.output, wav, volume, 1.0);
    }

    pub fn engine(&mut self, wav: &'static [u8], volume: f32, speed: f32) {
        Self::update_loop(&mut self.variable, &self.output, wav, volume, speed);
    }

    fn update_loop(
        channel: &mut Option<Channel>,
        output: &Option<(OutputStream, OutputStreamHandle)>,
        wav: &'static [u8],
        volume: f32,
        speed: f32,
    ) {
        let volume = volume.clamp(0.0, 1.0);
        let speed = speed.clamp(0.5, 2.0);
        if let Some(current) = channel
            && std::ptr::eq(current.wav, wav)
        {
            current.sink.set_volume(volume);
            current.sink.set_speed(speed);
            return;
        }
        let Some((_, output)) = output else {
            return;
        };
        if let Ok(source) = Decoder::new_looped(Cursor::new(wav))
            && let Ok(sink) = Sink::try_new(output)
        {
            sink.set_volume(volume);
            sink.set_speed(speed);
            sink.append(source);
            *channel = Some(Channel { wav, sink });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_without_device() {
        let mut audio = Audio {
            output: None,
            music: None,
            variable: None,
        };
        audio.play(b"", 1.0);
        audio.music(b"", 1.0);
        audio.engine(b"", 1.0, 1.0);
        assert!(audio.music.is_none() && audio.variable.is_none());
    }

    #[test]
    fn same_buffer_updates_independent_channels_without_reopening() {
        static WAV: &[u8] = b"same";
        let channel = || {
            let (sink, _) = Sink::new_idle();
            Some(Channel { wav: WAV, sink })
        };
        let mut audio = Audio {
            output: None,
            music: channel(),
            variable: channel(),
        };
        audio.music(WAV, 0.25);
        audio.engine(WAV, 0.75, 3.0);
        assert_eq!(audio.music.as_ref().unwrap().sink.volume(), 0.25);
        assert_eq!(audio.music.as_ref().unwrap().sink.speed(), 1.0);
        assert_eq!(audio.variable.as_ref().unwrap().sink.speed(), 2.0);
        audio.engine(WAV, 0.5, 0.0);
        assert_eq!(audio.variable.as_ref().unwrap().sink.speed(), 0.5);
    }
}
