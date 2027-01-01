//! The `events` block of the agent layer's `settings.json`: which of the engine's own events are on
//! and the parameters they take. It never names a command to run: the events are the engine's, and the
//! code behind each one is fixed.

use serde::Deserialize;

use crate::team::memory::entries::AgentLayer;
use crate::team::memory::layers::Layers;
use crate::team::memory::settings;

/// The fewest and the most rejections of one label that start a proposed preference.
const MIN_AFTER: u32 = 1;
const MAX_AFTER: u32 = 50;

/// A piece of «dónde estás» that can be switched off.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TurnPiece {
    /// The work, the branch, the quoted passage and the open panel.
    Where,
    /// The threads the story has open.
    Threads,
    /// The roots the part names, and the ones set to always go.
    MentionedRoots,
}

/// What a file of settings says of the events: only what it changes.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RawEvents {
    turn_context: Option<Vec<TurnPiece>>,
    close_audit: Option<bool>,
    preference_from_rejections: Option<RawRejections>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct RawRejections {
    after: Option<u32>,
}

impl RawEvents {
    /// Whether every value is one the engine can use.
    pub(crate) fn valid(&self) -> bool {
        self.preference_from_rejections
            .as_ref()
            .and_then(|rejections| rejections.after)
            .is_none_or(|after| (MIN_AFTER..=MAX_AFTER).contains(&after))
    }
}

/// The events as they stand once every layer is laid over the defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Events {
    /// The pieces of «dónde estás» that are sent.
    pub(crate) turn_context: Vec<TurnPiece>,
    /// Whether closing a part flags the memories it left behind.
    pub(crate) close_audit: bool,
    /// How many rejections of one label in a part ask for a proposed preference.
    pub(crate) after: u32,
}

impl Default for Events {
    fn default() -> Self {
        Self {
            turn_context: vec![
                TurnPiece::Where,
                TurnPiece::Threads,
                TurnPiece::MentionedRoots,
            ],
            close_audit: true,
            after: 3,
        }
    }
}

impl Events {
    fn over(mut self, layer: &RawEvents) -> Self {
        if let Some(pieces) = &layer.turn_context {
            self.turn_context.clone_from(pieces);
        }
        if let Some(audit) = layer.close_audit {
            self.close_audit = audit;
        }
        if let Some(after) = layer
            .preference_from_rejections
            .as_ref()
            .and_then(|rejections| rejections.after)
        {
            self.after = after;
        }
        self
    }

    /// Whether the piece of «dónde estás» is sent.
    pub(crate) fn sends(&self, piece: TurnPiece) -> bool {
        self.turn_context.contains(&piece)
    }
}

/// The events of these layers: the defaults with the space's file and then the work's laid over them.
/// A file that does not validate is not used, as everywhere in the layer.
pub(crate) fn resolve(layers: &Layers) -> Events {
    [AgentLayer::Space, AgentLayer::Work]
        .into_iter()
        .filter_map(|layer| layers.text(layer, "settings.json").ok().flatten())
        .filter_map(|text| settings::read(&text).ok())
        .fold(Events::default(), |events, layer| {
            events.over(layer.events())
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(
        text: &str,
    ) -> Result<crate::team::memory::settings::Settings, crate::team::memory::settings::Fault> {
        crate::team::memory::settings::read(text)
    }

    #[test]
    fn the_events_have_defaults_and_a_layer_changes_only_what_it_says() {
        let defaults = Events::default();
        assert!(defaults.close_audit && defaults.after == 3);
        assert!(defaults.sends(TurnPiece::Threads));
        let layer = read(
            r#"{"version":1,"events":{"turnContext":["where"],"preferenceFromRejections":{"after":5}}}"#,
        )
        .unwrap_or_default();
        let set = Events::default().over(layer.events());
        assert_eq!(set.turn_context, [TurnPiece::Where]);
        assert!(set.close_audit, "a key nobody set keeps its default");
        assert_eq!(set.after, 5);
    }

    #[test]
    fn an_events_block_that_names_a_command_or_a_value_out_of_range_is_refused() {
        for text in [
            r#"{"version":1,"events":{"run":"rm -rf"}}"#,
            r#"{"version":1,"events":{"turnContext":["mood"]}}"#,
            r#"{"version":1,"events":{"preferenceFromRejections":{"after":0}}}"#,
            r#"{"version":1,"events":{"preferenceFromRejections":{"after":99}}}"#,
            r#"{"version":1,"events":{"closeAudit":"yes"}}"#,
        ] {
            assert_eq!(
                read(text).map(|_| ()),
                Err(crate::team::memory::settings::Fault::Invalid),
                "{text}"
            );
        }
    }
}
