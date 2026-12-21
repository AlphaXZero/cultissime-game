# Cultissime: mini analysis

*14 December 2026. Short version, to be completed. "To confirm" marks a choice that is not decided yet.*

## 1. The idea

A real-time multiplayer quiz on the web, in the spirit of PopSauce: you join a room, everyone sees the same question, and you answer as fast as possible. You can play without an account.

## 2. Technical choices

| Part | Choice | Reason |
|---|---|---|
| Backend | **Rust + Axum** | built-in WebSocket, well suited to real time |
| Real time | **Tokio** | one task per room, which handles players, timer and scores |
| Database | **PostgreSQL** (via Docker) | related data |
| Database access | **SeaORM** | an ORM, because there are many relations between tables; raw SQL stays possible for complex queries |
| Front end | **Vue 3 + TypeScript** (Vite) | single-file components, simple reactivity, good TypeScript support, already practised |

No Redis: with a single server, the game state fits in memory.

## 3. Scope

**Version 1**
- create a public or private room (with a code) and join it
- play a full game, as a guest or with an account
- two scoring modes: by time, or validation by the host at the end of the game
- manage your room: kick a player, close it
- create an account, log in, see your history and statistics
- submit a question pack, approved or rejected by an administrator

**Bonus, only once version 1 is finished**
- votes on questions, elimination and team modes, simulated subscription, cosmetics, AI help

## 4. Main data

| Table | Content |
|---|---|
| `member` | nickname, email, hashed password, role (member or admin) |
| `pack` | title, author, official or not, status (pending, approved, rejected) |
| `question` | pack, text, optional image or sound |
| `accepted_answer` | question, text ("France", "la France"…) |
| `game` | pack, scoring mode, start and end date |
| `participation` | game, nickname, member (empty for a guest), score, rank |
| `player_answer` | participation, question, typed text, answer time, correct or not (one row per attempt) |

- `player_answer` was missing from the old analysis. It is required for host validation and for statistics.
- The **room** is not in the database: it lives in memory and disappears when closed. The `game` stays, and so does the history.

## 5. How a game runs

1. The host starts the game.
2. The server sends the question to everyone and starts the timer.
3. Players, host included, send their answers. **Several attempts are allowed** while time is not up. **The server records the time of receipt**; the browser's time is never used.
4. The question ends when time is up. In timed scoring, it also ends as soon as everyone has found the answer. A late answer is rejected.
5. Depending on the scoring mode:
   - **by time**: the server compares with the accepted answers (ignoring case and accents), then shows the leaderboard;
   - **host validation**: each player's last attempt is kept, and the host accepts or rejects it at the end. Since the host also plays, nicknames are hidden during validation (to confirm).
6. Repeat until the last question or the target score, then the final leaderboard is saved.

**Basic WebSocket messages**
- Client to server: `join`, `start`, `answer`, `validate_answer`, `kick`
- Server to client: `room_state`, `question`, `question_end`, `leaderboard`, `to_validate`, `game_end`

## 6. Steps

No dates: move to the next step when the previous one is understood and works.

1. **Learning**: the Rust basics (`learning/plan.md`), then everything the project will use, in practice projects outside it (`learning/roadmap.md`): OOP design, serde, threads, async with Tokio, Axum and WebSocket, SeaORM, accounts, the Vue client, CI
2. **Quiz engine in the terminal**: questions, attempts, score, with tests; no web, no database
3. **One Tokio task per room**: it owns the room state, receives the players' messages through a channel and runs the timer
4. **Real-time prototype**: Axum and WebSocket, two browsers, one room, one question
5. **Database**: SeaORM, packs and questions
6. **Full game**: rooms, host management, both scoring modes, Vue interface
7. **Accounts**, history and statistics
8. **Submitted packs** and moderation

The step 2 engine is reused afterwards: it is not a throwaway exercise.

## 7. Risks

- **Async and real time** are the hardest parts in Rust. They are learned first on a practice chat server (`learning/roadmap.md`, phases 5 to 7), not in the project.
- **Fairness**: a player with a slow connection is at a disadvantage. Accepted limit for version 1, to be measured on the prototype.
- **Disconnections**: a player must be able to come back into the game. If the host leaves, another player takes over the role.

## 8. To decide later

- How many points for players who answer correctly, but not first?
