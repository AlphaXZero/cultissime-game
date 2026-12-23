# TODO

Task list for the whole Cultissime project. Learning tasks live in `learning/plan.md`, then `learning/roadmap.md`.
Sections follow the steps of `docs/analysis.md`. Tick a task only when it works and is committed.

## 0. Before the first line of project code

- [x] **Conventions first**: Git, branches, Pull Requests, CI and code, in `CONTRIBUTING.md`
- [x] Pull Request template in `.github/pull_request_template.md`
- [x] Write `README.md`: what the project is and what it will be
- [x] Create the GitHub repository `cultissime-game`
- [x] Rename `master` to `main` and create `dev` locally
- [x] Link the GitHub repository and push `main` and `dev`
- [x] On GitHub: make `dev` the default branch
- [x] On GitHub: ruleset on `main` (Pull Request required, merge commits only, no deletion, no force push)
- [ ] On GitHub: require the CI checks on `main` once the CI exists
- [x] On GitHub: ruleset on `dev` (no deletion, no force push; direct pushes allowed)
- [x] On GitHub: turn on "Automatically delete head branches"
- [ ] Write the functional spec, `docs/SPEC.md`, with milestones M0, M1… (model: CasePrompt), once `learning/roadmap.md` is done
- [ ] In the spec, map the analysis steps, the milestones and the versions to each other
- [ ] Decide the scoring for players who answer correctly but not first
- [ ] Confirm that nicknames are hidden during host validation
- [ ] Repository layout: `server/` (Cargo) and `client/` (Vue). No Cargo workspace at the repository root: it would capture the projects in `learning/exercises/`
- [ ] CI on GitHub Actions with the first line of code, plus the Pull Request title check
- [ ] Create `CHANGELOG.md` with the first merge into `main`
- [ ] Move the tasks to GitHub Issues and a GitHub Project while writing the spec; Claude teaches me how (`learning/roadmap.md`, last section)
- [ ] Choose a licence (not needed for now)

## 2. Quiz engine in the terminal

- [ ] Create the engine as a library crate, with no web and no database, so the server can reuse it
- [ ] Model the data: question, accepted answers, player, attempt, scoring mode (by time, host validation)
- [ ] Normalize answers: ignore case, accents and extra spaces, with tests
- [ ] Several attempts per question until time is up; keep the last attempt for host validation
- [ ] Compute scores and the leaderboard, with tests
- [ ] Load a question pack from a JSON file
- [ ] Play a full game in the terminal
- [ ] Explain in `README.md` how to run the engine

## 3. One Tokio task per room

- [ ] One task per room that owns its state, fed by a channel

## 4. Real-time prototype

- [ ] Axum server with a WebSocket endpoint
- [ ] Define the messages as JSON, one type per message (`join`, `answer`, `question`…)
- [ ] The server timestamps every answer on receipt
- [ ] Minimal Vue + TypeScript page (Vite)
- [ ] Two browsers, one room, one question
- [ ] Measure the delay between two connections (fairness risk)

## 5. Database

- [ ] PostgreSQL with Docker Compose
- [ ] `.env` for secrets, never committed; commit a `.env.example` instead
- [ ] SeaORM migrations for the tables in `docs/analysis.md`
- [ ] Seed one official pack

## 6. Full game

- [ ] Public rooms, and private rooms with a code
- [ ] Host actions: start, kick, close
- [ ] Both scoring modes, including the host validation screen
- [ ] Reconnection; if the host leaves, another player takes over
- [ ] Save the game, participations and player answers at the end
- [ ] Full Vue interface

## 7. Accounts

- [ ] Sign up and log in, with hashed passwords
- [ ] Decide between sessions and tokens
- [ ] History and statistics

## 8. Packs and moderation

- [ ] Submit a pack
- [ ] Admin role: approve or reject a pack

## Suggestions from Claude (to discuss)

- [ ] Check every client message on the server: never trust the browser
- [ ] Limit attempts per second, so a player cannot flood answers
- [ ] Decide how a guest who loses the connection is recognized when they come back: they have no account (`docs/analysis.md`, section 7)
- [ ] Limit players per room and the number of rooms
- [ ] Make private room codes hard to guess
- [ ] Logs with `tracing` from the start, to debug the real-time part
- [ ] Decide where to host the app once version 1 works; CD is learned first on the practice chat server (`learning/roadmap.md`, phase 11)

## Portfolio, at the end

- [ ] Polish the README: screenshots, a GIF of a game, a demo link, how to run it

## Bonus, only after version 1

- [ ] Votes on questions
- [ ] Elimination and team modes
- [ ] Simulated subscription, cosmetics
- [ ] AI help
