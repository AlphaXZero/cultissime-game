# Contributing

How work is done in this repository. It is a solo project for now; Claude follows these rules too (see [`CLAUDE.md`](CLAUDE.md)).

## Branches

| Branch | Role | Rules |
|---|---|---|
| `main` | stable: finished milestones only | protected: no direct push, changes only through a Pull Request from `dev`, CI must pass |
| `dev` | integration, and the default branch on GitHub | direct pushes allowed for small fixes, docs and learning notes; code goes through Pull Requests; can never be deleted |
| `type/short-description` | one task | starts from `dev`, comes back to `dev` through a Pull Request, deleted after the merge |

- Every working branch starts from `dev` and is merged into `dev`, where it is tested. Only `dev` is merged into `main`.
- Branch names are in English, lowercase, words separated by hyphens, and use the commit types: `feat/answer-normalization`, `fix/timer-drift`, `docs/conventions`.
- No hotfix branch from `main` while nothing is deployed.
- `dev` is the default branch, so visitors see the latest notes and docs; `main` only moves at milestones.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): `type(scope): description`.

| Type | Use |
|---|---|
| `feat` | a new feature |
| `fix` | a bug fix |
| `docs` | documentation and learning notes only |
| `refactor` | code change that neither fixes a bug nor adds a feature |
| `test` | adding or fixing tests |
| `chore` | tooling, configuration, dependencies |

- **Scope**: the part of the project touched, in parentheses. Required for code: `engine`, `server`, `client`, `db`, `ci`. Optional for docs.
- **Description**: English, no accents, imperative verb, lowercase, no final period, about 50 characters.
- **Body** (optional): explains why, not what.
- Every commit on `dev` and `main` builds and passes the tests. Working branches may hold work-in-progress commits: they are squashed at the merge.
- Commits written by Claude end with a `Co-Authored-By: Claude` line.

```
feat(engine): normalize accents in answers
fix(server): reject answers after the timer ends
docs: add day 5 notes
```

## Pull Requests

- **Into `dev`**: squash merge. The whole Pull Request becomes one commit, and its title becomes the commit message, so the title follows Conventional Commits (checked by CI).
- The description follows [`.github/pull_request_template.md`](.github/pull_request_template.md).
- Claude reviews every Pull Request before the merge. Only the owner merges; Claude never does.
- **From `dev` into `main`**: a merge commit, not a squash, at the end of each milestone (M0, M1…), so the history of `main` shows the milestones. `CHANGELOG.md` is updated in the same Pull Request.

## Versions

- No tag before the first milestone: there is no software to version yet.
- Then [Semantic Versioning](https://semver.org/): one minor version per milestone (`v0.1.0`, `v0.2.0`…), and `v1.0.0` when version 1 is complete.
- `CHANGELOG.md` lists, for each version, the titles of the Pull Requests merged since the previous one.

## CI

Set up with the first line of project code, on GitHub Actions.

- Runs on every Pull Request into `dev` or `main`, and on every push to `dev`.
- Rust: `cargo fmt --check`, `cargo clippy -- -D warnings` (no warning allowed), `cargo test`.
- Client, once it exists: lint, type check, tests, build.
- Pull Request titles follow Conventional Commits.

## Code

- Formatting and style are left to the tools: `rustfmt` and `clippy` for Rust, Prettier and ESLint for the client. Don't fight the formatter.
- Everything in the code is in English: identifiers, comments, tests, error messages.
- No comment that explains what the code does: clear names and short functions do that job. A comment is only for a reason the code cannot show (a non-obvious why, a workaround, a link to a source).
- Game logic always comes with tests.

## Secrets

- Never committed. Local secrets live in `.env`, which Git ignores; `.env.example` is committed instead, with fake values.

## Tasks

- [`TODO.md`](TODO.md) for now. GitHub Issues and a GitHub Project once the code starts; a Pull Request then closes its issue with `Closes #12`.

## Learning folder

- `learning/` holds my Rust learning notes, in French. The exercises in `learning/exercises/` are not tracked.
