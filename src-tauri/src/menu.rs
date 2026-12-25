//! The macOS menu bar. It holds no product logic: each item of «Árbol», «Ver» and «Edición» names an action and, when the author
//! chooses it, the app tells the window which one (the `app-menu` event); the screen runs the same handler its own button
//! runs. The screen also tells the menu which actions it can do now (`set_menu_state`), so an item is unavailable when its
//! button is. Every action the canvas draws for «Árbol» and «Ver» is here.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::menu::{Menu, MenuBuilder, MenuItem, MenuItemBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Wry};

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

/// The actions of «Árbol», in the order MenusEscribir draws them; `None` is a line between two groups.
pub(crate) const TREE: &[Option<Entry>] = &[
    Some(Entry {
        id: "newBranch",
        label: "Nueva rama",
        key: Some("Cmd+N"),
    }),
    Some(Entry {
        id: "newRoot",
        label: "Nueva raíz…",
        key: Some("Cmd+Shift+N"),
    }),
    None,
    Some(Entry {
        id: "review",
        label: "Revisar",
        key: Some("Cmd+Alt+R"),
    }),
    Some(Entry {
        id: "draft",
        label: "Pedir borrador",
        key: Some("Cmd+Alt+B"),
    }),
    Some(Entry {
        id: "publish",
        label: "Marcar como publicada…",
        key: None,
    }),
    Some(Entry {
        id: "close",
        label: "Cerrar ciclo…",
        key: None,
    }),
    Some(Entry {
        id: "named",
        label: "Guardar versión con nombre…",
        key: Some("Cmd+Alt+S"),
    }),
    Some(Entry {
        id: "copy",
        label: "Copiar el texto para publicar",
        key: Some("Cmd+Shift+C"),
    }),
    Some(Entry {
        id: "listen",
        label: "Escuchar la parte",
        key: Some("Cmd+Alt+L"),
    }),
    None,
    Some(Entry {
        id: "focus",
        label: "Modo foco",
        key: Some("Ctrl+Cmd+F"),
    }),
    Some(Entry {
        id: "reveal",
        label: "Mostrar en el Finder",
        key: None,
    }),
];

/// The actions of «Ver».
pub(crate) const VIEW: &[Option<Entry>] = &[
    Some(Entry {
        id: "navigator",
        label: "Mostrar u ocultar el navegador",
        key: None,
    }),
    Some(Entry {
        id: "panel",
        label: "Mostrar u ocultar el panel",
        key: None,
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
    MenuBuilder::new(app)
        .items(&[&vivarium, &file, &edit, &tree, &view, &window])
        .build()
}

/// Puts the menu bar on the app and sends what the author chooses to the window.
pub(crate) fn install(app: &AppHandle) -> tauri::Result<()> {
    let mut items = HashMap::new();
    let menu = build(app, &mut items)?;
    app.manage(Items(Mutex::new(items)));
    app.set_menu(menu)?;
    app.on_menu_event(|app, event| {
        let id = event.id().as_ref();
        if id == "settings" {
            let _ = crate::settings_window::open(app);
        } else if actions().any(|entry| entry.id == id) {
            let _ = app.emit_to("main", EVENT, id.to_owned());
        }
    });
    Ok(())
}

/// Makes available the items named, and unavailable the rest of them.
pub(crate) fn enable(app: &AppHandle, enabled: &[String]) {
    let Some(items) = app.try_state::<Items>() else {
        return;
    };
    let items = items
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    for (id, item) in items.iter() {
        let _ = item.set_enabled(enabled.iter().any(|name| name == id));
    }
}

/// Which items of «Árbol», «Ver» and «Edición» are available now, in the order the menu lists them, each with its words: what a check
/// reads to see that the menu follows the screen.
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
            Some((
                entry.label.to_owned(),
                items.get(entry.id)?.is_enabled().ok()?,
            ))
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

    #[test]
    fn the_tree_menu_is_the_one_the_canvas_draws_but_for_what_waits() {
        let words: Vec<_> = TREE.iter().flatten().map(|entry| entry.label).collect();
        assert_eq!(words.first(), Some(&"Nueva rama"));
        assert_eq!(words.last(), Some(&"Mostrar en el Finder"));
        assert!(words.contains(&"Guardar versión con nombre…"));
    }
}
