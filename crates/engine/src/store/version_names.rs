//! The names the versions of the author's folder are given, all of them. They are part of her history, and Vivarium
//! reads it back by these words: one is never changed without still reading the old one.

/// A version Vivarium records by itself.
pub(crate) const AUTOMATIC: &str = "Automática";

/// What the name of a version the author asked for starts with: the interface shows what follows.
pub(crate) const NAMED_PREFIX: &str = "Versión con nombre: ";

/// The first words of the version a finished cycle close makes.
pub(crate) const CYCLE_CLOSED: &str = "Ciclo cerrado: ";

/// The last words of the version a bring-in makes.
pub(crate) const BROUGHT_IN: &str = " traído a Vivarium";
/// The first words of the version that keeps a folder as it was before a bring-in.
pub(crate) const BEFORE_BRING_IN: &str = "Antes de traer ";
/// The last words of the version that goes back from a bring-in.
pub(crate) const GONE_BACK: &str = " vuelve a como estaba";
/// The version that keeps the author space as it was before its works were brought in.
pub(crate) const BEFORE_SPACE: &str = "Antes de traer el espacio";

/// The version that holds what another program wrote.
pub(crate) const OUTSIDE: &str = "Cambio hecho fuera de Vivarium";
/// The version that holds the text the author had typed and not saved.
pub(crate) const UNSAVED: &str = "Tu texto sin guardar";

/// The version kept before the first conversion of the roots.
pub(crate) const BEFORE_CONVERSION: &str = "Antes de convertir al formato nuevo";
/// The version kept before templates or their roots change.
pub(crate) const BEFORE_TEMPLATES: &str = "Antes de cambiar las plantillas";
/// The version kept before the species or the levels change.
pub(crate) const BEFORE_SPECIES: &str = "Antes de cambiar de especie";

/// The version a publication keeps. A second one of the same day is numbered, since the list of versions says only the
/// day of those of other days.
pub(crate) fn publication(day: &str, number: usize) -> String {
    if number <= 1 {
        format!("Publicada el {day}")
    } else {
        format!("Publicada el {day} ({number})")
    }
}

/// What another device of the author had, kept beside what is here.
pub(crate) fn kept_from(device: &str) -> String {
    format!("Versión de {device}")
}

/// What was taken whole from another device.
pub(crate) fn brought_from(device: &str) -> String {
    format!("Traído de {device}")
}

/// What a phone had when it was last here.
pub(crate) fn state_of(device: &str) -> String {
    format!("Estado de {device}")
}

/// The merge of a phone's work with this one.
pub(crate) fn synced_with(device: &str) -> String {
    format!("Sincronizado con {device}")
}
