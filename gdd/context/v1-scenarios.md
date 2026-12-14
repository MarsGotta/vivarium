---
source: Private product specification by the product owner ("Vivarium · v1"), translated to English and de-identified for this repository
date: 2026-12-08
---

# Vivarium · v1 scenarios

v1 meets these 60 scenarios. The original writes them in Gherkin in Spanish so they also serve as acceptance tests; this copy translates them to English Gherkin. In parentheses, the screen where they happen (P1–P15, as in [v1-spec.md](v1-spec.md); E59 and E60 happen on every screen of an open work).

Project health needs no scenarios of its own: each P15 check shows up as a notice with its fix and never prevents writing.

UI labels are given in English; the Spanish labels the app ships with are in the glossary at the end of `v1-spec.md`.

```gherkin
Feature: Connections (P1, P15)

  Scenario: E01 First time with no AI connected
    Given Vivarium opens for the first time
    When there is no saved connection
    Then Welcome and connections is shown with Claude, Codex and dictation not connected

  Scenario: E02 Connect Claude through Claude Code
    Given Claude Code is installed and has no session
    When the author presses Connect on the Claude card
    Then Anthropic's official sign-in opens in the browser
    And on returning, the card says "Connected" with their account
    And Vivarium has not read or stored any Claude credential

  Scenario: E03 Claude Code is not installed
    Given Claude Code is not on the computer
    When the author presses Connect on the Claude card
    Then the card explains what is missing and offers to install it
    And Claude is not available until the installation finishes

  Scenario: E04 Connect Codex with the ChatGPT account
    When the author presses Connect on the Codex card
    Then the ChatGPT sign-in opens, asking for permission to use their plan
    And once they accept, the card says "Connected"

  Scenario: E05 Continue without AI
    Given no AI is connected
    When the author chooses Continue without AI
    Then the editor, the roots, the graph, the maps and spelling work
    And the AI actions appear disabled with a line explaining how to connect one

  Scenario: E06 Usage limit reached
    Given a review is running with Claude
    When Claude responds that the usage limit has been reached
    Then the review stops without losing the comments already created
    And a calm notice offers to continue with Codex if it is connected
```

```gherkin
Feature: Library and works (P2, P3, P4)

  Scenario: E07 Choose the existing author space
    Given the Library is opened for the first time
    When the author chooses their existing author folder
    Then Vivarium shows it as the author space
    And it modifies no file until a work is migrated

  Scenario: E08 Create a work by conversing
    Given an AI is connected
    When the author creates a new tree with the Long-form narrative Kit and talks about it
    Then the Zeed is written to one side as the conversation goes on
    And the roots they accept are created when they press Create the tree
    And the work appears in the Library with its folder and its first saved version

  Scenario: E09 Create a work without AI
    Given no AI is connected
    When the author creates a new work
    Then it is created with a blank Zeed to fill in by hand

  Scenario: E10 Migrate "Tidewater"
    Given the author chooses Bring in an existing tree on the folder of "Tidewater"
    When they accept the plan and the proposals of each group
    Then each profile, relationship and secret in the bible becomes a root
    And each episode, chapter and part becomes a branch
    And the originals are archived and linked to their replacement
    And a version of everything was saved before converting
    And the social media and brand folders have not changed

  Scenario: E11 Interrupted migration
    Given the migration was cut off halfway
    When the author opens the work again
    Then Vivarium offers to resume it where it stopped or to go back to the version from before

  Scenario: E12 Facts from unpublished parts
    Given the bible marks a fact as a draft
    When the migration finishes
    Then that fact stays as a draft in its root, tied to the part it comes from
```

```gherkin
Feature: Writing (P5)

  Scenario: E13 Resume after a few days
    When the author opens the work
    Then they see "Where we are" and the last branch they worked on

  Scenario: E14 Prepare a part
    When the author opens an unfinished branch
    Then they see the episode plan, who appears according to that plan and the mentions, and what to practice

  Scenario: E15 Saving without a button
    When the author stops typing for a few seconds
    Then the text is saved to its Markdown file
    And Vivarium groups the changes into versions without showing anything of git

  Scenario: E16 Changes made outside Vivarium
    Given a file of the work changes from another program
    When Vivarium detects it
    Then it reloads the file and recomputes the graph
    And if there was unsaved text in that file, it asks which version to keep

  Scenario: E17 Focus mode
    When the author turns on focus mode
    Then only the text remains, without columns or bars
```

```gherkin
Feature: Mentions, spelling and metrics (P5, P6, P13)

  Scenario: E18 A mention is underlined
    Given the root "Nora Vance" exists with the alias "Nora"
    When the author writes "Nora" in a branch
    Then those words are subtly underlined
    And hovering over them shows the preview of the root
    And a click opens the root

  Scenario: E19 An undeclared nickname does not count
    When the author writes "Vance" and it is not the name or an alias of any root
    Then it is neither underlined nor counted

  Scenario: E20 Dismiss a false mention
    Given "the note" is an alias of an Object root
    When the author marks "not this one" on an occurrence with another meaning
    Then that occurrence is no longer underlined or counted

  Scenario: E21 The count moves while writing
    When the author adds a mention of June in chapter 5
    Then June's count and last appearance update without waiting for the AI

  Scenario: E22 A planted object that does not come back
    Given an Object root appears in chapter 3 and in no later chapter
    When the author opens Metrics
    Then that object appears in "Planted and not returned"

  Scenario: E23 Spelling knows the roots
    When the author writes "Iris" and "Calloway"
    Then they are not marked as errors
    And a word that is neither in the dictionary nor in the roots is marked
    And it can be added to the custom dictionary
```

```gherkin
Feature: Roots, graph and maps (P6, P12)

  Scenario: E24 Create a root by hand
    When the author creates a root of type Place
    Then it opens with that type's template from the Long-form narrative Kit

  Scenario: E25 Rename a character
    Given the manuscript still says "Rose"
    When the author renames the root to "Clara Whitfield"
    Then "Rose" moves to the root's list of former names
    And Vivarium flags each "Rose" in the text as a continuity comment
    And it does not change any word of the text on its own

  Scenario: E26 A relationship on the map
    When the author creates the Relationship between Nora and Theo with the label "allies"
    Then the general map shows the line between the two with that label

  Scenario: E27 The chapter map
    When the author opens the map of chapter 5
    Then only the roots mentioned in that chapter and their relationships appear

  Scenario: E28 Who knows what at a given moment
    Given the secret "Iris keeps Nora's old messages" says that Nora finds out in part (3 I)
    When the author looks at the map of chapter 2
    Then Nora does not yet appear among those who know it
```

```gherkin
Feature: Chat (P7)

  Scenario: E29 Ideate with the AI
    When the author asks in the chat how Theo could find out about the plan
    Then the AI answers based on the roots and what is published, and says what it has read
    And if it proposes a change to a root, it arrives as a card with Accept, Reject and Edit

  Scenario: E30 Accept a proposal from the chat
    When the author accepts a card that updates the Relationship between Daniel and Iris
    Then the root changes and the graph is recomputed

  Scenario: E31 Reject a proposal from the chat
    When the author rejects a card
    Then no file of the work changes

  Scenario: E32 Ask for a prose fix from the chat
    When the author writes "fix it" about a quoted paragraph
    Then the answer arrives as a proposal on that branch
    And the text only changes if the author accepts it

  Scenario: E33 Ask about a selection
    When the author selects a fragment and chooses Ask the AI
    Then the chat opens with that fragment quoted and the branch as context

  Scenario: E34 Dictate
    When the author presses the microphone and speaks
    Then the transcription appears in the text field so they can review it before sending
    And the audio does not leave the computer
```

```gherkin
Feature: Review and comments (P8)

  Scenario: E35 Review a branch
    When the author presses Review on chapter 5, part I
    Then comments appear anchored to their fragments
    And each one carries a label, a quote, a rationale and, if there is one, a proposal
    And the continuity ones link the root that the text contradicts

  Scenario: E36 Accept a comment
    When the author accepts a comment that has a proposal
    Then the text changes and the comment is resolved
    And Vivarium records that the AI proposed that fragment and the author accepted it

  Scenario: E37 Reject a comment for style
    When the author rejects a comment with the reason "style"
    Then the text does not change
    And the rejection is recorded for the voice

  Scenario: E38 Discuss a comment
    When the author replies "no, Iris doesn't know yet" to a comment
    Then the AI answers in the same thread
    And if it changes its proposal, the card shows the new one

  Scenario: E39 Send their own comment to the AI
    When the author comments on a fragment and sends it to the AI
    Then the AI answers in that thread, with a proposal if needed

  Scenario: E40 Detached comment
    Given a comment is anchored to a sentence
    When the author deletes that sentence
    Then the comment moves to the detached section with the original quote
    And it is never anchored to another fragment

  Scenario: E41 Comments are kept
    Given there are open comments
    When the author closes Vivarium and opens it another day
    Then the comments are still on their fragments
```

```gherkin
Feature: AI drafts (P9)

  Scenario: E42 Request a draft
    Given part II of chapter 5 is empty
    When the author requests a draft
    Then the text arrives as a draft block with its note on top
    And the note says what it moves forward, what it has invented and what it has decided without asking

  Scenario: E43 Edit a draft
    When the author rewrites part of the draft and accepts it
    Then Vivarium records those paragraphs as drafted by the AI and rewritten by the author

  Scenario: E44 Another version
    When the author asks for another version
    Then a new version arrives and the previous one can be restored
```

```gherkin
Feature: Consistency, publishing and close (P10, P11)

  Scenario: E45 A contradiction with the bible
    Given Daniel's root says he spent hours believing he was to blame
    And chapter 3 says it was weeks
    When the author presses Check before publishing
    Then a continuity comment appears on "weeks" that links Daniel's root

  Scenario: E46 Someone knows something they do not know yet
    Given the secret "Nora's plan is aimed at Margot" says that Theo does not know it
    When a new part has Theo act as if he knew it
    Then the check flags it with a continuity comment

  Scenario: E47 Mark a part as published
    When the author marks part II of chapter 5 as published
    Then the facts that came from that part go from draft to firm
    And the cycle close opens

  Scenario: E48 Close the cycle
    When the author accepts the Roots and Where we are proposals and rejects a Voice proposal
    Then the roots and "Where we are" change, and the voice does not
    And a version is saved with the cycle's name
```

```gherkin
Feature: Voice, models and health (P14, P15)

  Scenario: E49 Mark a passage as "this is it"
    When the author selects a paragraph and chooses Mark as "this is it"
    Then the paragraph is added to the ideal voice with its work and its date

  Scenario: E50 One writes, another reviews, with a model down
    Given consistency is assigned to Codex and Codex is disconnected
    When the author presses Check before publishing
    Then the check is done with Claude
    And a notice says that this time the same model drafts and reviews
```

```gherkin
Feature: Navigator, listening, norm, craft, deliveries and appearance (P2, P5, P10, P13, P15)

  Scenario: E51 Reorder a part by dragging
    When the author drags part (II) of chapter 5 to chapter 6
    Then it becomes part (I) of chapter 6 and the others are renumbered automatically
    And a published part cannot be dragged

  Scenario: E52 Group roots without changing their type
    When the author creates the group "High school" in Characters and drops Theo into it
    Then Theo appears in that group and is still a Character

  Scenario: E53 Listen to a part without AI
    Given no AI is connected
    When the author presses Listen to the part
    Then Vivarium reads it with a macOS voice and highlights the sentence being read
    And the author can keep editing while they listen

  Scenario: E54 Fix the norm without AI
    Given the part has two lines of dialogue with a hyphen instead of the em dash (raya) and a pair of straight quotes
    When the author presses Check before publishing
    Then the AI-free phase shows 3 norm warnings
    And Fix all 3 corrects them in a single change that can be undone

  Scenario: E55 See the craft of the parts, with no score
    When the author opens Metrics and chooses Craft
    Then they see, per part, the reading time, the sentence rhythm, the dialogue ratio and what repeats most
    And they see no score, goal or comparison

  Scenario: E56 Copy for publishing
    When the author presses Copy text for publishing
    Then the text is copied with italics, bold and dialogue dashes
    And a notice says how many minutes of reading the part has

  Scenario: E57 A planned date that passes without notices
    Given part (II) has a planned date of Friday, December 12
    When that date passes without the part being published
    Then the date still looks the same on the branch and in the library
    And Vivarium shows no notice and no countdown

  Scenario: E58 System appearance
    Given the appearance is set to System
    When macOS switches to dark mode
    Then Vivarium switches to dark without restarting
    And all text keeps a contrast of 4.5:1 or more

Feature: Navigation (all screens)

  Scenario: E59 The lateral does not go away
    Given the author is writing part (II) of chapter 5
    When they open the Map from Roots
    Then the map opens in the centre
    And the lateral stays in view, now in Roots mode
    And they return to the part with Branches or with Back

  Scenario: E60 Writing without AI, calmly
    Given no AI is connected
    When the author opens a part
    Then the panel says "You write without AI" with no red notice
    And the status bar shows no counter of misspellings or of health
    And Check before publishing still does the phase that needs no AI
```
