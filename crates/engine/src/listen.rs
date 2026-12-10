use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ts_rs::TS;

use crate::{
    EngineError,
    store::{self, Store},
};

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
    let _lock = next
        .as_ref()
        .map(|_| store::review::lock(root))
        .transpose()?;
    let mut file = store::review::space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    if let Some(next) = next {
        if !(0.75..=1.5).contains(&next.speed) {
            return Err(EngineError::Invalid("speech speed is out of range".into()));
        }
        let fields = serde_json::to_value(&next).map_err(std::io::Error::other)?;
        let mut existing = data
            .get("listen")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if let Value::Object(fields) = fields {
            existing.extend(fields);
        }
        let value = Value::Object(existing);
        if data.get("listen") != Some(&value) {
            data.insert("listen".into(), value);
            file.save(store, &data)?;
        }
        return Ok(next);
    }
    Ok(data
        .remove("listen")
        .and_then(|value| serde_json::from_value::<ListenSettings>(value).ok())
        .filter(|settings| (0.75..=1.5).contains(&settings.speed))
        .unwrap_or_default())
}
