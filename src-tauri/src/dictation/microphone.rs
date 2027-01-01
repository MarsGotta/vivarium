//! The microphone. Samples are kept in memory only, until the author stops: the audio is never written
//! to a file and never leaves the process.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use cpal::{
    Error, ErrorKind, FromSample, SampleFormat, SizedSample, Stream,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use vivarium_engine::DictationFailure;

/// The seconds of the longest dictation: ten minutes, more than one needs.
const LONGEST: usize = 10 * 60;

pub(super) struct Capture {
    stream: Stream,
    heard: Arc<Heard>,
    rate: u32,
}

/// What the microphone has given, as mono samples, and whether it gives no more.
struct Heard {
    samples: Mutex<Vec<f32>>,
    limit: usize,
    ended: AtomicBool,
}

impl Heard {
    fn new(rate: u32) -> Self {
        Self {
            samples: Mutex::default(),
            limit: LONGEST * rate as usize,
            ended: AtomicBool::new(false),
        }
    }

    fn keep<T>(&self, data: &[T], channels: usize)
    where
        T: SizedSample,
        f32: FromSample<T>,
    {
        let Ok(mut held) = self.samples.lock() else {
            return;
        };
        for frame in data.chunks(channels) {
            if held.len() >= self.limit {
                self.ended.store(true, Ordering::Relaxed);
                return;
            }
            let sum: f32 = frame.iter().map(|sample| sample.to_sample::<f32>()).sum();
            held.push(sum / frame.len() as f32);
        }
    }

    /// After a stutter, or a change of device that the system follows by itself, the microphone goes on. Any other error is its end: it was
    /// unplugged, or it changed how it works.
    fn failed(&self, error: &Error) {
        let goes_on = matches!(
            error.kind(),
            ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
        );
        if !goes_on {
            self.ended.store(true, Ordering::Relaxed);
        }
    }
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
    heard: &Arc<Heard>,
) -> Result<Stream, Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels()).max(1);
    let (hears, fails) = (Arc::clone(heard), Arc::clone(heard));
    device.build_input_stream(
        (*config).into(),
        move |data: &[T], _: &_| hears.keep(data, channels),
        move |error| fails.failed(&error),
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
    let heard = Arc::new(Heard::new(config.sample_rate()));
    let stream = match config.sample_format() {
        SampleFormat::I16 => input::<i16>(&device, &config, &heard),
        SampleFormat::I32 => input::<i32>(&device, &config, &heard),
        SampleFormat::F32 => input::<f32>(&device, &config, &heard),
        _ => return Err(DictationFailure::Failed),
    }
    .map_err(|error| failure(&error))?;
    stream.play().map_err(|error| failure(&error))?;
    Ok(Capture {
        stream,
        heard,
        rate: config.sample_rate(),
    })
}

impl Capture {
    /// How loud the last tenth of a second was, from 0 to 1. Only a number leaves here, never audio.
    pub(super) fn level(&self) -> f32 {
        let Ok(held) = self.heard.samples.lock() else {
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

    /// Whether the microphone has stopped by itself.
    pub(super) fn ended(&self) -> bool {
        self.heard.ended.load(Ordering::Relaxed)
    }

    /// Stops listening and hands over what was heard, as mono samples, with their rate.
    pub(super) fn finish(self) -> (Vec<f32>, u32) {
        drop(self.stream);
        let samples = self
            .heard
            .samples
            .lock()
            .map(|mut held| std::mem::take(&mut *held))
            .unwrap_or_default();
        (samples, self.rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dictation_lasts_ten_minutes_whatever_the_rate_of_the_microphone_and_then_it_ends() {
        assert_eq!(Heard::new(96_000).limit, 2 * Heard::new(48_000).limit);
        let heard = Heard::new(10);
        heard.keep(&vec![0.5_f32; 2 * 10 * LONGEST], 2);
        assert!(!heard.ended.load(Ordering::Relaxed), "ten minutes fit");
        heard.keep(&[0.5_f32, 0.5], 2);
        assert!(heard.ended.load(Ordering::Relaxed));
        assert_eq!(heard.samples.lock().map(|held| held.len()).ok(), Some(6000));
    }

    #[test]
    fn a_microphone_that_is_unplugged_has_ended_and_one_that_stutters_has_not() {
        let heard = Heard::new(48_000);
        heard.failed(&ErrorKind::Xrun.into());
        assert!(!heard.ended.load(Ordering::Relaxed));
        heard.failed(&ErrorKind::DeviceNotAvailable.into());
        assert!(heard.ended.load(Ordering::Relaxed));
    }
}
