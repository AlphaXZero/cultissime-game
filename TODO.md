# TODO

Task list for the whole Cultissime project. Learning tasks live in `learning/plan.md`.
Sections follow the steps of `docs/analysis.md`. Tick a task only when it works and is committed.

## 0. Before the first line of project code

- [ ] **Project devlog first**: create `docs/DEVLOG.md` (English) with, at the top, the commit conventions:
  - Conventional Commits: `type(scope): description`, imperative, lowercase, no final period, about 50 characters
  - types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`; scopes: `engine`, `server`, `client`, `db`
  - one entry per meaningful change or decision: date, what, why
- [x] Write `README.md`: what the project is and what I am doing
- [ ] Repository layout: `server/` (Cargo) and `client/` (React). No Cargo workspace at the repository root: it would capture the projects in `learning/exercises/`
- [ ] Decide the scoring for players who answer correctly but not first
- [ ] Confirm that nicknames are hidden during host validation
- [ ] Create the GitHub repository `cultissime-game` and push (only with my agreement)

## 2. Quiz engine in the terminal

- [ ] Create the engine as a library crate, with no web and no database, so the server can reuse it
- [ ] Model the data: question, accepted answers, player, attempt, scoring mode (by time, host validation)
- [ ] Normalize answers: ignore case, accents and extra spaces, with tests
- [ ] Several attempts per question until time is up; keep the last attempt for host validation
- [ ] Compute scores and the leaderboard, with tests
- [ ] Load a question pack from a JSON file
- [ ] Play a full game in the terminal
- [ ] Explain in `README.md` how to run the engine

## 3. Async with Tokio

- [ ] Small experiments: tasks, channels, timers
- [ ] One task per room that owns its state, fed by a channel

## 4. Real-time prototype

- [ ] Axum server with a WebSocket endpoint
- [ ] Define the messages as JSON, one type per message (`join`, `answer`, `question`…)
- [ ] The server timestamps every answer on receipt
- [ ] Minimal React + TypeScript page (Vite)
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
- [ ] Full React interface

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
- [ ] Limit players per room and the number of rooms
- [ ] Make private room codes hard to guess
- [ ] Logs with `tracing` from the start, to debug the real-time part
- [ ] CI that runs `cargo fmt --check`, `cargo clippy` and `cargo test` on every push
- [ ] Decide where to host the app once version 1 works

## Bonus, only after version 1

- [ ] Votes on questions
- [ ] Elimination and team modes
- [ ] Simulated subscription, cosmetics
- [ ] AI help
