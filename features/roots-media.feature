Feature: A root carries a picture, a cover and a gallery

  Each root can carry a picture, an optional cover and a gallery of pictures, sounds and films, so that it is easier to
  recognise at a glance. They are the author's plain files, in the folder beside the root with the same stem
  ("nora-vance.md" has "nora-vance.assets/"), and the root's header says which are which: "x-vivarium-picture",
  "x-vivarium-picture-alt", "x-vivarium-cover" and an ordered "x-vivarium-media" list of "file" and "caption", with paths
  relative to the root file. Round 6 of December 2026.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository whose author identity is set

  @assumed
  Rule: The picture stands beside the root's title as a rounded picture of about 88 px; a root with none keeps the initials it always had, and both take a dropped picture

    @brief:p6-roots-media @id:roots-media-1
    Scenario: A picture dropped on the avatar becomes the root's picture
      Given the root "Nora Vance" is open and has no picture
      When the author drops a picture called "Retrato.PNG" on the initials beside her title
      Then the file is copied in as "nora-vance.assets/retrato.png" and the root's header says "x-vivarium-picture" with that path
      And the page shows the picture in place of the initials, and every other byte of the header and the text is as it was

    @brief:p6-roots-media @id:roots-media-2
    Scenario: The picture is changed by choosing a file, described and taken away, and its file stays in the folder
      Given the root "Nora Vance" has a picture
      When the author chooses «Cambiar imagen» and picks another picture, writes what it shows with «Describir la imagen», and then chooses «Quitar imagen»
      Then the header names each picture in turn, a new picture forgets the words of the old one, and the words are kept while the picture lasts
      And after «Quitar imagen» the header has no picture, the initials are back, and both files are still in "nora-vance.assets/"

    @brief:p6-roots-media @id:roots-media-3
    Scenario: A file that is not a picture, or a picture Vivarium cannot show, is refused with one calm line
      Given the root "Nora Vance" is open
      When the author drops a sound on her picture, and a HEIC picture
      Then one calm line says why in each case (a picture is needed; HEIC is exported as JPEG), nothing is written to the folder or the header, and no error notice appears

  @assumed
  Rule: The cover is a calm banner above the title, not full-bleed, set from the picture's menu

    @brief:p6-roots-media @id:roots-media-4
    Scenario: A cover is added from the picture's menu and taken away
      Given the root "Nora Vance" is open
      When the author chooses «Añadir portada» and picks a wide picture
      Then the header says "x-vivarium-cover", the banner shows above the title, and the picture and the gallery are not touched
      And «Quitar portada» takes the key out of the header and leaves the file in the folder

  @assumed
  Rule: The gallery sits under the root's text: pictures as thumbnails, sounds as a play row with their caption, films as a poster with a play mark, in the order the author keeps

    @brief:p6-roots-media @id:roots-media-5
    Scenario: Files are added by drop and by «Añadir», in the order they come
      Given the root "Nora Vance" has no gallery
      When the author drops a picture, a sound and a film on the gallery, and adds another picture with «Añadir»
      Then the header lists the four in that order, each with its file, and the page shows a thumbnail, a play row, a poster with a play mark and a thumbnail

    @brief:p6-roots-media @id:roots-media-6
    Scenario: A tile is dragged to another place, captioned and opened in the viewer
      Given the gallery of "Nora Vance" holds four files
      When the author drags the last tile before the first, writes a caption under one tile and clicks another
      Then the order and the caption are in the header, and the click opens the viewer on that file

    @brief:p6-roots-media @id:roots-media-7
    Scenario: A file leaves the gallery only after a confirmation that says it stays in the folder
      Given the gallery of "Nora Vance" holds a file
      When the author asks to remove it and then confirms
      Then the dialog says the file stays in the root's folder and in the versions, the header no longer lists it, and the file is still in "nora-vance.assets/"
      And cancelling the dialog changes nothing

  @assumed
  Rule: The media keep belonging to the root: renaming keeps them, moving the root to a group still reaches them, and deleting the root leaves their folder in place

    @brief:p6-roots-media @id:roots-media-8
    Scenario: Renaming a root, moving it to a group and deleting it
      Given the root "Nora Vance" has a picture
      When the author renames it, moves it into a group, and later deletes it
      Then the picture still shows after the rename and after the move, the group list does not show "nora-vance.assets" as a group, and the delete dialog says the files stay in the folder
      And after the deletion the folder with the files is still there

  @assumed
  Rule: The picture shows where the root is listed: a small round thumbnail in the lateral in place of the type's icon, inside its node on the map, and on the card that opens when its name is pointed at in the text; with none, every place looks as it did

    @brief:p6-roots-media @id:roots-media-9
    Scenario: The lateral, the map and the mention card show the picture
      Given the root "Nora Vance" has a picture and "Iris Calloway" has none
      When the author lists the roots, opens the map and points at a mention of "Nora"
      Then Nora's row in the lateral has a round thumbnail where the icon was and Iris's row keeps its icon
      And Nora's node on the map and the card of the mention show the picture too

  @assumed
  Rule: The editorial team never receives the bytes of a picture, a sound or a film, nor a path to one: the tools that read a root say its picture in words

    @brief:p6-roots-media @id:roots-media-10
    Scenario: A root read for the team says its pictures as words
      Given the root "Nora Vance" has a picture described as "Nora en la ventana" and a gallery with a sound captioned "Cómo suena cuando miente"
      When the team reads the root through Vivarium's tools
      Then the text says "[imagen: Nora en la ventana]" and "[audio: Cómo suena cuando miente]" where its text begins, and no media file is sent
