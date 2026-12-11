//! The microphone. Samples are kept in memory only, until the author stops: the audio is never written
//! to a file and never leaves the process.

use std::sync::{Arc, Mutex};

use cpal::{
    Error, ErrorKind, FromSample, SampleFormat, SizedSample, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use vivarium_engine::DictationFailure;

/// Ten minutes of audio at the highest rate a microphone offers: more than one dictation needs.
const LIMIT: usize = 10 * 60 * 48_000;

pub(super) struct Capture {
    stream: Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    rate: u32,
}

fn failure(error: &Error) -> DictationFailure {
    match error.kind() {
        ErrorKind::PermissionDenied => DictationFailure::PermissionDenied,
        ErrorKind::DeviceNotAvailable | ErrorKind::HostUnavailable => {
            DictationFailure::NoMicrophone
        }
        _ => DictationFailure::Failed,
    }
}

fn input<T>(
    device: &cpal::Device,
    config: &cpal::SupportedStreamConfig,
    samples: &Arc<Mutex<Vec<f32>>>,
) -> Result<Stream, Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels()).max(1);
    let samples = Arc::clone(samples);
    device.build_input_stream(
        (*config).into(),
        move |data: &[T], _: &_| {
            let Ok(mut held) = samples.lock() else { return };
            for frame in data.chunks(channels) {
                if held.len() >= LIMIT {
                    return;
                }
                let sum: f32 = frame.iter().map(|sample| sample.to_sample::<f32>()).sum();
                held.push(sum / frame.len() as f32);
            }
        },
        |_| {},
        None,
    )
}

/// Opens the default microphone and starts listening.
pub(super) fn open() -> Result<Capture, DictationFailure> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or(DictationFailure::NoMicrophone)?;
    let config = device
        .default_input_config()
        .map_err(|error| failure(&error))?;
    let samples = Arc::new(Mutex::new(Vec::new()));
    let stream = match config.sample_format() {
        SampleFormat::I16 => input::<i16>(&device, &config, &samples),
        SampleFormat::I32 => input::<i32>(&device, &config, &samples),
        SampleFormat::F32 => input::<f32>(&device, &config, &samples),
        _ => return Err(DictationFailure::Failed),
    }
    .map_err(|error| failure(&error))?;
    stream.play().map_err(|error| failure(&error))?;
    Ok(Capture {
        stream,
        samples,
        rate: config.sample_rate(),
    })
}

impl Capture {
    /// How loud the last tenth of a second was, from 0 to 1. Only a number leaves here, never audio.
    pub(super) fn level(&self) -> f32 {
        let Ok(held) = self.samples.lock() else {
            return 0.0;
        };
        let window = usize::try_from(self.rate / 10).unwrap_or(0).max(1);
        let tail = &held[held.len().saturating_sub(window)..];
        if tail.is_empty() {
            return 0.0;
        }
        let power = tail.iter().map(|sample| sample * sample).sum::<f32>() / tail.len() as f32;
        (power.sqrt() * 6.0).min(1.0)
    }

    /// Stops listening and hands over what was heard, as mono samples, with their rate.
    pub(super) fn finish(self) -> (Vec<f32>, u32) {
        drop(self.stream);
        let samples = self
            .samples
            .lock()
            .map(|mut held| std::mem::take(&mut *held))
            .unwrap_or_default();
        (samples, self.rate)
    }
}
