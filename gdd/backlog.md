# Backlog

Give each item its expected color. Product work starts at `todo` and becomes `briefed` when it has a brief. It is `integrated` while it waits on main for release and `done` once it is in use. For `dropped` items, record who dropped the work and why. Add gate failures and follow-up work as they come.

| Id | What | Color | Phase | Brief | State |
|---|---|---|---|---|---|
| write-next-part | The author writes Tidewater's next part in Vivarium, saved as Markdown in their own folder. [#1] | yellow | | | todo |
| review-in-the-text | The AI reviews a part with comments anchored to its fragments, and the prose changes only when the author accepts. [#2] | yellow | | | todo |
| check-and-publish | Before Wattpad, norm slips are fixed without AI, a second model checks continuity, and the part is copied ready to paste. [#3] | yellow | | | todo |
| close-and-resume | Closing a cycle updates the roots and Where we are, so the next session picks up the thread in Vivarium. [#4] | yellow | | | todo |
| roots-as-truth | Tidewater's bible lives as linked roots, with mentions, spelling, maps and metrics computed without AI. [#5] | yellow | | | todo |
| chat-with-the-work | The author thinks the story through with an AI that has read the work, and its changes arrive as proposal cards. [#6] | yellow | | | todo |
| ai-drafts | When stuck, the author asks for a draft that arrives as a marked block with a note on what it invented. [#7] | yellow | | | todo |
| author-voice | The author's current and ideal voice grow from what they accept and mark as their own. [#8] | yellow | | | todo |
| listen-and-dictate | The author hears a part read by a macOS voice and dictates locally, with no AI and no audio leaving the Mac. [#9] | yellow | | | todo |
| new-tree | The author starts a new work by talking about it, and Vivarium creates its folder, Zeed and first roots. [#10] | yellow | | | todo |
| bring-in-manuscript | Bring the author's current manuscript folder into Vivarium's format without losing anything (P4, E10–E12); the next change of goal write-next-part [#1] | yellow | | | todo |
| versions | Group saves into versions and read or restore a branch's versions in the Versions tab (P5, E15); a change of goal write-next-part [#1] | yellow | | | integrated |
| visual-gate | Automated gate that compares WebKit screenshots of each screen with its rendered artboard in design/canvas; waits for a way to render the artboards outside the design tool <!-- gdd:when {"when":"touch:ui/**","change":"write-next-part"} --> | red | | | todo |
| seat-write-next-part-39 | Go through what write-next-part left for afterwards: minutes_per_change | red | | | todo |
| discuss-comments | Reply to a comment, the AI answering and changing its proposal in the thread, sending the author's own comments to the AI, and filtering cards by label and status (P8, E38, E39); a change of goal review-in-the-text [#2] | yellow | | | todo |
| connect-codex | Connect Codex with Sign in with ChatGPT and send consistency to it when connected (P1, E04, E50); a change of goal check-and-publish [#3] | red | | | todo |
| claude-smoke | Scheduled smoke test of the spawn contract against the real claude binary, outside the change gates (integrations-findings §3) | yellow | | | todo |
| seat-write-next-part-57 | Go through what write-next-part left for afterwards: minutes_per_change | red | | | todo |
| seat-write-next-part-63 | Go through what write-next-part left for afterwards: rounds_per_change | red | | | todo |
| seat-write-next-part-72 | Go through what write-next-part left for afterwards: minutes_per_change | red | | | todo |
| seat-write-next-part-77 | Go through what write-next-part left for afterwards: rounds_per_change | red | | | todo |
| stable-autosave-check | The writing-4 check of the 2-second autosave failed once in a gates run under a load average of 35 and passed 3 of 3 right after; make the check and the save path hold their timing on a busy machine [#1] | yellow | | | todo |
| crash-safe-save | A save interrupted between moving a part aside and putting the new one in place never leaves the part missing: opening a work restores any .vivarium-old-* file to its name, and the race check refuses a missing part (review findings f4 and f24 of write-next-part) [#1] | yellow | | | integrated |
| quiet-gate-windows | The whole gates open the debug app off screen and without taking focus, with WebKit's background throttling turned off in debug builds only, so running the checks never interrupts the author's own work [#1] | yellow | | | integrated |
| parallel-journeys | Once the debug app opens off screen, the journeys and design gates run their test files three at a time instead of one, each app on its own WebDriver port and space copy, cutting a whole gates run from about 15 minutes to 5 [#1] | yellow | | | integrated |
| store-open-writer-race | A program that keeps a part's file open for writing can append to the moved-aside file after the store checks its hash, and the store then removes it; the save needs a strategy that cannot lose that append (reviews of norm-check, crash-safe-save and mark-published) | red | | | todo |
| resume-minors | Resume: an outside edit between the engine opening a branch and the UI showing it can be missed; history in a partial clone may fetch, and git may walk into an enclosing repository; a CRLF blank line merges two "Dónde estamos" paragraphs; resume-2 does not pin the 2-second pause | yellow | | | todo |
| norm-wrapped-quotes | The norm check pairs straight quotes one source line at a time, so a quotation split across a hard-wrapped line is missed (norm-check review 2, 12) | yellow | | | todo |
| recovery-edges | Interrupted-save recovery skips a branches symlink to a hidden folder, renames unrelated files that look like backups, and could follow a folder swapped for a symlink mid-recovery (crash-safe-save review, 2, 6, 7) | yellow | | | todo |
| copy-races | Copy for publishing: typing during a reload that Comprobar starts, typing during Arreglar, a short or unsynced decision-log append, and a check whose log entry cannot be written (copy-for-publishing review 2) | yellow | | | todo |
| cfg-guard-spaces | cfg-guard exits 0 without scanning when the checkout path holds spaces (quiet-gate-windows review, 7) | yellow | | | todo |
| publish-yaml-edges | Marking a part as published misreads a block scalar under status (status: >- with an indented stable) and drops a YAML anchor on x-vivarium-published; a store write race and a level changed outside while the dialog is open also wait (mark-published reviews) | yellow | | | todo |
| versions-git-hardening | Versions write into the space's own git; a third review still found edge cases for a repository someone else also drives: a .git subfolder swapped for a link mid-write, a failed index rename after the ref moved, sparse checkout flags, a squash merge awaiting commit, a refused recovery on a read-only folder, the author staging the very bytes queued, a branch switch between a save and the pause, and the pause counted from the last save rather than the last keystroke (versions review 3) | red | | | todo |
| comments-edges | Review comments: a proposal anchored to one of two identical paragraphs can follow the survivor when the other is deleted outside Vivarium; undo across a whole-paragraph proposal can detach a neighbour comment; an acceptance that only changes Markdown source has no undo step; a crash between the manuscript write and the decision journal can leave an applied proposal open; an unwritable log blocks restoring a version while an acceptance is pending (review-comments review 2) | yellow | | | todo |
| tools-edges | Tool server: a comments directory moved into a sibling work after the store opens it, and a proposal inside a long run of identical words can still re-anchor to the next occurrence before the editor first loads it (tool-server review 2); its whole journey failed once under three apps at a time and passed 3 of 3 alone | yellow | | | todo |
