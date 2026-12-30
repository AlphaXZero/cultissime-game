---
name: weekly-review
description: Weekly review of my progress (goal, small test), the teaching notes, the learner profile and CLAUDE.md, about 10 minutes. Use it about every 7 sessions, at the end of the plan's « Révision » session whatever the actual day, or at the first learning session after it if it was missed.
---

# Weekly review

"Me" is the learner. Follow every step, in order.

1. Read all of `learning/TEACHING.md`, my profile in `CLAUDE.md`, and the week's traces: « Piège » and « À revoir » in `learning/DEVLOG.md`, « Fait le », « L'objectif » and « Les petits tests » in `learning/plan.md`.
2. Look for what repeats across sessions: the same mistake on several days, an « À essayer » never applied or that did not work, a method that always works, an « À revoir » that lingers. When something has come back for three sessions, writing it down again is not enough: plan a different exercise on it for the next session.
3. Move lasting preferences to my profile, remove from `TEACHING.md` what has become a habit, merge duplicates. Keep my quoted words and the dates. Only edit `TEACHING.md`, my profile and `plan.md` (goal, dates, content of the next days): the devlog and the cheat sheet are read, not rewritten.
4. Reread all of `CLAUDE.md` and suggest what to remove, shorten or merge. Change nothing outside my profile without my agreement.
5. **Compare with the maths project**, which uses the same method. Read what changed since the last review (the date of the last `docs: review teaching notes` commit here):

   ```bash
   git -C ~/Bureau/Maths log -p --since="<date>" -- .claude CLAUDE.md TEACHING.md
   ```

   Suggest what would help in Rust too, and leave what only concerns maths. Read only: change nothing in that project.
6. **Say where I am against the goal**: steps reached, late or ahead, what the test scores show compared with the previous ones, and what that changes in the plan. If a date no longer fits, suggest another one.
7. Show me three or four findings, not a summary of each session. Ask me to settle any contradiction.
8. Commit it on its own (`docs: review teaching notes`).
