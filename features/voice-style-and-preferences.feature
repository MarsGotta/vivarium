Feature: The author's caps, the work's dialect and the rules they teach the app
  The author caps what they do not want to pass (mean sentence length, «como», chained «y», forbidden forms, words with a
  limit per part), sets the dialect of each work's dialogue, and keeps preference rules with a before and an after. Vivarium
  checks the caps and the dialect with no model, learns rules from the corrections the author makes, and the agents read
  both through tools. Orchestrator choices are marked @assumed, from the owner decision of 2026-12-12.

  Background:
    Given the prepared author space "fixtures/tidewater-space" with the work "Tidewater" as write-next-part describes it

  Rule: The caps live in a Markdown file the author can edit, shared and per work, and every write goes through the store

    @id:style-1 @assumed
    Scenario: Writing the caps for every work and for one
      When the author opens «Topes y dialecto» in the library, adds a «Prohibido» row with "gasóleo" under «Todas mis obras» and chooses the dialect «Neutro» under Tidewater, with nothing to press to save (review 4, U10)
      Then "voice/caps.md" holds both sections as written ("- Prohibido: gasóleo" and "- Dialecto: neutro"), every other byte of the space is as it was, and the work's section wins over the shared one

    @id:style-3 @assumed
    Scenario: What she did not change is kept as it is
      Given the file holds a note, a comment, and caps written with another bullet and spacing
      When the author changes the value of one row
      Then the file holds every other line, the comment and the note byte for byte, and the changed row (review 4, U10: there is no line to type, so nothing is refused)

  Rule: Comprobar says, without a model, where the part goes past a cap or leaves the work's dialect, with the quote and the paragraph, and blocks nothing

    @id:style-2 @assumed
    Scenario: A forbidden form and a voseo in a neutral work
      Given the caps forbid "gasóleo" and the work's dialect is neutral, and part 2 says "gasóleo" in its first paragraph and "—Vos tenés razón, Nora" in its second
      When the author presses «Comprobar»
      Then the craft card lists «Usas «gasóleo», que has descartado.» with «Párrafo 1» and the sentence, and «Voseo en el diálogo: «tenés»» with «Párrafo 2», the line and «Sería «tienes».»
      And narration with the same forms is never marked

    @id:style-4 @assumed
    Scenario: Resources repeated across parts
      Given the caps follow the trait «insomnio», and three parts tell the same phrase and give insomnia to Iris and to Nora
      When the author presses «Comprobar» in one of them
      Then the card names the phrase with the parts that tell it, and «El rasgo «insomnio» lo tienen Iris (…), Nora (…)» with the sentence of the first

  Rule: Preference rules live in the author space, with a scene kind and a before and an after, and the agents read them for the kind of scene

    @id:prefs-3 @assumed
    Scenario: Writing a rule and removing it
      When the author adds «Nada de reproches fuera de lugar» for «intimidad» with a before and an after
      Then "voice/preferences.md" holds the rule with its kind and examples, and removing it takes it out

    @id:prefs-5 @assumed
    Scenario: The agents read the rules of the scene kind
      Given rules for «intimidad», for «pelea» and for every scene
      When an agent calls read_preferences with «intimidad»
      Then it gets the rules for every scene and for «intimidad», not the one for «pelea», and none that is still a proposal
      And the prompts of the chat, the drafts, the review and the close name read_preferences and read_style

  Rule: A correction proposes a rule, and only the author's acceptance makes it one

    @id:prefs-1 @assumed
    Scenario: Accepting a proposal with a kind of scene
      Given "voice/preferences.md" holds a proposal made from a close
      When the author opens «Preferencias», names the kind «conversación» and presses «Aceptar»
      Then the file holds it as a rule of that kind, and before that nothing had changed

    @id:prefs-2 @assumed
    Scenario: A correction that edits or rejects with a reason
      When the author accepts a close proposal with their own wording, or rejects it with a reason
      Then a proposal appears with the proposed text as the before and the author's as the after, or the reason as the rule, the same correction twice makes one, and a like rule is strengthened rather than repeated

  Rule: The log of what the author learned becomes proposals when a folder is brought in

    @id:prefs-6 @assumed
    Scenario: A table of learnings
      Given the folder holds "escritura/aprendizajes.md" with a table of scene, learning, before and after
      When the author accepts the documents of the bring-in
      Then "voice/preferences.md" holds one proposal for each row, none a rule, and going back removes it
