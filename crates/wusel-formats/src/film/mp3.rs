// SPDX-License-Identifier: GPL-3.0-or-later

//! The sound of a film as MP3.

use crate::{Error, Result};
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::formats::{FormatReader, TrackType, probe::Hint};
use symphonia::core::io::MediaSourceStream;

pub struct Mp3 {
    file: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    samples: Vec<f32>,
}

impl Mp3 {
    pub fn new(data: Vec<u8>) -> Result<Mp3> {
        let bad = |m: &dyn std::fmt::Display| Error::Invalid(format!("MP3: {m}"));
        let source = MediaSourceStream::new(Box::new(std::io::Cursor::new(data)), Default::default());
        let mut hint = Hint::new();
        hint.with_extension("mp3");
        let file = symphonia::default::get_probe().probe(&hint, source, Default::default(), Default::default()).map_err(|e| bad(&e))?;
        let track = file.default_track(TrackType::Audio).ok_or_else(|| bad(&"no sound"))?;
        let kind = track.codec_params.as_ref().and_then(|c| c.audio()).ok_or_else(|| bad(&"no sound"))?;
        let decoder = symphonia::default::get_codecs().make_audio_decoder(kind, &AudioDecoderOptions::default()).map_err(|e| bad(&e))?;
        Ok(Mp3 { track: track.id, decoder, file, samples: Vec::new() })
    }

    /// A little more of it at the end of `pcm`; false: that was all.
    pub fn more(&mut self, channels: usize, pcm: &mut Vec<f32>) -> bool {
        let Ok(Some(packet)) = self.file.next_packet() else { return false };
        if packet.track_id != self.track {
            return true;
        }
        // (a broken piece is left out)
        if let Ok(sound) = self.decoder.decode(&packet) {
            let theirs = sound.spec().channels().count().max(1);
            self.samples.resize(sound.samples_interleaved(), 0.0);
            sound.copy_to_slice_interleaved(&mut self.samples);
            pcm.extend(self.samples.chunks_exact(theirs).flat_map(|s| (0..channels).map(|c| s[c.min(theirs - 1)])));
        }
        true
    }
}
