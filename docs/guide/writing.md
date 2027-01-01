# Writing

This page explains the screen and everything you do to the text itself. Read it when you are looking for how to do one thing while writing.

## The screen

| Area | What it holds |
|---|---|
| Sidebar, left | «Buscar» (search), the «Árbol» section with the work's documents and «Vistas» (views), and the tabs «Ramas» (branches), «Raíces» (roots) and «Cuaderno» (notebook). |
| Page, middle | The title of the part, a line with its state and reading time, and the text. |
| Panel, right | The tabs «Chat» and «Comentarios» (comments). Versions and reviews open here too. |
| Title bar, top | «Atrás» and «Adelante» (back, forward), where you are, «Mapa», «Métricas», and the actions on the part. |
| Status bar, bottom | «Guardado» or «Sin guardar» (saved, unsaved), the copy in the cloud, spelling, «Salud: revisar» when the files need you, and «Dictar» (dictate). |

⌃⌘S shows or hides the sidebar and ⌥⌘0 the panel, as do the buttons at the two ends of the title bar and the «Ver» menu. ⌘[ and ⌘] go back and forward. The author name at the foot of the sidebar opens «Biblioteca», «Tu voz», «Guía de práctica», «Copia en la nube» and «Ajustes» (settings).

## Parts and levels

A tree is divided into levels, named by its kind of work: a serial has episodes, chapters and parts; a book of poems has its own. The «+» in the «Ramas» list adds a branch, and ⌘N does the same.

Right-click a branch for its menu.

| Entry | What it does |
|---|---|
| «Abrir» | Opens it. |
| «Renombrar…» | Changes its title. |
| «Tipo…» | Changes its level. |
| «Pedir borrador», «Revisar» | See [Assistants](assistants.md). |
| «Preparar HTML y PDF…» | See [Publishing](publishing.md). |
| «Mostrar en el Finder» | Shows its file. |
| «Archivar…» | Takes it out of the tree, mentions, map and metrics, and renumbers what follows. The file stays. «Desarchivar» under «Archivadas» brings it back. |
| «Eliminar…» | Takes it out of the tree and the folder. «Recuperar» under «Borrados», at the foot of the tree, brings it back, and with a container, what it held. What the roots said of it is not written back. A file you put in its folder yourself stays there. |

Something already published cannot be archived or deleted.

To move a branch, drag it by its grip, or press ⌥↑ or ⌥↓. To change how the work is divided, see [tree settings](settings-and-help.md#tree-settings).

## Blocks and formatting

A block is one paragraph, heading, list, image and so on. Type `/` at the start of a line or after a space to open the menu of blocks. It offers text, headings, lists, quotes, verse, tables, images and files, charts and diagrams, a date, and help from the AI. Each one is marked «Se copia al publicar.» (copied when publishing) or «No sale al publicar.» (does not go out).

Type `@` to mention a root and `[[` to link another part.

The handle beside a block has «Insertar un bloque debajo» (insert a block below) and a grip. Drag the grip to move the block, or onto another part in the sidebar to send it there. Click it for «Subir» (move up), «Bajar» (down), «Duplicar», «Eliminar», «Convertir en» (turn into), «Comentar», «Solo para mí» (only for me) and «Que salga» (let it go out).

Select words to get a bar with «Negrita» (bold), «Cursiva» (italic), «Comentar», «Añadir a una raíz» (add to a root), «Preguntar a la IA» (ask the AI), «Escuchar» (listen) and «Esto es» (mark it as your voice).

These typed shortcuts also work at the start of a line.

| You type | You get |
|---|---|
| `***`, `* * *` or `---` | a break |
| `! ` | a highlighted notice |
| `\| ` | a table |
| `# ` to `#### ` | a heading |

In a tree where a leading hyphen is set to dialogue, `-` becomes the dash «—». ⌘Z gives the hyphen back.

## Scene breaks

A line with `***` is a change of scene. It is shown as a break on the page, and goes out as one in the copied text, the HTML and the PDF. A line with `---` only divides the text: no scene starts there.

## Notes to yourself

Two things stay with you when you publish:

- A block marked «Solo para mí». It shows «Solo para mí · no sale al publicar».
- A comment. Select words, press «Comentar» or ⇧⌘M, write, and press «Solo para mí».

The assistants can read your notes on a passage. To hand them a comment as a request, press «Enviar a la IA» (send to the AI) instead.

The «Comentarios» tab lists them under «Abiertos» (open), «Resueltos» (resolved), «Todos» (all) and «Tuyos» (yours). «Marcar como resuelto» resolves one, «Ir al fragmento» jumps to its text. A comment whose text is gone moves under «Sueltos».

## Spelling

Vivarium underlines spelling mistakes without AI, and the status bar counts them. ⌥⌘; shows or hides the underlines. Right-click a word for «Consultar» (look it up in the Mac dictionary, ⌃⌘D) and to turn spelling off or on. Your own words go in [«Ajustes» › «Ortografía»](settings-and-help.md#settings).

## Focus, listening and dictation

«Modo foco» (focus mode, ⌃⌘F) leaves only the page; Esc goes back. ⌥⌘J brings up a small assistant card there.

«Escuchar» (⌥⌘L) reads the text aloud with the voices of your Mac. It has pause, previous and next sentence, «Velocidad» (speed) and «Voz» (voice). It uses no AI. It is not available from the keyboard in focus mode.

To dictate, press the microphone in the status bar or ⌥ Space. The first time, download the model under «Dictado local» (local dictation). macOS asks for permission to use the microphone. The words are written where you began, even if you are writing somewhere else when they arrive. If they can no longer go there, a notice keeps them for you to copy. A dictation lasts ten minutes at most; if the microphone stops before you do, what it heard is written and a notice says so. The audio is not saved and does not leave your Mac.

## Versions

Vivarium saves your text a couple of seconds after you stop typing, and at once when you quit. It also keeps versions, which you can go back to: after five minutes without typing, when you accept a proposal and when you close a cycle. They need versions to be on in your author space.

- To name one yourself, press ⌥⌘S («Guardar versión con nombre…»).
- To see them, open «Más acciones del ciclo» («⋯») and choose «Ver versiones de esta rama».
- To go back, pick a version and press «Recuperar esta versión». Nothing is deleted: a new version is made with that text.

## Header image

In «⋯», choose «Añadir imagen de cabecera» (add a header image), then drag, paste or pick a JPG, PNG, HEIC, GIF or WebP. It sits above the text, never in it. Upload it by hand where you publish.

## Search the whole work

⇧⌘F opens «Buscar en toda la obra». It looks in the text, roots, tree documents, notebook, conversations and material, ignoring case and accents, and matches whole words. Press Return to search, then double-click a result to open it. It works without AI.

## Changes made outside Vivarium

You can edit the files with other programs. Vivarium picks up the change and says «… ha cambiado fuera de Vivarium», with «Volver a la de antes» (go back) and «Ver qué cambió» (see what changed).

It asks you only when you had unsaved text: «Hay dos versiones de …», with «Seguir con la de fuera» (keep the outside one), «Mantener la mía» (keep mine) and «Ver diferencias» (compare).
