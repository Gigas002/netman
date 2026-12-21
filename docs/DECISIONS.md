# Decisions

Why netman is the way it is. One entry per decision: dependencies above all
(ARCHITECTURE.md §10.2), but also layouts, formats and trade-offs a newcomer would
question. Newest last. When a decision is reversed, add a new entry and point the old one
to it; don't delete history.

Format:

```markdown
## <YYYY-MM-DD> <short title>

**Decision**: <what>. **Why**: <the reason, the constraint>. **Alternatives**: <what else
was considered, and why not>. **Cost**: <weight, binary size, lock-in>, if any.
```

---

## 2026-12-05 The target architecture, from the rust template

### Layers and crate rules

**Decision** (the user, through the QA selector): netman follows the rust template's
layers (ARCHITECTURE.md §1.1): `libnetman` holds the domain and the use cases together
(one frontend shares them, so a separate use-case crate would add nothing yet); the look
is the design system `netman-tui-ui`. The crate rules are [CRATES.md](../crates/README.md), checked
by the template's `scripts/check_crates.py`; the crates stay at the repository root and
keep their names. **Why**: the frontends only read input and draw, so behaviour is the
same everywhere and tested without a UI; the compiler enforces the boundaries.
**Alternatives**: moving every crate into `crates/` (path churn for CI and packaging), a
use-case crate in every repository (busywork for one frontend). **Cost**: the refactor in
ARCHITECTURE.md §0.

### UI: design system, screens as state + view model + view

**Decision** (the user): the UI's look lives in its own design system crate (tokens, atoms,
molecules; plain values, no domain), and each screen is state, a pure view model and a pure
view; widgets are props and render (ARCHITECTURE.md §4.1). **Why**: what a screen says is
tested without a terminal, its layout from a view model built by hand; the look is set in
one place. **Alternatives**: a design-system module inside the frontend (nothing stops
domain types leaking in), draw functions reading state directly (every test through the
screen).

### Fakes at ports, no mock library

**Decision**: what tests can't use for real (time, input, a terminal, a service) sits behind
a port with a hand-written fake (ARCHITECTURE.md §7.7). **Why**: mocks pin how code works
inside and break on every refactor; fakes are asserted on results.

### Questions through the QA selector, up front

**Decision** (the user): agents ask every open question before a job, in the question
selector, each option with its pros and cons, the recommended one first (AGENTS.md rule
9); a point enters the docs only once agreed there (rule 12). **Why**: the user decides
what matters once, with the trade-offs in view, instead of finding a guess in the code.

### Dependabot: one grouped pull request

**Decision** (the user): dependabot groups every Cargo update, majors included, into one
weekly pull request, and every GitHub Actions update into another. **Why**: one pull
request a week to review, and the lockfile moves as a whole. **Alternatives**: majors in
pull requests of their own (more pull requests). **Cost**: a major that breaks the build
holds the whole group until it's fixed in that pull request.

## 2026-12-06

### netman-tui-ui's atoms are lines

**Decision**: netman's views draw lines of text inside centred dialogs, so the design
system's atoms build `ratatui` lines (a label, a key hint, a text field) and its molecules
(the dialog, the help, a menu) draw them. **Why**: it is how every dialog is made today;
the 1600 golden frames stayed identical through the move. **Alternatives**: a widget per
atom, laid out in rows (pavuc's cards need that; netman's dialogs don't). **Cost**: a
dialog lays out its own lines.

### The Network port returns boxed futures

**Decision**: `libnetman::Network`'s methods return `Pin<Box<dyn Future + Send>>`
(`network::Call`), and the app holds `Option<Box<dyn Network>>`. **Why**: a trait with
`async fn` can't be a trait object, and a generic `App<N>` would spread a type parameter
through every screen for one implementation and one fake. **Alternatives**: `async fn` in
the trait with generics; the `async-trait` crate (a dependency for what one type alias
does). **Cost**: one allocation per call, next to a D-Bus round trip.

### The loop wakes on one Events port; actions take the network

**Decision**: `ui::run` waits on `ui::events::Events`, which yields one `Wake` (a tick, a
state change, the scan timer, a key, a paste, a failure); the real one is a `tokio::select!`
over the timers and the input thread (`app::events`). The screen holds no client: its
actions take `Option<&dyn Network>`. **Why**: the loop and every action are tested with
`ScriptedEvents` and `FakeNetwork`, no terminal or bus; the screen stays state.
**Alternatives**: one port per source (the loop would re-implement the select for tests);
the screen returning requests for the loop to run (pavuc, abar), a rewrite of every
action's error handling for no change on screen. **Cost**: an action's code reads the
network it is handed rather than its own.

## 2026-12-18 Signals instead of polling

### Debounced snapshot refreshes over `zbus` namespace match rules

**Decision**: `NmClient::watch_changes` subscribes with fixed D-Bus `path_namespace` match
rules (`/org/freedesktop/NetworkManager`, `org.freedesktop.DBus` `NameOwnerChanged` for
NetworkManager, and under `mobile` `/org/freedesktop/ModemManager1`), classifies signals in
a pure filter that drops noisy properties netman never displays (`AccessPoint.LastSeen`,
`Device.Wireless.Bitrate`, `Device.Statistics`, routing tables), and forwards
`NetworkEvent::{ActiveStateChanged, Changed}` to `netman`. `TerminalEvents` coalesces bursts
in a 150 ms fixed window (`ActiveStateChanged` beats `Changed` so in-flight status clears
only on active-connection transitions), runs the existing snapshot `refresh()`, and keeps
`tick_rate` (default raised from 1000 ms to 30000 ms, user choice via QA selector) as a
fallback safety net whose first tick starts one interval after launch. **Why**: removes
nearly all idle D-Bus traffic and wake-ups without maintaining an incremental D-Bus object
cache that can drift from NetworkManager, needs no per-object proxy lifecycle management
and no new crates, and bounds update latency even in dense Wi-Fi environments.
**Alternatives**: per-object caching `zbus` proxies (leaks match rules on churn, duplicates
state and can drift from NM), sliding-window debounce (can starve updates during continuous
AP RSSI chatter), removing fallback polling entirely (no self-healing if a signal is missed).
**Cost**: a single burst triggers one full `connections()` snapshot (~7 ms); fluctuating AP
signal strength still triggers occasional debounced refreshes.

## 2026-12-21 Quick gate per commit, all gates before a push

**Decision**: every commit passes `scripts/gates.sh quick` (formatting, clippy and tests at
the default level); the full `scripts/gates.sh` runs once, before a push and before an
agent reports a job done (AGENTS.md rule 1, ARCHITECTURE.md §11). **Why**: the full run
builds clippy and the tests three times, too slow for small commits; the quick gate still
keeps each commit building and passing its tests, so commits can be cherry-picked and
bisected. **Alternatives**: the full gates on every commit (slow, and it pushes towards
bigger commits); only `cargo check` and fmt per commit (a commit with a failing test can
land). **Cost**: a failure at another feature level, in the docs or in `cargo deny` shows
up at the end of a job instead of at the commit that caused it.

## 2026-12-21 `cargo update` at the start of every job

**Decision**: every job starts with `cargo update`; a changed `Cargo.lock` passes the quick
gate and is committed on its own, `chore: bump deps`, before any other change (AGENTS.md
rule 7, WORKFLOW.md phase 0). **Why**: the work is built and tested against current
dependencies, and the bump can be cherry-picked or reverted apart from the work.
**Alternatives**: updating once before a push (the work was tested against stale
dependencies; a break shows up late); folding the lock into the first change (unrelated
churn in that commit). **Cost**: one more commit in most jobs.

## 2026-12-21 Manual upgrades weighed, never silent

**Decision**: after `cargo update`, agents check what it could not apply (new majors) and
new APIs of updated crates; each that would improve the project goes to the user in the QA
selector with its pros, cons and price, and is done only if picked (AGENTS.md rule 7,
WORKFLOW.md phase 0). **Why**: a major upgrade can remove code or speed things up, but it
can also break an interface or raise the MSRV; the user decides with the trade-off in
front of them. **Alternatives**: waiting for dependabot's weekly pull request (no
assessment of what the upgrade buys); upgrading majors without asking (surprise breakage).
**Cost**: one more question in jobs where an upgrade is worth it.

## 2026-12-21 Smallest commits, one changelog commit per job

**Decision**: each commit is the smallest change that stands on its own (builds, passes the
quick gate, carries its tests and the docs it makes true); CHANGELOG lines are written
together in one `docs: update changelog` commit before a push (AGENTS.md rule 2,
WORKFLOW.md § Commits). **Why**: small commits can be cherry-picked onto other branches and
reverted alone; a CHANGELOG line in each commit makes nearly every cherry-pick conflict on
`CHANGELOG.md`. **Alternatives**: the changelog line in each commit (complete commits, but
conflicting cherry-picks); tests, code and docs in separate commits (a fix could be picked
without its regression test, and a test-only commit fails on its own). **Cost**: a
cherry-picked change needs its changelog line picked or written by hand.

## 2026-12-21 The user picks the branch

**Decision**: agents always ask, in the QA selector, which branch a change goes into (a new
branch, the current one, or another), even when nothing else is open (AGENTS.md rule 9).
**Why**: where a change lands (a pull request, a release branch, straight onto the default
branch) is the user's decision, and a wrong guess means moving commits around.
**Alternatives**: always a new `feat/`/`fix/` branch (wrong when the user works on one
branch, or wants the change on an existing one). **Cost**: one question in every job.

## 2026-12-21 Skills in `.agents/skills`, linked for Claude Code

**Decision**: the skills live in `.agents/skills/`, which Codex and Antigravity read; the
symbolic link `.claude/skills` points there for Claude Code, which reads only
`.claude/skills/`. **Why**: one copy of each skill for every agent; the vendor-neutral path
is read by two of the three without help. **Alternatives**: a copy per agent (they drift
apart); `.claude/skills` as the real directory and `.agents/skills` as the link (the same,
with the link on the side of the agents that read the shared path). **Cost**: a Windows
clone without symbolic links enabled (`core.symlinks`) gets a text file instead of the
link, and Claude Code finds no skills there.

## 2026-12-21 One `AGENTS.md` for every coding agent

**Decision**: `AGENTS.md` holds the instructions for every agent, with a table of what
each one reads, where its skills are and which tool is its QA selector (Claude Code
`AskUserQuestion`, Codex `request_user_input`, Antigravity `ask_question`), and how to
ask without one. `CLAUDE.md` only imports it (`@AGENTS.md`), because Claude Code reads
`AGENTS.md` itself only when there is no `CLAUDE.md`. **Why**: Codex, Antigravity and most
other agents read `AGENTS.md`; one file means no two agents follow different rules
(AGENTS.md rule 12). Procedures stay in `docs/agents/` and the skills, so `AGENTS.md`
stays short, well under Codex's 32 KiB and Antigravity's 24 KB per-file limits.
**Alternatives**: a file per agent (`CLAUDE.md`, `GEMINI.md`, ...) with copied rules
(they drift apart); a symbolic link `CLAUDE.md` → `AGENTS.md` (no place for lines only
Claude Code needs, and Claude Code's editing tools refuse to write through it).

## 2026-12-21 Crates in `crates/`

**Decision**: the crates sit in `crates/`, each in the folder of its name, as in the
template; they were at the repository root. **Why**: the user asked for it: the root keeps
the workspace, docs and scripts apart from the crates, and the layout matches the
template's other projects. **Alternatives**: the crates at the root (the old layout).

## 2026-12-21 `libnetman` is `netman-core`

**Decision**: the domain crate is `netman-core` (folder `crates/netman-core`, Rust path
`netman_core`), the template's name for it, instead of `libnetman`. **Why**: the user
chose the template's names for this project. crates.io keeps `libnetman` at its last
version; `netman-core` is a new name there. **Alternatives**: keep `libnetman` (no rename
for dependents, but unlike the template).

## 2026-12-21 crates.io publishing off for now

**Decision**: `deploy.yml`'s crates.io job is commented out; a tag makes the GitHub
release only. **Why**: the user stopped crates.io publishing until they decide what
happens there to the renamed crates. **Alternatives**: keep publishing (it would publish
the new names before that decision).

## 2026-12-21 The crate rules in `crates/README.md`

**Decision**: the crate rules (the graph, what each crate may depend on, who owns what)
moved from `docs/CRATES.md` to `crates/README.md`, where the template keeps them.
**Why**: the user asked for a README at the `crates/` level, as in the way* projects; the
rules are what that README says, so one file holds them. **Alternatives**: keep
`docs/CRATES.md` and add a short `crates/README.md` pointing to it (two files to keep in
step).

## 2026-12-22 Requirements name the major only

**Decision** (the user): dependency requirements in the `Cargo.toml` files name the major
only: `"1.2.3"` and `"1.2"` become `"1"`; before 1.0 the minor (`"0.32"`); `0.0.z`
requirements and those with an operator (`=`, `~`, ranges) are unchanged. **Why**: the
user's choice: an update within a major changes only `Cargo.lock`, which keeps the exact
versions; the manifests change for a new major. **Alternatives**: full `x.y.z`
requirements (every update edits the manifests). **Cost**: the manifests no longer state
the lowest version the code works with; a minimal-versions resolution could pick a release
without an API the code uses.
