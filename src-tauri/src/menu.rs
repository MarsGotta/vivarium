//! The macOS menu bar. It holds no product logic: each item of «Árbol», «Ver» and «Edición» names an action and, when the author
//! chooses it, the app tells the window which one (the `app-menu` event); the screen runs the same handler its own button
//! runs. The screen also tells the menu which actions it can do now (`set_menu_state`), so an item is unavailable when its
//! button is. Every action the canvas draws for «Árbol» and «Ver» is here.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::menu::{Menu, MenuBuilder, MenuItem, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Wry};
use vivarium_engine::{Level, Line};

/// The event the window listens to: its payload is the id of the action the author chose.
pub(crate) const EVENT: &str = "app-menu";

/// One item that runs an action of the screen.
#[derive(Clone, Copy)]
pub(crate) struct Entry {
    /// The action the window runs.
    pub(crate) id: &'static str,
    /// What the menu says.
    pub(crate) label: &'static str,
    /// Its shortcut, as Tauri writes one.
    pub(crate) key: Option<&'static str>,
}

const fn entry(id: &'static str, label: &'static str, key: Option<&'static str>) -> Option<Entry> {
    Some(Entry { id, label, key })
}

/// The actions of «Árbol», in the order `MenusEscribir` draws them; `None` is a line between two groups. A label that names a
/// level is only what the menu says with no work open: the window sends the words of the open work (`set_menu_state`). One
/// item waits for its screen; the commented line is where it goes.
#[rustfmt::skip]
pub(crate) const TREE: &[Option<Entry>] = &[
    entry("newBranch", "Nueva rama", Some("Cmd+N")),
    entry("newRoot", "Nueva raíz…", Some("Cmd+Shift+N")),
    entry("addMaterial", "Añadir material…", None),
    None,
    entry("review", "Revisar", Some("Cmd+Alt+R")),
    entry("draft", "Pedir borrador", Some("Cmd+Alt+B")),
    entry("publish", "Marcar como publicada…", None),
    entry("close", "Cerrar ciclo…", None),
    None,
    entry("listen", "Escuchar", Some("Cmd+Alt+L")),
    entry("focus", "Modo foco", Some("Ctrl+Cmd+F")),
    None,
    entry("treeSettings", "Ajustes del árbol…", None),
    entry("publishWork", "Publicar la obra…", None),
    entry("reveal", "Mostrar en el Finder", None),
];

/// The actions of «Ver».
pub(crate) const VIEW: &[Option<Entry>] = &[
    Some(Entry {
        id: "navigator",
        label: "Mostrar u ocultar el navegador",
        key: Some("Ctrl+Cmd+S"),
    }),
    Some(Entry {
        id: "panel",
        label: "Mostrar u ocultar el panel",
        key: Some("Cmd+Alt+0"),
    }),
    None,
    Some(Entry {
        id: "map",
        label: "Mapa",
        key: None,
    }),
    Some(Entry {
        id: "metrics",
        label: "Métricas",
        key: None,
    }),
];

/// The actions of «Edición» that the screen runs, after the system's own.
pub(crate) const EDIT: &[Option<Entry>] = &[Some(Entry {
    id: "search",
    label: "Buscar en toda la obra",
    key: Some("Cmd+Shift+F"),
})];

/// The one item of «Ayuda»: the app answers it itself, so that it works when the window does not.
pub(crate) const RECORD: &str = "showRecord";
const HELP: &str = "help";
const RECORD_WORDS: &str = "Mostrar el registro de errores en el Finder";

/// Every item that names an action of the screen, in the order the menu bar lists them.
fn actions() -> impl Iterator<Item = &'static Entry> {
    TREE.iter().chain(VIEW).chain(EDIT).flatten()
}

/// The items that act on the open work, by action id: what `set_menu_state` switches.
#[derive(Default)]
pub(crate) struct Items(Mutex<HashMap<&'static str, MenuItem<Wry>>>);

fn item(
    app: &AppHandle,
    entry: &Entry,
    items: &mut HashMap<&'static str, MenuItem<Wry>>,
) -> tauri::Result<MenuItem<Wry>> {
    let mut builder = MenuItemBuilder::with_id(entry.id, entry.label).enabled(false);
    if let Some(key) = entry.key {
        builder = builder.accelerator(key);
    }
    let made = builder.build(app)?;
    items.insert(entry.id, made.clone());
    Ok(made)
}

fn group(
    app: &AppHandle,
    title: &str,
    entries: &[Option<Entry>],
    items: &mut HashMap<&'static str, MenuItem<Wry>>,
) -> tauri::Result<tauri::menu::Submenu<Wry>> {
    let mut menu = SubmenuBuilder::new(app, title);
    for entry in entries {
        menu = match entry {
            Some(entry) => menu.item(&item(app, entry, items)?),
            None => menu.separator(),
        };
    }
    menu.build()
}

fn edit_menu(
    app: &AppHandle,
    items: &mut HashMap<&'static str, MenuItem<Wry>>,
) -> tauri::Result<tauri::menu::Submenu<Wry>> {
    let mut menu = SubmenuBuilder::new(app, "Edición")
        .undo_with_text("Deshacer")
        .redo_with_text("Rehacer")
        .separator()
        .cut_with_text("Cortar")
        .copy_with_text("Copiar")
        .paste_with_text("Pegar")
        .select_all_with_text("Seleccionar todo")
        .separator();
    for entry in EDIT.iter().flatten() {
        menu = menu.item(&item(app, entry, items)?);
    }
    menu.build()
}

fn build(
    app: &AppHandle,
    items: &mut HashMap<&'static str, MenuItem<Wry>>,
) -> tauri::Result<Menu<Wry>> {
    let settings = MenuItemBuilder::with_id("settings", "Ajustes…")
        .accelerator("Cmd+,")
        .build(app)?;
    let vivarium = SubmenuBuilder::new(app, "Vivarium")
        .about_with_text("Acerca de Vivarium", None)
        .separator()
        .item(&settings)
        .separator()
        .services_with_text("Servicios")
        .separator()
        .hide_with_text("Ocultar Vivarium")
        .hide_others_with_text("Ocultar otros")
        .show_all_with_text("Mostrar todo")
        .separator()
        .quit_with_text("Salir de Vivarium")
        .build()?;
    let file = SubmenuBuilder::new(app, "Archivo")
        .close_window_with_text("Cerrar ventana")
        .build()?;
    let edit = edit_menu(app, items)?;
    let tree = group(app, "Árbol", TREE, items)?;
    let view = group(app, "Ver", VIEW, items)?;
    let window = SubmenuBuilder::new(app, "Ventana")
        .minimize_with_text("Minimizar")
        .maximize_with_text("Zoom")
        .separator()
        .bring_all_to_front_with_text("Traer todo al frente")
        .build()?;
    let record = MenuItemBuilder::with_id(RECORD, RECORD_WORDS).build(app)?;
    let help = SubmenuBuilder::with_id(app, HELP, "Ayuda")
        .item(&record)
        .build()?;
    MenuBuilder::new(app)
        .items(&[&vivarium, &file, &edit, &tree, &view, &window, &help])
        .build()
}

/// Puts the menu bar on the app and sends what the author chooses to the window.
pub(crate) fn install(app: &AppHandle) -> tauri::Result<()> {
    let mut items = HashMap::new();
    let menu = build(app, &mut items)?;
    app.manage(Items(Mutex::new(items)));
    app.set_menu(menu)?;
    app.on_menu_event(|app, event| choose(app, event.id().as_ref()));
    Ok(())
}

/// What choosing an item does.
pub(crate) fn choose(app: &AppHandle, id: &str) {
    if id == RECORD {
        crate::record::reveal();
    } else if id == "settings" {
        if crate::settings_window::open(app).is_err() {
            vivarium_engine::note(Level::Error, Line::new("app", "settings-window-failed"));
        }
    } else if actions().any(|entry| entry.id == id)
        && app.emit_to("main", EVENT, id.to_owned()).is_err()
    {
        let line = Line::new("app", "menu-not-heard").id("id", id);
        vivarium_engine::note(Level::Error, line);
    }
}

/// What «Ayuda» says, for a check to read.
#[cfg(debug_assertions)]
pub(crate) fn help(app: &AppHandle) -> Vec<String> {
    let Some(menu) = app.menu() else {
        return Vec::new();
    };
    let Some(tauri::menu::MenuItemKind::Submenu(help)) = menu.get(HELP) else {
        return Vec::new();
    };
    help.items()
        .unwrap_or_default()
        .iter()
        .filter_map(|item| item.as_menuitem()?.text().ok())
        .collect()
}

/// Makes available the items named, and unavailable the rest of them; the items that have words of their own say them.
pub(crate) fn enable(app: &AppHandle, enabled: &[String], words: &HashMap<String, String>) {
    let Some(items) = app.try_state::<Items>() else {
        return;
    };
    let items = items
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for (id, item) in items.iter() {
        let _ = item.set_enabled(enabled.iter().any(|name| name == id));
        if let Some(said) = words.get(*id) {
            let _ = item.set_text(said);
        }
    }
}

/// Which items of «Árbol», «Ver» and «Edición» are available now, in the order the menu lists them, each with its words: what a check
/// reads to see that the menu follows the screen.
#[cfg(debug_assertions)]
pub(crate) fn state(app: &AppHandle) -> Vec<(String, bool)> {
    let Some(items) = app.try_state::<Items>() else {
        return Vec::new();
    };
    let items = items
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    actions()
        .filter_map(|entry| {
            let item = items.get(entry.id)?;
            Some((item.text().ok()?, item.is_enabled().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_names_an_action_once_and_the_shortcuts_are_not_shared() {
        let entries: Vec<_> = actions().collect();
        let mut ids: Vec<_> = entries.iter().map(|entry| entry.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), entries.len(), "an action has one item");
        let mut keys: Vec<_> = entries.iter().filter_map(|entry| entry.key).collect();
        keys.sort_unstable();
        let total = keys.len();
        keys.dedup();
        assert_eq!(keys.len(), total, "a shortcut belongs to one item");
    }

    /// A shortcut as macOS and the buttons write it, with the held keys in their order: «Cmd+Alt+0» is «⌥⌘0».
    fn drawn(key: &str) -> String {
        let mut parts: Vec<_> = key.split('+').collect();
        let last = parts.pop().unwrap_or_default();
        let held = [("Ctrl", "⌃"), ("Alt", "⌥"), ("Shift", "⇧"), ("Cmd", "⌘")];
        held.iter()
            .filter(|(name, _)| parts.contains(name))
            .map(|(_, sign)| *sign)
            .chain([last])
            .collect()
    }

    #[test]
    fn the_sides_open_and_close_with_the_shortcuts_their_buttons_say() {
        let copy = include_str!("../../ui/src/copy/workspace.ts");
        for (id, button) in [
            ("navigator", "navigatorToggle:"),
            ("panel", "panelHide:"),
            ("panel", "panelShow:"),
        ] {
            let said = copy.lines().find(|line| line.trim().starts_with(button));
            let key = actions()
                .find(|entry| entry.id == id)
                .and_then(|entry| entry.key)
                .map(|key| format!("({})", drawn(key)));
            assert!(
                key.as_deref()
                    .zip(said)
                    .is_some_and(|(key, line)| line.contains(key)),
                "{button} says the shortcut of the menu, {key:?}: {said:?}"
            );
        }
    }

    #[test]
    fn the_tree_menu_is_the_one_the_canvas_draws_but_for_what_waits() {
        let words: Vec<_> = TREE
            .iter()
            .map(|entry| entry.map_or("—", |entry| entry.label))
            .collect();
        assert_eq!(
            words,
            [
                "Nueva rama",
                "Nueva raíz…",
                "Añadir material…",
                "—",
                "Revisar",
                "Pedir borrador",
                "Marcar como publicada…",
                "Cerrar ciclo…",
                "—",
                "Escuchar",
                "Modo foco",
                "—",
                // E152: the settings of a tree open from the menu too.
                "Ajustes del árbol…",
                "Publicar la obra…",
                "Mostrar en el Finder",
            ]
        );
    }
}
