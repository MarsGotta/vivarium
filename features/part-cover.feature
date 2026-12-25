Feature: A part of the novel can carry a header image above its text

  Where she publishes, a part can carry media at its top. Each part of the novel can have one header image (a picture) above its text, in its own front
  matter (x-vivarium-cover, and x-vivarium-cover-alt for its words) and as a file beside the part in "<part-stem>.assets/". The part's text
  stays prose only: the picture is no block of it, the prose still takes no media, and the copied text never holds the picture. Round 7 of
  December 2026, the author's decision of 18 December; how it is drawn, what it takes and where it does not go follow her decisions of 25
  December (E107 to E113 of gdd/context/v1-scenarios.md).

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it
    And the space is a git repository whose author identity is set

  @assumed
  Rule: A picture dropped on the area above the text, pasted there, or chosen from the «⋯» menu of the part, becomes its header image: copied beside the part and named in its front matter, and nothing else of the file changes. It takes a description and can be changed or taken away, at once and with «Deshacer», and taking it away leaves the file in its folder

    @brief:p7-part-cover @id:part-cover-1
    Scenario: A dropped picture is the header, is described and is taken away
      Given part 2 is open and has no header image
      When the author drags a picture over the area above the text, and then drops it
      Then a moss line shows along the top of the part while it is over it, and nothing is written until it is dropped
      And a calm banner shows the picture above the title, as wide as the text column allows and in its own shape, with «Cambiar imagen», «Describir» and «Quitar» when the pointer is on it
      And the file is copied to "part-2.assets/" under a safe name, the front matter says "x-vivarium-cover" and the bytes of the text are as they were
      When the author describes it as «El faro al amanecer» and then takes it away
      Then the front matter says "x-vivarium-cover-alt" and then neither field, the file is as it was before the picture, and the picture stays in "part-2.assets/"

    @brief:p7-part-cover @id:part-cover-2
    Scenario: «⋯» adds and changes the header image through a picker of pictures
      Given part 2 is open
      When the author opens «⋯» and chooses «Añadir imagen de cabecera…»
      Then the system's picker opens for one picture and offers pictures only
      And what is chosen becomes the header image, and «⋯» then offers «Cambiar imagen de cabecera…»

  @assumed
  Rule: The header image is allowed on an approved and a scheduled part too, because it does not touch the text: the text stays protected and the file's prose is as it was. A published part keeps the one it has until «Editar igualmente»

    @brief:p7-part-cover @id:part-cover-3
    Scenario: An approved part takes a header image and keeps its text protected, and a published one only shows it in the Finder
      Given part 2 is approved
      When the author drops a picture above its text
      Then the part shows the banner, its front matter names the picture and its status and its text are as they were
      And its text is still read-only
      When the part is published
      Then the banner offers «Mostrar en el Finder» and nothing else, and a picture dropped above the text changes nothing

  @assumed
  Rule: A header image is uploaded by hand where she publishes: the publish step says so and shows the file in the Finder, and neither the copied text nor the HTML and the PDF of the part hold it

    @brief:p7-part-cover @id:part-cover-4
    Scenario: The publish step names the header image and the copy does not hold it
      Given part 2 has a header image
      When the author opens the publish step and copies the text for publishing
      Then the step says «Imagen de cabecera: súbela donde publiques, al principio de la parte» with «Mostrar en el Finder»
      And the copied text holds the prose and nothing of the picture, no name, path or image

    @brief:p7-part-cover @id:part-cover-5
    Scenario: Only pictures, with the limits of every media file
      When the author drops a sound or a file of more than 50 MB above the text
      Then one calm line says why («Ese archivo no es una imagen. Valen JPG, PNG, HEIC, GIF y WebP.», «Los archivos de más de 50 MB hacen pesadas las versiones de tu carpeta.»), and the picture the part had stays

  @assumed
  Rule: What reads a part for a model says its header image in words and never sends the picture: «[imagen de cabecera: alt]» at the top of the text a tool returns

    @brief:p7-part-cover @id:part-cover-6
    Scenario: A tool reads «[imagen de cabecera: El faro al amanecer]» above the prose
      Given part 2 has a header image described as «El faro al amanecer»
      When a tool of the editorial team reads the part
      Then the text begins «[imagen de cabecera: El faro al amanecer]» and holds neither the file's name nor its path

  @assumed
  Rule: A branch keeps its pictures beside it in "<stem>.assets/" and they go where it goes: a move to another chapter or episode, to a folder it is made into or under another name carries the folder through the store and keeps the header image's path true; reordering, naming, archiving and restoring leave it where it is; deleting leaves it too, and what is brought back from «Borrados» finds it again

    @brief:p7-part-cover @id:part-cover-7
    Scenario: The pictures follow their part
      Given part 2 of a chapter has a header image in "part-2.assets/" with a nested picture, and so do the chapter and a part of the episode
      When the author moves part 2 to another chapter, into a part that becomes a folder, or to a place where its name is taken
      Then its "part-2.assets/" folder is where its file now is, or under the new name its file took with the header's path naming it, nothing is left behind, and the header image still shows
      When the author reorders, names, archives and restores it
      Then its folder is where it was and the header image shows
      When the author deletes it and brings it back from «Borrados»
      Then its pictures stayed in their folder and the header image shows again

  @assumed
  Rule: A chapter or an episode, a branch that holds other branches, carries a header image like a part: in its own "branch.md" (x-vivarium-cover and x-vivarium-cover-alt) with the file beside it in "branch.assets/", set from its «⋯» or by a drop above its text, and its text is never touched

    @brief:p11-roots @id:part-cover-8
    Scenario: A chapter takes a header image, described and taken away
      Given a chapter that holds parts is open and has no header image
      When the author drops a picture above its text, describes it as «La plaza» and then takes it away
      Then its front matter says "x-vivarium-cover" and "x-vivarium-cover-alt" and then neither, and the file is as it was
      And the picture stays in "branch.assets/", the chapter's text is as it was, and a part's own «⋯» is unchanged
      When the author opens «⋯» of the chapter
      Then it offers «Añadir imagen de cabecera…» and nothing of the cycle of a part
