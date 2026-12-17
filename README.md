# Cultissime

A real-time multiplayer quiz for the web, in the spirit of PopSauce: join a room, everyone sees the same question at the same time, and the fastest correct answer wins. You can play as a guest or with an account.

> **Status: learning phase.** I am learning Rust from scratch before writing the game. No game code yet.

## What I am doing right now

I am learning Rust from the basics, about two hours a day, from December 2026 to January 2027:

- small scripts and [Rustlings](https://rustlings.rust-lang.org/) exercises
- a check for every notion before it counts as learned: explain it, predict what an unseen piece of code does, then write a variant alone
- a final test project: an expense tracker in the terminal

The plan and my notes (in French) are in [`learning/`](learning/):

- [`plan.md`](learning/plan.md): the day-by-day plan and the progress
- [`DEVLOG.md`](learning/DEVLOG.md): each notion in my own words, with the mistakes I really made
- [`CHEATSHEET.md`](learning/CHEATSHEET.md): commands and reminders

## What it will be

**Version 1**

- public rooms, and private rooms joined with a code
- full games as a guest or with an account
- two scoring modes: by speed, or answers validated by the host at the end
- several attempts per question while time is running
- room management: kick a player, close the room
- accounts with history and statistics
- question packs submitted by players and moderated by an admin

**Tech stack**

| Part | Choice |
|---|---|
| Backend | Rust, Axum, WebSocket |
| Real time | Tokio, one task per room |
| Database | PostgreSQL with SeaORM |
| Front end | React and TypeScript |

The full analysis (data, game flow, risks) is in [`docs/analysis.md`](docs/analysis.md).

## Roadmap

Each step starts once the previous one is understood and working.

1. [ ] **Rust basics** (in progress)
2. [ ] Quiz engine in the terminal, with tests
3. [ ] Async with Tokio
4. [ ] Real-time prototype: Axum and WebSocket
5. [ ] Database with SeaORM
6. [ ] Full game with the React interface
7. [ ] Accounts, history and statistics
8. [ ] Submitted packs and moderation

The detailed task list is in [`TODO.md`](TODO.md).

## AI usage

I use Claude (by Anthropic) as a tutor and an assistant. The rules it follows are written in [`CLAUDE.md`](CLAUDE.md).

**While learning**

- Claude explains the notions; I write every exercise myself.
- It never gives me the solution unless I ask; hints come one step at a time.
- A notion only counts as learned after I explain it, predict unseen code and redo a variant alone.

**On the game**

- **I write the core of the game myself**: quiz engine, rooms, timer, scoring.
- Claude reviews my code: it runs `cargo check`, `cargo clippy` and `cargo test`, points out the problems, and I fix them.
- When I ask, Claude writes the repetitive parts: configuration, CSS, some of the React interface, and tests for the game logic. It explains any Rust I have not seen yet.

**Around the code**

- Claude makes the Git commits, following the conventions. These commits carry a `Co-Authored-By: Claude` line.
- It keeps the documentation up to date: the plan, the task list, and my learning devlog, written from my own words.
- It wrote the first drafts of the analysis and the learning plan, from my answers and decisions.

The decisions are mine: the stack, the scope and the game rules.

## Repository layout

```
docs/       project documentation
learning/   Rust learning plan and notes (in French)
TODO.md     project task list
```

The game code will be added next to these folders when step 2 starts.
