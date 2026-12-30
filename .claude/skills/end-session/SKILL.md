---
name: end-session
description: Closes a Rust learning session (devlog, cheat sheet, plan, study time, teaching notes, commit). Use it at the end of every learning session, as soon as the last exercise is reviewed or the learner says they are stopping, even partway through a day. Not for a conversation that is not a learning session.
---

# End of a learning session

"Me" is the learner. The formats of the devlog and the cheat sheet are in `CLAUDE.md`. Follow every step, in order: nothing said only in the chat survives.

1. Update `learning/DEVLOG.md` and `learning/CHEATSHEET.md`, and show me what you added.
2. Tick the day if its notions passed the check; fill in « Fait le »: actual date and duration (look at the start and end times, and leave out the breaks).
   Add the duration to « Temps d'étude » in `learning/plan.md`. Each time the total passes a multiple of 10 h, celebrate it and give me the total: it motivates me.
   Add each script I wrote today to `learning/script-times.md`: from the creation of its `Cargo.toml` (`stat -c %w`) to the last change of its `.rs` files, without the breaks. Leave out broken programs to repair.
   If I reached a step of « L'objectif » in `learning/plan.md`, fill in its date and tell me.
3. Write down everything still open: unanswered questions in « Questions en attente », unfinished work in « Fait le » or `TODO.md`, decisions in the file they belong to.
4. Judge your own teaching (what worked, what did not, what to try), then ask me for short feedback. Write both in `learning/TEACHING.md` and show me.
5. If the conversation covered more than its title says, rename it again.
6. Commit, after checking `git status`, then push `dev` if it only holds docs and notes.
