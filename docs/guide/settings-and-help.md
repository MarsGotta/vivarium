# Settings and help

This page lists the settings and keyboard shortcuts, and helps when something goes wrong. Use it to look things up.

## Settings

Open «Ajustes…» with ⌘, or from the menu under your name.

| Section | What you set |
|---|---|
| «Conexiones» | Claude, Codex, local dictation, and «Conectar un iPhone o iPad». |
| «Modelos y salud» | The model and effort for each task, «Segunda lectura antes de aprobar», and «Salud del proyecto». |
| «Voz» | «Pulir mi voz» (help polish my voice), «Abrir Tu voz» (go to your voice's own page) and «Exportar tu voz como skill». |
| «Skills» | Which of your skills the assistants use. |
| «Memoria del equipo» | What the assistants are told and remember. |
| «Dictado» | The shortcut («Cambiar», «Restablecer» to change or reset), the local model and «Idioma» (language). |
| «Ortografía» | Your dictionary («Añadir»), «Revisar ortografía al escribir», and the «Reglas de norma» (style rules: dialogue dash, quotes, opening marks, ellipses, double spaces). |
| «Tipos» | The types the branches of each tree can have, and the name of its outline. |
| «Apariencia» | «Tema» («Claro», «Oscuro», «Como el sistema»: light, dark, system), «Letra del texto» (font), «Ancho del texto» (text width) and «Tamaño» (size of the whole app, 80 to 200%). |
| «Espacio de autoría» | The folder, «Mostrar en el Finder», whether versions are kept, the copy in the cloud, and «Elegir otra carpeta…» (switch space). |

## Tree settings

Choose «Ajustes del árbol…» in the «Árbol» menu. They apply to that work only and never touch what you have written. «Deshacer» undoes the last change.

| Setting | Meaning |
|---|---|
| «Especie» | «Cambiar de especie…» changes the kind of work. It keeps your levels, templates and names, and saves a version first. |
| «Cómo se divide» | The levels. Adding one above puts everything inside it. Removing one keeps the names, and every text written in what it removes, in a note. It refuses if something published or archived is inside. |
| «Números» | Numbered («3.2») or «Sin números». |
| «El orden se llama» | The name of the outline. |
| «Cómo sale» | «Todo junto» or «Por entregas». |
| «Al publicar» | «Todo» or «Solo el texto». |
| «Un guion al empezar» | A leading hyphen makes a list («Hace una lista») or a dialogue dash («Escribe la raya —»). |
| «Vistas del Árbol» | Which views show, and why. |

## Keyboard shortcuts

| Keys | Action |
|---|---|
| ⌘, | Settings |
| ⌘N | New branch |
| ⇧⌘N | New root |
| ⇧⌘F | Search the whole work |
| ⌘[ and ⌘] | Back and forward |
| ⇧⌘J | Chat in the whole window |
| ⌃⌘F | Focus mode |
| ⌥⌘J | Assistant in focus mode |
| ⌥⌘R | Review |
| ⌥⌘B | Ask for a draft |
| ⌥⌘L | Listen |
| ⌥ Space | Dictate (you can change it) |
| ⌥⌘S | Save a named version |
| ⇧⌘C | Copy for publishing |
| ⌘Z, ⇧⌘Z | Undo, redo |
| ⇧⌘M | Comment |
| ⇧⌘A | Add the selection to a root |
| ⌘Return | Open a root, detail or link |
| ⌃⌘D | Look up a word |
| ⌥⌘; | Show or hide spelling underlines |
| ⌃⌘S | Show or hide the sidebar |
| ⌥⌘0 | Show or hide the panel |
| ⌥↑, ⌥↓ | Move a branch, a card or the chosen block |
| ⌘D | Duplicate the chosen block |
| `/`, `@`, `[[` | Blocks, roots, parts |

## Project health

Vivarium checks your files without AI and never stops you writing. When something needs you, the status bar shows «Salud: revisar» (health: check), which lists what it found. It looks for things like a missing document, a file it cannot read, broken links, an alias used twice or a half-downloaded dictation model. Each item offers its fix, such as «Arreglar» (fix), «Recuperar de una versión», «Volver a conectar» or «Mostrar en el Finder».

## When something fails

| What you see | What it means | What to do |
|---|---|---|
| «Sin guardar» | The last text is not on disk yet. | Wait a moment. If it stays, check that the folder is there and writable. Vivarium asks before it closes without it. |
| «Lo que escribes no está entrando en ninguna versión» in «Salud» | Your text is saved, but you cannot go back to what it said. Another program is using the history of your folder, or was cut while it used it. | Quit any other program that works with git in that folder: Vivarium tries again by itself. A lock that nobody has touched for a day, Vivarium deletes itself. If the notice stays and no program is running, delete `.git/index.lock` from the folder (⇧⌘. shows hidden files in the Finder). |
| «No encontramos su carpeta» | A tree's folder moved or was renamed. | Press «Buscar la carpeta» and choose it. |
| «… ha cambiado fuera de Vivarium» | Another program edited the file. | «Ver qué cambió», or «Volver a la de antes». |
| «Hay dos versiones de …» | Your unsaved text and the file differ. | Choose one, or «Ver diferencias» first. |
| «No se ha podido abrir «…»» | The tree did not open. Your text is still in its folder. | Try again. |
| «Esta carpeta no es un espacio de Vivarium.» | The folder has no author space yet. | «Crear el espacio aquí», or choose another. |
| «No instalado» on a connection card | Claude Code or Codex is not on this Mac. | Press the install button, then «Ya lo tengo». |
| «Versión antigua» | Claude Code is too old. | «Actualizar Claude Code». |
| «No responde» | The service is unavailable. | «Reintentar ahora», or wait. |
| «Límite de uso de …» | Your subscription limit. | Wait until it renews, or use the other assistant. |
| «Ya no está: no se ha escrito nada» or «Cambió desde que se propuso: no se ha escrito nada.» on a card | What the proposal was about changed. | Ask for a new proposal. |

## The error log

If you report a problem, choose «Mostrar el registro de errores en el Finder» in the «Ayuda» menu. The log is in `~/Library/Logs/Vivarium`. It holds codes, times and file names, never your text. Nothing is sent unless you send it. On iPhone and iPad, use «Compartir el registro de errores» in settings.

## Update

Vivarium never looks for updates by itself. With Homebrew:

```sh
brew update && brew upgrade --cask vivarium
```

Without Homebrew, download the new release and replace the app in Applications.

## Uninstall without losing your works

Run `brew uninstall --cask vivarium`, or move the app to the Trash. Your works stay in the folder you chose. They are Markdown files that any editor opens. Adding `--zap` also removes the app's own settings and caches, never your works.

## Privacy: what leaves your computer

There is no Vivarium account and no telemetry. Data leaves only for something you start.

| You do | What goes where |
|---|---|
| Use Claude or Codex | What the task needs goes to Anthropic or OpenAI, under your account. |
| Connect a copy in the cloud | Your space goes to your repository. |
| Pair a phone or tablet | Data travels between it and your Mac. |
| Download the dictation model | The model is downloaded. Your audio stays on the Mac. |
| Keep a web page as material | The page is requested from its site. |
