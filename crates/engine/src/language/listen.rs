use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::store::{Store, read_setting, write_setting};

/// The installed system voice and the multiplier chosen for it.
#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[serde(default)]
pub struct ListenSettings {
    pub voice: Option<String>,
    pub speed: f64,
}

impl Default for ListenSettings {
    fn default() -> Self {
        Self {
            voice: None,
            speed: 1.0,
        }
    }
}

/// A voice already installed on this Mac.
#[derive(Serialize, TS)]
pub struct SpeechVoice {
    pub id: String,
    pub name: String,
    pub language: String,
}

/// Commands for a single sentence. Every callback carries its id, including after cancellation.
#[derive(Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SpeechControl {
    Speak {
        id: u32,
        text: String,
        voice: String,
        speed: f64,
    },
    Pause {
        id: u32,
    },
    Resume {
        id: u32,
    },
    Stop {
        id: u32,
    },
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SpeechPhase {
    Started,
    Finished,
    Failed,
}

#[derive(Clone, Debug, Serialize, TS)]
pub struct SpeechEvent {
    pub id: u32,
    pub phase: SpeechPhase,
}

pub(crate) fn settings(
    root: &Path,
    store: &mut Store,
    next: Option<ListenSettings>,
) -> Result<ListenSettings, EngineError> {
    if let Some(next) = next {
        if !(0.75..=1.5).contains(&next.speed) {
            return Err(EngineError::Invalid("speech speed is out of range".into()));
        }
        // What another version of the app keeps beside these fields stays.
        let mut kept: Map<String, Value> = read_setting(root, "listen")?.unwrap_or_default();
        if let Value::Object(fields) = serde_json::to_value(&next).map_err(std::io::Error::other)? {
            kept.extend(fields);
        }
        write_setting(root, store, "listen", Some(&kept))?;
        return Ok(next);
    }
    Ok(read_setting::<ListenSettings>(root, "listen")?
        .filter(|settings| (0.75..=1.5).contains(&settings.speed))
        .unwrap_or_default())
}
