Feature: Pictures, sounds and films in the author's documents

  A document of the work (Semilla, Tono, Escaleta, Dónde estamos, a notebook entry, a root) and the documents of the
  space itself can carry pictures, sounds and films. They are the author's plain files: each one is copied, never
  moved, into a folder beside the document with the same stem ("nora-vance.md" has "nora-vance.assets/"), and the
  document links to it. The parts of the novel stay prose only. Round 6 of December 2026.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository whose author identity is set

  @assumed
  Rule: The engine copies a picture, a sound or a film in beside its document, under a name made of lowercase letters, digits and hyphens, with the original extension; a name that is taken gets "-2", "-3"; nothing is replaced, and the file arrives through the store

    @brief:p6-media @id:media-1
    Scenario: A picture is copied in beside its root and named safely
      Given the root "roots/characters/nora-vance.md" of the work and a file called "Retrato de Nora (1).JPG"
      When the interface hands the engine its bytes for that root
      Then the engine answers "nora-vance.assets/retrato-de-nora-1.jpg"
      And "nora-vance.assets/retrato-de-nora-1.jpg" holds those bytes beside the root, and the root's own file is unchanged

    @brief:p6-media @id:media-2
    Scenario: A name that is taken never replaces the file that is there
      Given "nora-vance.assets/a.png" already holds a picture
      When a file called "a.png" is handed in again, and a third time
      Then the answers are "nora-vance.assets/a-2.png" and "nora-vance.assets/a-3.png"
      And "nora-vance.assets/a.png" still holds its first bytes

  @assumed
  Rule: A file that is not a picture, sound or film Vivarium shows, a file over 50 MB, a HEIC picture, a document that is no Markdown file of the space and a part of the novel are refused with a reason, and nothing is written

    @brief:p6-media @id:media-3
    Scenario: Refusals say why and leave the folder as it was
      When the interface hands the engine a "a.pdf", a "a.heic", a file of 50 MB and one byte, and a picture for the document "../outside.md", for ".vivarium/notes.md" and for the part "branches/ep3-harvest-festival/branch.md"
      Then each is refused with its own reason: not shown, HEIC, too big, not a document that holds media, and a part holding prose only
      And no file or folder is added to the space

  @assumed
  Rule: The window shows a file of the author's space by an address of the app, and only a picture, sound or film inside the open space: never the hidden folders of Vivarium or git, a path that leaves the space or any other kind of file

    @brief:p6-media @id:media-4
    Scenario: A picture of the space loads and anything else does not
      Given "nora-vance.assets/portrait.png" holds a picture, and ".vivarium" and the work hold other pictures and files
      When the window asks for the picture by its address, and for each of: a file in ".vivarium", a path with "..", an absolute path, a text file and a file that is not there
      Then the picture loads with its size, a player can ask for a part of a film, and each of the others is not found

  @assumed
  Rule: In a document of the work or a root, a picture, a sound or a film on its own line of the Markdown is shown as a block: the picture whole with its description under it, a sound or a film with the system's player and its title, and a file that is not there as a quiet box with its name

    @brief:p6-media @id:media-5
    Scenario: A root shows its picture, its sound and a missing file
      Given the root "Nora Vance" holds the lines "![Nora en la ventana](nora-vance.assets/ventana.png)", "[Cómo suena cuando miente](nora-vance.assets/voz.wav)" and "![El faro](nora-vance.assets/falta.jpg)", and the first two files exist
      When the author opens the root
      Then the page shows the picture with "Nora en la ventana" under it, a player for the sound and a quiet box that says "falta.jpg", as design/canvas/EstadosMedia.dc.html draws them
      And the root's own text and file are unchanged

    @brief:p6-media @id:media-6
    Scenario: The description of a picture is its alt text and is edited there
      Given a root shows a picture whose line reads "![Nora en la ventana, kasa](nora-vance.assets/ventana.png)"
      When the author changes the description under it to "Nora en la ventana"
      Then after the pause that saves, the line of the file reads "![Nora en la ventana](nora-vance.assets/ventana.png)" and every other byte is as it was
      And the spelling does not mark the description and the mentions do not read it as the text of the root

    @brief:p6-media @id:media-7
    Scenario: Files dropped from Finder arrive one block each where they are dropped, and a line shows where
      Given a root is open with a paragraph above its first picture
      When the author drags a file over the text, and then drops "Ventana de Nora (2).PNG" and "Su voz.wav" on the line below the first paragraph
      Then a moss line shows between the two blocks while the file is over the text, and nothing is written until it is dropped
      And the files are copied beside the root as "ventana-de-nora-2.png" and "su-voz.wav", and two blocks, a picture and a sound, follow the first paragraph in that order
      And the root's file links to them on lines of their own

    @brief:p6-media @id:media-8
    Scenario: A picture pasted from the clipboard comes in as a block
      Given a root is open
      When the author pastes a picture that has no name
      Then it is copied beside the root as "imagen.png" and a picture block is put at the caret

    @brief:p6-media @id:media-9
    Scenario: «/» «Imagen o archivo» opens the picker and puts what is chosen at the caret
      Given the document "Tono" is open and the caret is on an empty line
      When the author types "/Imagen", chooses «Imagen o archivo» and picks "mapa del puerto.png" in the panel that opens
      Then the text after the slash goes, the file is copied to "tone.assets/mapa-del-puerto.png", and a picture block stands where the caret was with a line to write on below it
      And the file of Tono links to it as "![](tone.assets/mapa-del-puerto.png)" on its own line

    @brief:p6-media @id:media-10
    Scenario: A click on a picture opens it in a quiet viewer, and Escape closes it
      Given a root shows a picture
      When the author clicks it
      Then a dialog opens with the picture as large as the window allows and its description as the title
      And Escape, the button or a click outside closes it and the focus goes back to the picture

    @brief:p6-media @id:media-11
    Scenario: A file that cannot be added says why in one calm line, and nothing is added
      Given a root is open
      When the author drops "nota.pdf", and then "foto.heic"
      Then a line at the foot of the window says «Este tipo de archivo no se puede mostrar. Puedes añadir imágenes, audio y vídeo.» and later «Esta foto es HEIC y no se puede mostrar. Expórtala como JPEG y añádela otra vez.», as design/canvas/EstadosMedia.dc.html draws it
      And a file of more than 50 MB says «Los archivos de más de 50 MB hacen pesadas las versiones de tu carpeta.»
      And no file or folder is added to the space and the text does not change

  @assumed
  Rule: A part of the novel takes no media for now: they would change what the publishing copy holds

    @brief:p6-media @id:media-12
    Scenario: A part says why it takes no pictures, and writes nothing
      Given the part "Parte (II)" is open
      When the author drops a picture on it, or types "/Imagen"
      Then a line says «Las partes del texto son solo prosa. Puedes añadir imágenes y archivos en tus documentos y en las raíces.», and the «/» menu has no «Imagen o archivo»
      And the part's file is as it was and no folder of media is made

  @assumed
  Rule: What reads the text and needs no judgment skips pictures, sounds and films, and what a model reads of them is the words beside them in brackets

    @brief:p6-media @id:media-13
    Scenario: The tools read an image as its alt text and a sound or film as its caption
      Given a root holds "![Nora en la ventana](nora-vance.assets/ventana.png)" and "[Su voz](nora-vance.assets/voz.m4a)" on lines of their own
      When a tool of the editorial team reads the root, or the prose of a text is read for a check
      Then it reads «[imagen: Nora en la ventana]» and «[audio: Su voz]», never the path of a file, and no file is sent to a model

  @assumed
  Rule: The practice guide and its log take pictures, sounds and films as blocks, like a document of the work; an entry of the Cuaderno takes them as lines of its text; the voice pages (Tu voz, Preferencias, Topes y dialecto) hold text a model reads, as fields and lists, and take none

    @brief:p6-media @id:media-14
    Scenario: A picture dropped on the practice guide arrives as a block
      Given the practice guide exists and is open
      When the author drops "Mi mesa de trabajo.PNG" on it and writes "Mi mesa" as its description
      Then the file is copied to "practice/narrative-guide.assets/mi-mesa-de-trabajo.png", a picture block with that description shows in the guide, and the guide's file links to it as "![Mi mesa](narrative-guide.assets/mi-mesa-de-trabajo.png)" on a line of its own
      And what was written before is as it was

    @brief:p6-media @id:media-15
    Scenario: A picture dropped on an entry of the Cuaderno shows under its text at once, and its line is written between the paragraphs
      Given the decision "Nora ya no cuenta barcas" is open in the Cuaderno and its file has a picture line between two paragraphs
      Then the text box holds the paragraphs only, no Markdown, and the picture stands under it with its description
      When the author drops "Faro de noche.jpg" on the text, writes a description for it and takes the first picture away
      Then the new picture shows under the text at once, nothing is written until «Guardar», and then the file holds the paragraphs as they were, the new line on its own after the last paragraph and the first line gone
      And a file that is not shown is refused with its reason and the entry does not change


  @assumed
  Rule: Pictures, sounds and films are blocks like any other of the text: they have the handle, they can be dragged to another place, and «+» opens the «/» menu that offers «Imagen o archivo» where media are taken

    @brief:p6-media @id:media-16
    Scenario: A picture is moved by its handle, «+» offers «Imagen o archivo», and Finder drops still insert media
      Given a root shows a paragraph, a picture and another paragraph
      When the author hovers the picture, holds its grip and drags it above the first paragraph
      Then the block's own drop line shows where it lands and no moss line of a file does, and the root's file holds the same blocks byte for byte with the picture first
      And «+» under a block opens the «/» menu with «Imagen o archivo» among its items
      And files dropped from Finder on the text still arrive as media blocks, one each, where they are dropped
