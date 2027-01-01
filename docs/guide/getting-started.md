# Getting started

This page takes you from installing Vivarium to the first lines of a text. It is for someone who has just installed the app, or is about to.

The app is in Spanish. This guide quotes each button and label as you see it, in «», with its meaning in English.

## What you need

- A Mac with Apple silicon and macOS 26 or later.
- Optional: a Claude subscription (used through Claude Code) or a ChatGPT account (used through Codex). Without them you write as usual and the AI features stay off.

## Install

1. With [Homebrew](https://brew.sh), run `brew install --cask marsgotta/tap/vivarium`. It downloads Vivarium and puts it in your Applications folder.
2. Open Vivarium. The welcome screen appears, with a few words the app uses and the button «Empezar» ("start").

Without Homebrew, download it from [Releases](https://github.com/MarsGotta/vivarium/releases), unzip it and move Vivarium to Applications.

Four words appear everywhere:

| In the app | Meaning |
|---|---|
| «Árbol» (tree) | A whole work: a novel, a book of poems, a manual. |
| «Rama» (branch) | A piece of the text: a chapter, a part, a poem. |
| «Raíz» (root) | What you know about the work: a person, a place, an idea, a source. |
| «Semilla» (seed) | The idea the work grows from. |

## First start

1. Press «Empezar». You see «Conecta tu equipo editorial» ("connect your editorial team"), step 1 of 2.
2. To connect Claude, press «Conectar» ("connect") on its card. Your browser opens the official sign-in. When you finish, the card says «Conectada» ("connected"). If Claude Code is not on your Mac, the card offers «Instalar Claude Code» ("install Claude Code") and «Ya lo tengo» ("I already have it").
3. To connect Codex, do the same on its card. One of the two is enough.
4. Press «Continuar» ("continue"), or «Seguir sin IA» ("go on without AI"). You see step 2 of 2, «Tu espacio de autoría» ("your author space").

The author space is one folder on your Mac for all your works, your voice and your practice guide. The files in it are plain Markdown that any editor opens.

## Choose the folder

1. Pick «Empezar en una carpeta nueva» ("start in a new folder") or «Usar una carpeta que ya tengo» ("use a folder I already have"). With an existing folder, Vivarium lists what it finds in it.
2. Fill in «Nombre con el que firmas» ("the name you sign with"). It names the space and can be a pen name.
3. Leave «Guardar versiones de todo lo que escribas» ("keep versions of everything you write") on if you want to be able to go back to earlier text.
4. Press «Crear el espacio» ("create the space") or «Abrir el espacio» ("open the space"). You see «Biblioteca» (library), where your trees are listed.

No file in an existing folder changes until you import a tree.

## Start a new work

1. Press «Nuevo árbol» ("new tree"), or «Empezar un árbol» ("start a tree") in an empty library. You see «Empieza un árbol».
2. Type «Nombre del árbol» ("name of the tree").
3. Choose «Especie» ("kind of work"). The choice decides what the levels are called and which root templates you get.

| «Especie» | For | Forms it offers |
|---|---|---|
| «Narrativa larga» | novels and serial fiction | «Novela por capítulos» (novel in chapters) or «Serie por entregas» (serial in installments) |
| «Texto breve» | stories and essays | «Un texto» (one text) or «Colección de textos» (collection) |
| «Poemario» | poetry | «Colección de poemas» (collection) or «Un poema» (one poem) |
| «Libre» | anything else: a manual, a course, notes for a book | you choose the levels and how it comes out |

4. With «Libre», choose «Cómo se divide» ("how it is divided"): «Solo textos» (texts only), «Capítulos» (chapters), «Bloques y temas» (blocks and topics), «Secciones y poemas» (sections and poems) or «Con mis palabras» (your own words). Then choose «Cómo sale» ("how it comes out"): «Todo junto, cuando esté» (all at once, when ready) or «Por entregas» (in installments).
5. Press «Continuar a la conversación» ("go on to the conversation"). With AI, the assistant asks what the work is about. As you answer, the «Semilla» and some proposed roots take shape beside the chat. You can edit the seed, and «Aceptar» (accept) or «Descartar» (discard) each root. «Parar» (stop) ends an answer that takes too long, and what you wrote stays in the field.
6. Press «Crear el árbol» ("create the tree"). The tree opens.

Without AI, the button of step 5 says «Continuar» and you write the seed by hand. «Guardar y seguir luego» ("save and continue later") keeps a half-finished conversation in the library, where «Retomar la conversación» resumes it.

## Write the first text

1. In the empty tree, press «Crear la primera rama» ("create the first branch"). With AI you can instead press «Pedir una escaleta a la IA» ("ask the AI for an outline").
2. Click in the page and type. The placeholder «Empieza a escribir…» disappears.
3. Stop for a moment. The bar at the bottom says «Guardado» ("saved").

[Writing](writing.md) explains the screen.

## Where your files are

Each tree is a folder inside your author space. To see it in Finder, choose «Mostrar en el Finder» in the «Árbol» menu. [File format](../file-format.md) describes what is inside.

## Bring a work you already have

In «Biblioteca», press «Importar árbol» ("import a tree"), or «Importar un árbol» in an empty library. The window «Añadir árbol» lists folders of your space that are not in the library. «Elegir otra carpeta…» picks a folder elsewhere, which you then copy or move into the space.

A folder that already is a tree is added as it is. A folder of texts goes through «Importar un árbol», in four steps:

1. «Inventario» (inventory): what the folder holds.
2. «Plan»: what each thing becomes.
3. «Propuesta de la IA» (AI proposal): you accept, correct or discard it group by group.
4. «Aplicar» (apply): Vivarium saves a version first, then converts the folder and archives the originals.

In the texts you bring in, a line with `---` starts a scene, as one with `***` does. Nothing is touched before step 4. The grouped proposal needs AI. «Deshacer la migración» ("undo the migration") goes back; files you edited afterwards stay as they are.

## Bring your space from another device

If your works have a copy in the cloud, choose «Traer mi espacio» ("bring my space") on the author space step instead of choosing a folder. [Copies and devices](copies-and-devices.md) has the steps.
