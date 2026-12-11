//! The speech recognizer: NVIDIA's Parakeet TDT multilingual model, in sherpa-onnx's int8 export, run on
//! this Mac's CPU. It loads once, when the first dictation ends, and stays loaded.

use std::{path::PathBuf, sync::Mutex};

use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig, OfflineTransducerModelConfig};

static LOADED: Mutex<Option<(Vec<PathBuf>, OfflineRecognizer)>> = Mutex::new(None);

fn file(files: &[PathBuf], name: &str) -> Option<String> {
    files
        .iter()
        .find(|path| path.file_name().is_some_and(|found| found == name))
        .map(|path| path.to_string_lossy().into_owned())
}

fn load(files: &[PathBuf]) -> Option<OfflineRecognizer> {
    let mut config = OfflineRecognizerConfig::default();
    config.model_config.transducer = OfflineTransducerModelConfig {
        encoder: Some(file(files, "encoder.int8.onnx")?),
        decoder: Some(file(files, "decoder.int8.onnx")?),
        joiner: Some(file(files, "joiner.int8.onnx")?),
    };
    config.model_config.tokens = Some(file(files, "tokens.txt")?);
    config.model_config.model_type = Some("nemo_transducer".into());
    config.model_config.provider = Some("cpu".into());
    config.model_config.num_threads =
        std::thread::available_parallelism().map_or(2, |n| n.get().min(4)) as i32;
    config.decoding_method = Some("greedy_search".into());
    OfflineRecognizer::create(&config)
}

/// The text of `samples` (mono, at `rate` Hz). The model detects the language by itself.
pub(super) fn transcribe(files: &[PathBuf], samples: &[f32], rate: u32) -> Option<String> {
    let mut loaded = LOADED.lock().ok()?;
    if loaded.as_ref().is_none_or(|(held, _)| held != files) {
        *loaded = Some((files.to_vec(), load(files)?));
    }
    let (_, recognizer) = loaded.as_ref()?;
    let stream = recognizer.create_stream();
    stream.accept_waveform(i32::try_from(rate).ok()?, samples);
    recognizer.decode(&stream);
    Some(stream.get_result()?.text.trim().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the real model on a recorded Spanish sentence. It needs the model's files, so it is run by hand:
    /// `VIVARIUM_PARAKEET_DIR=<folder with the model's files> cargo test -p vivarium-app -- --ignored`.
    #[test]
    #[ignore = "needs the model's files and takes a few seconds"]
    fn recognizes_spanish() {
        let Some(folder) = std::env::var_os("VIVARIUM_PARAKEET_DIR").map(PathBuf::from) else {
            return;
        };
        let files: Vec<PathBuf> = [
            "encoder.int8.onnx",
            "decoder.int8.onnx",
            "joiner.int8.onnx",
            "tokens.txt",
        ]
        .iter()
        .map(|name| folder.join(name))
        .collect();
        let wave = sherpa_onnx::Wave::read(&folder.join("test_wavs/es.wav").to_string_lossy());
        let Some(wave) = wave else { return };
        let text = transcribe(
            &files,
            wave.samples(),
            u32::try_from(wave.sample_rate()).unwrap_or(16_000),
        );
        eprintln!("recognized: {text:?}");
        assert!(text.is_some_and(|text| !text.is_empty()));
    }
}
