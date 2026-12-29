---
source: Private product specification by the product owner ("Vivarium · v1"), translated to English and de-identified for this repository
date: 2026-12-08
---

# Vivarium · v1 scenarios

v1 has 175 scenarios. The original writes them in Gherkin in Spanish so they also serve as acceptance tests; this copy translates them to English Gherkin. In parentheses, the screen where they happen (P1–P28, as in [v1-spec.md](v1-spec.md); E59 and E60 happen on every screen of an open work). E61 to E84, and the corrections of E10, E16, E17, E22, E45, E46, E50, E54, E55, E59 and E60, come from the document of 24 December 2026. E115 to E175 and the corrections of E24, E25, E28, E57, E61, E66, E68, E70, E79, E106 and E112 come from the document of 27 December 2026. A note above a scenario says when it does not apply.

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
    When the author creates a new tree with the Long-form narrative species and talks about it
    Then the Zeed is written to one side as the conversation goes on
    And the roots they accept are created when they press Create the tree
    And the work appears in the Library with its folder and its first saved version

  Scenario: E09 Create a work without AI
    Given no AI is connected
    When the author creates a new work
    Then it is created with a blank Zeed to fill in by hand

  Scenario: E10 Migrate "Tidewater"
    Given the author chooses Import tree and the folder of "Tidewater"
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
    Then it reloads the file, recomputes the graph and tells it in a notice that can be closed
    And if there was unsaved text in that file, it asks which version to keep

  Scenario: E17 Focus mode
    When the author turns on focus mode
    Then only the text remains and, to one side, Vivarium's mark, without columns or bars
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
    Then one of the questions says where that object came up and that it has not come back

  Scenario: E23 Spelling knows the roots
    When the author writes "Iris" and "Calloway"
    Then they are not marked as errors
    And a word that is neither in the dictionary nor in the roots is marked
    And it can be added to the custom dictionary
```

```gherkin
Feature: Roots, graph and maps (P6, P12)

  Scenario: E24 Create a root by hand
    When the author creates a root with the Place template
    Then it opens with the properties that template proposes

  Scenario: E25 Rename a character
    Given the manuscript still says "Rose"
    When the author renames the root to "Clara Whitfield"
    Then "Rose" moves to the root's list of former names
    And Vivarium flags each "Rose" in the text as a Story comment
    And it does not change any word of the text on its own

  Scenario: E26 A relationship on the map
    When the author creates the Relationship between Nora and Theo with the label "allies"
    Then the general map shows the line between the two with that label

  Scenario: E27 The chapter map
    When the author opens the map of chapter 5
    Then only the roots mentioned in that chapter and their relationships appear

  Scenario: E28 What a person knows in a chapter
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
    When the author presses Review on chapter 5, part I, and asks for the AI to read it
    Then comments appear anchored to their fragments
    And each one carries a label, a quote, a rationale and, if there is one, a proposal
    And the Story ones link the root that the text contradicts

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
Feature: Story, publishing and close (P8, P10, P11)

  Scenario: E45 A contradiction with a root
    Given Daniel's root says he spent hours believing he was to blame
    And chapter 3 says it was weeks
    When the author presses Review and asks for the Story reading
    Then a Story comment appears on "weeks" that links Daniel's root

  Scenario: E46 Someone knows something they do not know yet
    Given the secret "Nora's plan is aimed at Margot" says that Theo does not know it
    When a new part has Theo act as if he knew it
    Then the Story reading flags it with a comment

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
    Given the Story reading is assigned to Codex and Codex is disconnected
    When the author presses Review and asks for the Story reading
    Then the reading is done with Claude
    And a notice says that this time the same model drafts and reviews
```

```gherkin
Feature: Navigator, listening, norm, craft, deliveries and appearance (P2, P5, P8, P10, P13, P15)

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
    When the author presses Review
    Then the block "Right away" shows 3 norm warnings
    And Fix all 3 corrects them in a single change that can be undone

  Scenario: E55 See the craft of the parts, with no score
    When the author opens Metrics and chooses The writing
    Then they see, per part, the reading time, the sentence rhythm, the dialogue ratio and what repeats most
    And they see no score, goal or comparison

  Scenario: E56 Copy for publishing
    When the author presses Copy text for publishing
    Then the text is copied with italics, bold and dialogue dashes
    And a notice says how many minutes of reading the part has

  Scenario: E57 A planned date that passes without notices
    Given part (II) has a planned date of Saturday, December 12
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
    Given the author is writing part (III) of chapter 8
    When they open the Map from the bar
    Then the map opens in the centre, in the place of the part
    And the lateral stays in view, with the Tree at the top
    And they return to the part with Branches or with Back

  Scenario: E60 Writing without AI, calmly
    Given no AI is connected
    When the author opens a part
    Then the panel says "You write without AI" with no red notice
    And the status bar shows no counter of misspellings or of health
    And Review still does everything that needs no AI

  Scenario: E64 Reviewing in one place
    Given part (III) of chapter 8 has 1 misspelling and 3 norm warnings
    When the author presses Review
    Then the panel shows the 4 warnings right away, without waiting for the AI
    And it offers the readings Story, Writing and Correction, as they were last chosen
    And when they mark the part as published they see what is still open and can publish it all the same
```

```gherkin
Feature: The work's documents (P19)

  Scenario: E61 The Outline at a glance
    Given the work has nine episodes and 8 (III) is being written
    When the Outline is opened
    Then the Journey shows "You are here" on episode 4
    And below each episode are its chapters, the day before, the threads and the status of its parts
    And in a work of the Essay species the same screen is called Syllabus (Temario)

  Scenario: E62 The view comes from the text
    Given the Zeed has a paragraph that starts in bold and carries "(decidido)"
    When the Zeed is opened
    Then that paragraph is seen as a decision card
    And the paragraphs Vivarium does not recognise appear in "Unclassified", at the end
    And in Text no Markdown symbol is seen
```

```gherkin
Feature: iPhone and iPad

  Scenario: E63 Going on with the iPhone
    Given the author left part (III) of chapter 8 half written on the Mac
    When they open Vivarium on the iPhone
    Then Branches shows "You go on with 8 (III)" and opens it with one tap
    And opening the chat raises a sheet, with the part still in view above it
    And on the iPad the same part opens with the lateral and the panel, as on the Mac
```

```gherkin
Feature: Inserting, adding to a root and revisions (P16, P20, P21)

  Scenario: E65 Insert a block with the keyboard
    Given the author is on an empty line of part (III)
    When they write "/graf" and press ↵ on Bar chart
    Then the chart appears on that line, ready to be filled in
    And in the file it is a block of text that can be read without Vivarium

  Scenario: E66 The hyphen writes the dialogue dash
    When the author starts a paragraph of a part with a hyphen
    Then it becomes the dialogue dash and not a list
    And in a document of the work, or in a work in Libre, the same hyphen does start a list

  Scenario: E67 A working block is not published
    Given the part has a task list
    When the author copies the text for publishing
    Then the list is not copied and the notice says so
    And the list stays in the part, marked "Not in what is published"

  Scenario: E68 Keep a sentence in a root that exists
    When the author selects a sentence about the Tidewater boathouse, presses Add to a root and keeps it in the property "How it feels to be there"
    Then the card of the boathouse shows the fact with the part as its source
    And as the part is a draft, so is the fact
    And the text of the part does not change

  Scenario: E69 Create a root from the text
    Given there is no root for "the lantern"
    When the author selects it, presses Add to a root and creates "Iris's lantern" as an Object
    Then the root is born as a draft, with "the lantern" as an alias
    And "the lantern" is underlined as a mention across the work

  Scenario: E70 The card says something else
    Given Theo's card says that his boat is blue
    When the author keeps in it a sentence where it is grey
    Then Vivarium shows both values and asks what to do
    And it does not change the card until the author chooses
    And if they choose "It changes from 8 (III)", up to that part the boat is still blue

  Scenario: E71 A revision writes itself down
    When the author reworks a passage of a published part
    Then Revisions keeps the before, the now and the date
    And it leaves the reason to be written, with no notice asking for it
```

```gherkin
Feature: Views that are touched, waits, focus mode and voice (P5, P13, P14, P16, P19)

  Scenario: E72 Understand a metric without help
    Given June has not appeared since part 5 (II) and 8 more parts have been written
    When the author opens Metrics
    Then a question says so in a whole sentence
    And pressing See it opens June's journey on the right, without leaving the view
    And pressing "It is fine like this" sets the question aside, and it does not return while the fact stays the same

  Scenario: E73 Move a delivery and undo it
    Given part 9 (I) is planned for Friday, December 18
    When the author drags it to Tuesday the 22nd
    Then the delivery stays on Tuesday the 22nd and a notice offers Undo
    And pressing Undo takes it back to Friday the 18th
    And a published part cannot be dragged

  Scenario: E74 Change the Outline without opening the text
    When the author presses episode 5 in the Journey
    Then its parts open below
    And pressing the summary of 9 (II) lets them write it right there
    And the change is in escaleta.md and is seen the same in Text

  Scenario: E75 Waiting without getting lost
    When the author presses Copy for publishing and it takes more than 200 ms
    Then the button is disabled and spins without changing its width
    And when it ends it says "Copied" and after two seconds it goes back to rest
    And if it fails, the reason comes out beside it and the button says "Try again"

  Scenario: E76 Ask in focus mode
    Given the author is in focus mode with a sentence selected
    When they press Vivarium's mark
    Then a card opens beside the text, the text does not move and the question is about that sentence
    And after closing it they can go on writing while the AI thinks
    And a dot on the mark says that there is an answer

  Scenario: E77 Change a trait of the voice
    When the author opens the trait "Explains the emotion after the gesture" and presses "I want to change it"
    Then the trait stays in the current voice and appears in The distance
    And the log writes down the change with its date
    And everything is saved without pressing any button
```

```gherkin
Feature: Trees, right click, the chat enlarged and approving (P2, P4, P5, P7, P23)

  Scenario: E78 Change the state of a tree
    Given "Cuentos" is In progress
    When the author presses its state and chooses On hold
    Then the card shows On hold and a notice offers Undo
    And sorted by state it comes out in the group On hold

  Scenario: E79 Archive and delete a tree
    When the author archives "Cuentos"
    Then it goes to Archived without asking and its folder does not move
    And when they press Delete, an alert says what goes with it and offers Archive or Cancel
    And if they confirm, the whole folder goes to the Mac's Trash
    And with the copy connected, the alert also says that it is taken off the other devices

  Scenario: E80 Add a tree from a folder that was found
    Given the author space has a folder that already is a tree and is not in the Library
    When the author presses Import tree and chooses it
    Then it is added as it is, without going through the plan
    And a folder Vivarium cannot import is seen but cannot be chosen

  Scenario: E81 Right click on the text
    Given the author has selected "farol"
    When they right-click and choose Look up
    Then the macOS dictionary opens with that word
    And choosing Turn off spelling takes the underlines away and the action becomes Turn on spelling

  Scenario: E82 The chat in the whole window
    Given the author has a question half written in the panel
    When they enlarge the chat to the whole window
    Then they see the same conversation, with the question half written
    And back in the panel they are in the same part, where they were

  Scenario: E83 A second reading when approving
    Given the second reading is on and Claude wrote the draft
    When the author approves part 8 (III)
    Then Codex reads it and the author can go on writing
    And if it leaves comments, the part stays a draft until the author presses Approve
    And if it leaves none, the part is approved and that can be undone

  Scenario: E84 The second reading fails
    When the connection is cut during the reading
    Then Vivarium says why and offers to try again, to have the other model read it or to approve without a reading
    And the part stays a draft
```

```gherkin
Feature: Search the whole work (P24)

  Scenario: E85 Reach the search
    Given the author is on any screen of the work
    When they press ⇧⌘F, "Search" in the lateral or Edit › Search the whole work
    Then the search page opens with the caret in the field
    And if they came from focus mode, on going Back the part is where it was and in focus mode

  Scenario: E86 Search from the chat
    Given no conversation contains "bicicleta"
    When the author presses "Search the whole work" in the list of the chat
    Then the search opens with "bicicleta" written and already looked for
    And Back returns them to the chat

  Scenario: E87 Before writing anything
    When the author opens the search without writing anything
    Then they see the last things they looked for, five at most
    And pressing Forget makes them disappear
    And the first time they only see which places are searched

  Scenario: E88 Whole words, without accents and with ñ
    Given the work contains "canción", "años" and "farol"
    When the author looks for "CANCION"
    Then "canción" is found
    And "anos" does not find "años"
    And "faroles" does not find "farol"
    And "el farol" only finds the two words together

  Scenario: E89 Search every place at once
    Given no AI is connected
    And "farol" is in a part, a root, the Outline, a decision, a note and a conversation
    When the author looks for "farol"
    Then the six come out, in the groups Branches, Roots, Tree, Notebook and Conversations
    And each one says where it is and shows the sentence with the word marked
    And no notice says that the AI is missing

  Scenario: E90 Keep to one place
    Given "farol" has 10 results, 4 of them in Branches
    When the author presses "Branches · 4"
    Then only those 4 are seen
    And if they write a word that is not in Branches, they read that there is nothing there and can see those of the whole work

  Scenario: E91 One click shows the result
    When the author presses a result or reaches it with the arrows
    Then on the right they see the sentence with what comes before and after
    And the list neither moves nor changes

  Scenario: E92 Open leads to the exact place
    When the author presses Open, double-clicks or presses ⌘↵ on a result of 8 (III)
    Then 8 (III) opens at that paragraph, with the word marked
    And a published part opens to be read
    And a result of the chat opens the conversation at that message

  Scenario: E93 Come back to the search
    Given the author opened the third result with the filter Branches on
    When they press "Back to the search", ⇧⌘F or Back
    Then they find the same word, the same filter, the same chosen result and the list at the same height
    And if they press × instead, the strip and the mark go away and they stay where they are

  Scenario: E94 Hundreds of results
    Given "casa" comes out 272 times in Branches
    When the author looks for it
    Then the results of Branches come folded by the first level of the tree, each with its number
    And "See more" brings 50 each time

  Scenario: E95 It is not in the work
    When the author looks for "bicicleta" and it is not there
    Then they read that it is not in this work, with no suggestions
    And if they look for a sentence that is not there as written, they can look for each word that does exist, with its number

  Scenario: E96 Not everything could be looked at
    Given 5 (II) cannot be read
    When the author looks for "farol"
    Then they see the other results and that 5 (II) could not be looked at, with Try again and See in Health
    And if the whole search fails, it says so, offers to try again and keeps the word

  Scenario: E97 The result changed or no longer exists
    Given the list shows a sentence of 8 (III) and another of 8 (IV)
    When 8 (III) stops saying the word and 8 (IV) is archived
    Then the first says that the sentence has changed, with Open the part and Remove from the list
    And the second says that 8 (IV) is no longer in the tree, without Open
    And if the sentence changes but keeps the word, it is brought up to date by itself

  Scenario: E98 Search on the iPhone and the iPad
    When the author taps the magnifying glass in Branches, Roots or Notebook of the iPhone and taps a result
    Then a sheet comes up with the sentence and Open
    And after opening it, "Search" returns to the list as it was
    And on the iPad the magnifying glass is in the bar and the detail comes out on the right
```

```gherkin
Feature: Notes and publishing (P10, P16)

  Scenario: E99 Write a note
    When the author presses "Write a note…" and writes a sentence without a title
    Then it is saved by itself and comes out in the list with that sentence as its title
    And if they leave without writing anything, no empty note remains

  Scenario: E100 Give it shape without seeing signs
    When the author types ## and a space, or selects a word and presses Bold
    Then they see the heading or the bold, and no Markdown sign
    And they do not see it either when the note is opened again

  Scenario: E101 Keep a conversation
    When the author chooses "Keep as a note in the Notebook" in the menu of a conversation
    Then they stay in the chat and see that it was kept in Notes, with Undo
    And pressing Undo takes the note away without asking
    And if it could not be kept, it says so and offers to try again

  Scenario: E102 Read a conversation that was kept
    When the author opens that note
    Then their questions are on the right, with a background and "Tú", and the answers on the left, without a background and with the name of the AI
    And no line starts with ">"
    And if they touch up a message, the chat does not change
    And if the conversation was deleted from the chat, "Open the conversation" does not come out

  Scenario: E103 Remove a note
    When the author presses Remove
    Then a question says what is deleted, with the focus on Cancel
    And if the note is a conversation, it says that it is still in the chat
    And on confirming, the next one opens and they see "Note removed"

  Scenario: E104 A note that is not being saved
    Given the folder cannot be written
    When the author writes in a note
    Then they read that it could not be saved and that what they wrote is still there, with Try again
    And they can go to another note without losing what they wrote
    And the list says "Not saved" until it is saved

  Scenario: E105 Notes on the iPhone and the iPad
    When the author swipes a note on the iPhone or opens its ⋯ menu
    Then they can remove it, with the same question as on the Mac
    And from ⋯, beside the name of a conversation, they can keep it in Notes

  Scenario: E106 No platform by its name
    When the author marks a part as published, looks at it in the Calendar or copies the text
    Then no text names a platform
    And they read that Vivarium does not publish for them, and to come back to mark it
```

```gherkin
Feature: Header image, HTML and PDF, and the detail of the Notebook (P5, P10, P16)

  Scenario: E107 Put a header image
    Given the part 8 (III) has no header image
    When the author drags an image over the title, pastes it or chooses it
    Then the image stays above the title, whole and not cropped
    And it is not shown in focus mode and does not change the reading time

  Scenario: E108 A file that is not valid
    When the author drops a file that is not an image
    Then they read that it is not an image and which formats are valid, and can choose another
    And if there already was an image, it stays

  Scenario: E109 Change it, describe it and remove it
    Given the part has a header image
    When the author presses Remove
    Then the image disappears without asking and a notice offers Undo
    And changing it for another can be undone too
    And the description they write is read by screen readers and does not come out in the text

  Scenario: E110 The image cannot be found
    Given the file of the image was deleted outside Vivarium
    When the author opens the part
    Then they read that the header image cannot be found, with Look for it and Remove
    And it comes out in Health too

  Scenario: E111 Publish with a header image
    Given the part has a header image
    When the author presses Mark as published
    Then they see the image and that it has to be uploaded where they publish, at the start of the part, with Show in the Finder
    And on copying the text, the notice says that it goes without the header image
    And if the part has no image, that line does not come out

  Scenario: E112 Save as HTML and PDF
    When the author presses "Save as HTML and PDF…" and chooses a folder
    Then both are saved with the same text and its scene breaks, without the title or notes
    And a notice offers Show in the Finder
    And if one fails, it says which, and the other stays saved

  Scenario: E113 The header image on the iPhone and the iPad
    When the author taps the image on the iPhone
    Then they can change it, describe it, save it to Photos or remove it
    And on the iPad the same actions come out over the image when it is tapped

  Scenario: E114 A decision or a revision, on the right
    When the author presses an entry in Decisions or in Revisions
    Then its detail and its actions come out on the right and the list does not move
    And pressing another changes the detail; the × closes it
    And on the iPhone a sheet comes up
```

```gherkin
Feature: The copy in the cloud (P10, P25)

  Scenario: E115 The scene break is kept on publishing
    Given the part has two scenes separated by ***, a scene title, a comment and a task list
    When the author copies the text for publishing or saves it as HTML and PDF
    Then the *** is between the two scenes in all three cases
    And the scene title, the comment and the task list do not come out

  Scenario: E116 Connect the copy for the first time
    Given the work is only on this Mac
    When the author presses Connect, chooses GitHub and confirms the code in the browser
    Then Vivarium creates a private copy and uploads the work
    And they can go on writing while it uploads
    And Vivarium has not seen their password and has no access to their other projects

  Scenario: E117 Connect somewhere else
    When the author chooses "Somewhere else" and pastes the address, user and key of an empty repository
    Then the work is uploaded there
    And the key stays in the Keychain, not in the work's folder
    And if the repository already has other things, it says so and touches nothing

  Scenario: E118 Cannot sign in
    When the code expires, permission is refused or the key is not valid
    Then they read what happened and can try again
    And nothing has been uploaded

  Scenario: E119 The folder is in iCloud
    Given the space's folder is inside iCloud Drive or a Documents folder that iCloud keeps
    When the author presses Connect
    Then they read "Your folder is in iCloud" and can move it
    And the copy is not connected until they move it

  Scenario: E120 The copy runs by itself
    Given the copy is connected and there is internet
    When Vivarium saves a version
    Then it uploads it without the author doing anything
    And at the bottom, beside "Saved", it says "Copy up to date"

  Scenario: E121 What you wrote on another device arrives
    Given the author wrote a note on the iPhone and it was uploaded
    When they open Vivarium on the Mac or come back to it
    Then the note is in the Notebook
    And it shows in "Latest changes" with the iPhone and the time, with no notice

  Scenario: E122 Writing without connection
    Given there is no internet
    When the author writes and 2 versions are saved
    Then it says "2 changes to upload", with no notices and no alert colour
    And when the connection returns they upload by themselves

  Scenario: E123 Changes in different passages
    Given one paragraph of 8 (III) changed on the iPhone and another on the Mac
    When both come up to date
    Then 8 (III) has both changes and nothing is asked
    And the versions of each device are kept

  Scenario: E124 Two versions of the same passage
    Given the same paragraph of 8 (III) changed on the iPhone and on the Mac
    When the Mac brings the iPhone's
    Then it asks which one to go on with, lets them see the differences and allows keeping both or deciding later
    And the one not chosen is still in Versions
    And while deciding they can go on writing

  Scenario: E125 Deleted in one place and changed in another
    Given the author deleted 9 (I) on the iPad and later changed it on the Mac
    When they come up to date
    Then they read "Do you keep 9 (I)?" and the part stays until they answer

  Scenario: E126 See what changed and where
    When the author presses a change in the list
    Then on the right they see what was added and removed, with Open
    And "Your devices" says when each came up to date
    And on the iPhone the detail rises in a sheet

  Scenario: E127 Delete and recover a tree
    Given the copy is connected
    When the author deletes "Cuentos" and confirms
    Then it is taken off every device
    And with "Recover the tree", in Copy in the cloud, it returns whole and in the state it had
    And if something was not in the copy, the alert said so before deleting

  Scenario: E128 Bring the space to another device
    Given the author opens Vivarium for the first time on another device
    When they choose "Bring my space", sign in to GitHub and confirm the copy
    Then their trees, voice, practice guide and the record of what they wrote and what the AI proposed are downloaded
    And they can enter the Library before it ends
    And if it is cut off, it goes on where it was

  Scenario: E129 A file that does not fit
    Given 8 (II) carries a 180 MB video
    When the work is uploaded
    Then everything else is uploaded and they read "1 file does not fit in the copy"
    And on the iPhone, in its place it says "This video is only on your Mac"

  Scenario: E130 The copy asks for something
    When GitHub asks to sign in again or the copy no longer exists
    Then at the bottom it says "Copy: check" and the page says what to do
    And the work is still whole on the device

  Scenario: E131 Disconnect the copy
    When the author presses Disconnect and confirms
    Then this device stops uploading and bringing
    And nothing is deleted, here or on GitHub

  Scenario: E132 The copy on the iPhone and the iPad
    Given the Mac is off
    When the author writes on the iPhone with a connection and then opens the iPad
    Then what they wrote on the iPhone is on the iPad
    And if they left the iPhone without coverage, it arrives when they open Vivarium on the iPhone again
```

```gherkin
Feature: Roots, properties and templates (P6, P26)

  Scenario: E133 Every root carries the same base
    Given the work has a Character, a Song invented by the author and a blank root
    When the author opens each
    Then the three have name and aliases, template, one line, status, connections, source and free text
    And the three are recognised in the text, appear on the Map and count in Metrics

  Scenario: E134 Fill in a new root
    When the author creates "Iris's house" with the Place template
    Then they see empty the properties the template marks, with their help in grey
    And what they write is saved by itself
    And the next time they open it, those still empty are not seen and wait in "Add a property"

  Scenario: E135 Add a property of the template
    Given Theo has no "What is at stake"
    When the author presses Add a property and chooses it
    Then the property appears on Theo's card with the caret inside
    And it is no longer in the list of those missing

  Scenario: E136 Invent a property
    When the author writes "Boat" in Add a property and it does not exist
    Then they can create it with what it holds and where: only in Theo or in the Character template
    And if they choose the template, the other characters do not see or warn of it
    And if Theo already had "Boat", they could not create another with that name

  Scenario: E137 An invented property connects too
    Given the author creates "Who sings it" in the Song template, holding another root
    When they choose Margot
    Then the Map draws the line between the song and Margot, and it shows on both cards
    And if they create "Where it plays" holding a moment, the song appears on the Timeline

  Scenario: E138 A value that changes from a part on
    Given Theo's boat has been blue since always
    When the author presses "It changes at another moment", writes "A grey boat" and chooses 8 (III)
    Then the card says "A grey boat" and below "Since 8 (III) · before, a blue boat"
    And the change shows in "How it changes"
    And as 8 (III) is a draft, it carries a half circle until it is published

  Scenario: E139 Each part uses what holds at that moment
    Given Theo's boat is grey since 8 (III)
    When the author hovers over "Theo" in 3 (I)
    Then the preview says that his boat is blue
    And the AI and Review use that value in 3 (I) too, and the grey one from 8 (III)
    And the chapter Map shows the labels that hold in that chapter

  Scenario: E140 The part of a "Since" no longer exists
    Given a value of Theo holds since a part that has been deleted
    When the author opens Theo
    Then the value is still there and says "Since a part that is no longer there"
    And they can choose another part or Since always, and Vivarium does not choose for them

  Scenario: E141 Connect two roots without creating another
    When the author pulls from Nora to June on the Map and writes the label "they avoid each other"
    Then the line shows on the Map and the connection on both cards
    And no Relationship root is created
    And if they press Create its root, the new Relationship keeps the label and its "Since"

  Scenario: E142 "Who knows" in any root
    Given the author adds "Who knows" to Iris's lantern
    When they say that Theo suspects it since 8 (III)
    Then that moment shows in Discoveries, in Moments and in Journey
    And if they change it from that view, it changes in the root

  Scenario: E143 Change a root's template
    Given a Character has Age and How they speak written
    When the author changes it to the Group template
    Then before changing they see what it gains and what it keeps
    And Age and How they speak stay in the root with what they said
    And it can be undone

  Scenario: E144 Edit a template
    Given 9 characters have Age written
    When the author removes Age from the Character template
    Then those 9 keep it as a property of their own
    And sorting the template's properties changes the order in all its roots
    And if they create another tree, its Character template is the species' one

  Scenario: E145 Change what a property holds
    Given 5 characters have "Where they live" written as text
    When the author changes what it holds to another root
    Then Vivarium says that 3 link by themselves, because there is a place with that name, and 2 stay as text
    And nothing changes until they accept
    And if nobody had it written, it would not ask

  Scenario: E146 Create, duplicate and delete a template
    When the author creates Suspect with the properties of Character
    Then it shows in "Yours", and changing Character later does not change Suspect
    And deleting a template used by 12 roots turns the 12 into blank ones with everything written
    And if none uses it, it is deleted without asking and can be undone

  Scenario: E147 A root without template
    Given someone has added by hand a root without type, or with one that does not exist
    When the author opens it
    Then it shows as blank, with "We do not know which template it uses" and Choose template
    And what Vivarium does not know is shown as text and is not erased from the file
    And Health does not count it as an error

  Scenario: E148 Roots and templates on the iPhone and the iPad
    When the author taps a property on the iPhone
    Then its detail rises in a sheet, with "Since" and its source
    And they can add a property, invent it and edit the templates as on the Mac
    And on the iPad the detail comes out on the right
```

```gherkin
Feature: Any work: species, approving, publishing and verse (P3, P20, P23, P27, P28)

  Scenario: E149 Create a work in Libre
    When the author creates a tree, chooses Libre, blocks and topics and "All together, when it is ready"
    Then the AI starts with «Cuéntame de qué va» and asks who it is for and what the reader takes away
    And the lateral says «Bloques y temas» and the order is called «Índice»
    And the Tree has no Calendar
    And on no screen are episode, chapter, scene or character read

  Scenario: E150 Name the levels
    Given the author chooses their own words and writes «Lección»
    Then Vivarium proposes «Lecciones» and «la», and both can be corrected
    And below it reads «Nueva lección», «Aprobar la lección» and «7 de 14 lecciones aprobadas»
    When they give another level the same name
    Then it says «Ya hay un nivel «Lección»» and does not let them go on

  Scenario: E151 The species travels with the tree
    Given a tree was created with an earlier version of Libre
    When Vivarium is updated
    Then the names and rules of that tree do not change
    And if a tree uses a species Vivarium does not know, it opens with the basic words
    And on saving nothing of that species is changed

  Scenario: E152 Change species in the middle of a work
    Given "Pan de casa" is in Libre, with 14 topics
    When the author chooses Change species… and Long-form narrative in the tree's settings
    Then they read what they gain and keep before accepting
    And what is written, the levels, the names and the own templates stay the same
    And what the new Zeed does not ask goes to "Unclassified"
    And there is a version saved from before

  Scenario: E153 Add and remove a level
    Given the work has 5 blocks with 14 topics
    When the author removes the Block level and confirms
    Then the 14 topics stay in a single list, in the same order
    And the names of the 5 blocks stay in a note of the Notebook
    And the last level does not offer to be removed

  Scenario: E154 Approve when the work comes out all together
    Given topic 3.2 is a draft and a fact of «Pliegue» comes from it
    When the author presses «Aprobar el tema»
    Then the topic is approved and the fact becomes firm
    And the cycle close opens
    And Mark as published shows nowhere for a topic

  Scenario: E155 Decide what comes out, block by block
    Given a work in Libre has a table and a task list in the same topic
    Then the table comes out on publishing and the list does not
    When the author chooses "Only for me" on the table's handle
    Then the table stays and carries "Only for me · not in what is published"
    And in Long-form narrative, "Let it out" on a table makes that one come out and not the others

  Scenario: E156 Publish the whole work
    Given 7 of 14 topics are approved
    When the author opens Publish the work… and saves with only what is approved
    Then the HTML and the PDF carry title, authorship, index and those 7 topics
    And they carry neither the comments nor the "Only for me" blocks
    And if one of the two fails, it says which and leaves no half file

  Scenario: E157 Correct after publishing
    Given the work was marked as published on March 3
    When the author changes two topics
    Then the index says "You have changed 2 topics since then" and which
    And it offers See what changed and Publish again…
    And the version of March 3 can be read whole

  Scenario: E158 Write a verse
    When the author inserts a Verse block and writes two stanzas
    Then each line is a verse and the blank line separates the stanzas
    And a verse that does not fit wraps with an indent
    And on publishing the verse breaks are kept
```

```gherkin
Feature: What the reader learns, views, dates and material (P8, P13, P17, P18, P22)

  Scenario: E159 What the reader learns
    Given in "Pan de casa" «Pliegue» is explained in 3.2, which is a draft, and «Autólisis» is explained in no topic
    When the author opens Discoveries
    Then Pliegue shows in "Now" and Autólisis in "Not decided where"
    And the reader shows in the view although there is no root with that name

  Scenario: E160 Name something before explaining it
    Given «Sal» is explained in 2.2 and already appears in 1.2
    When the author opens Metrics
    Then they read that «Sal» appears in 1.2 and is not explained until 2.2
    And the same shows in Where we are, in Discoveries and on reviewing 1.2, without AI
    And "It is fine like this" sets it aside in all of them

  Scenario: E161 A view comes out when needed
    Given no root of the work has a date
    Then the Timeline does not show in the Tree
    When the author writes "from February to April" in a moment of «Masa madre»
    Then the Timeline shows in Views, and a notice says it only once, with See it

  Scenario: E162 Dates that are not a day
    When the author writes "around 1920" in a property that holds a moment
    Then Vivarium shows what it understood before saving it
    And on the Timeline it is drawn with soft edges
    And the scale moves to years if the other dates are years too

  Scenario: E163 Add material and quote it
    Given the author adds an interview with a baker
    When they select a line and press Quote in 3.2
    Then the quote goes where the caret was, with the name and the minute below
    And the material says it has been used in 3.2
    And on publishing, the source comes out only if "Where each quote comes from" is ticked
```

E164 does not apply: the author decided that material goes up to the copy like everything else, so there is no switch per thing. It is kept here as it was written.

```gherkin
  Scenario: E164 Material does not leave the device without permission
    Given the copy in the cloud is connected
    When the author adds an interview without ticking "Upload it to the copy in the cloud"
    Then the interview is not uploaded
    And on the iPhone its quotes are seen and a notice that it is on the Mac
```

```gherkin
Feature: Review, devices and views of the Tree (P5, P8, P15, P22)

  Scenario: E165 Review a text that is not fiction
    When the author presses Review on topic 3.2
    Then the readings are Content, Writing and Correction
    And nothing talks about dialogue, characters or scenes
    And Content warns if the topic contradicts another topic or a root

  Scenario: E166 Any work on the iPhone and the iPad
    When the author opens "Pan de casa" on the iPhone
    Then they read the same names as on the Mac
    And «Aprobar el tema» is in ⋯; on the iPad, in view
    And from Add material they can take a photo or record an interview

  Scenario: E167 The Tree shows what looks at the whole work
    Given "Tidewater" comes out in installments and has dates, secrets and material
    When the author looks at the lateral
    Then the Tree has Zeed, Tone, Outline, Where we are and one line, Views, with a 4
    And inside are Timeline, Discoveries, Canon and Calendar
    And neither Roots nor the Notebook repeat them
    And in "Pan de casa", which comes out all together, there is no Calendar

  Scenario: E168 Open and fold the Views
    Given the Views are folded
    When the author presses "Views"
    Then they open below, without changing what is in the centre
    When they open Discoveries and fold them again
    Then only Discoveries stays in view
    And on opening the tree again they are as they were left

  Scenario: E169 Decide where someone finds out
    Given Iris is in "Who knows" of "The old messages" with "Not yet"
    When the author opens Discoveries
    Then Iris shows in "Not decided where", with "The reader has been waiting since 2 (I)."
    When they choose 9 (I) in the panel
    Then the moment moves to "What is coming", before Theo's in 10 (I)
    And a notice says "Iris finds out in 9 (I)", with Undo
    And it is written in "Who knows" of the root

  Scenario: E170 See a secret whole
    Given in Moments one of "The old messages" is chosen
    When the author presses "Journey"
    Then "The old messages" is still chosen, inside "The reader is ahead"
    And its line goes from episode 1 to the column "Not decided", with the part under each circle
    And the panel shows its history, with the sentence of each moment and what is left to decide

  Scenario: E171 Know what each one keeps quiet and believes while writing
    Given Nora and Iris are in 8 (III)
    When the author opens the Prepare card
    Then they read what Nora keeps quiet, what Iris believes and suspects, and what both know
    And they read what is found out in that part
    And in a guide they read what the reader already knows, what they learn here and what they do not know yet

  Scenario: E172 Mark it from the text or on closing the cycle
    Given Theo was foreseen to find out about "The old messages" in 10 (I)
    When the author selects a sentence of 8 (III) and chooses "Someone finds out here", Theo and "Knows"
    Then they read "You had it foreseen in 10 (I). It moves to 8 (III)."
    And if they choose "Suspects", what was foreseen stays in 10 (I)
    When they close the cycle with an AI connected
    Then each proposal arrives with its sentence and does not count until they accept it

  Scenario: E173 The part moves, is deleted or published
    Given Theo finds out about "The old messages" in 10 (I)
    When the author moves 10 (I) on the Board
    Then the moment goes with it
    When they delete 10 (I)
    Then the moment returns to "Not decided where" and says "It was in 10 (I), which you have deleted."
    When they publish or approve a part with a foreseen moment and no sentence pointed out
    Then Discoveries asks only once whether they find out there

  Scenario: E174 Something does not fit
    Given Theo finds out in 8 (IV) and starts to suspect it in 9 (I)
    When the author opens Discoveries
    Then at the top "To look at" shows, with "Theo knows it before suspecting it."
    And it shows without AI, and stops showing on correcting it

  Scenario: E175 Discoveries on the iPhone and the iPad
    Given the author opens Discoveries on the iPhone
    When they swipe a moment with no part
    Then they choose where in a sheet
    And in Journey each secret is a card with its line vertical
    And on the iPad the line goes under the name and the detail stays on the right
```
