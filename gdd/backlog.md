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
| versions | Group saves into versions and read or restore a branch's versions in the Versions tab (P5, E15); a change of goal write-next-part [#1] | yellow | | | todo |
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
| crash-safe-save | A save interrupted between moving a part aside and putting the new one in place never leaves the part missing: opening a work restores any .vivarium-old-* file to its name, and the race check refuses a missing part (review findings f4 and f24 of write-next-part) [#1] | yellow | | | todo |
| quiet-gate-windows | The whole gates open the debug app off screen and without taking focus, with WebKit's background throttling turned off in debug builds only, so running the checks never interrupts the author's own work [#1] | yellow | | | todo |
| parallel-journeys | Once the debug app opens off screen, the journeys and design gates run their test files three at a time instead of one, each app on its own WebDriver port and space copy, cutting a whole gates run from about 15 minutes to 5 [#1] | yellow | | | todo |
