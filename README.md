# agent-topic-tracker

A tiny, dependency-free Rust library for tracking which conversation topics
have been covered. Register the topics you need to address, mark them off as
they come up, and check progress at any point — useful for ensuring structured
interviews, requirement gathering, or onboarding flows cover all required
ground before they conclude.

## Features

- **Required and optional topics** — `require()` marks a topic as mandatory,
  `optional()` registers one that does not block completion.
- **Coverage tracking** — `cover()` marks a topic as addressed (auto-registering
  it if it was not declared up front) and counts how many times it was covered.
- **Corrections** — `uncover()` un-marks a topic, e.g. when a user revises an
  earlier answer.
- **Completion and progress** — `all_covered()` reports whether every required
  topic is done; `progress()` returns the covered fraction of required topics
  as an `f64` in `[0.0, 1.0]`.
- **Introspection** — `missing()`, `covered_names()`, `required_count()`,
  `covered_count()`, and `total_count()` expose the current state.
- **Reset** — `reset()` clears coverage to reuse a tracker for a new session.
- **Zero dependencies** — built entirely on the standard library.

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
agent-topic-tracker = { git = "https://github.com/MukundaKatta/agent-topic-tracker-rs" }
```

## Usage

```rust
use agent_topic_tracker::TopicTracker;

let mut t = TopicTracker::new();

// Declare the topics an interview must cover.
t.require("name").require("email").require("role");

// Mark them off as the conversation addresses them.
t.cover("name");
t.cover("email");

assert!(!t.all_covered());
assert_eq!(t.missing(), vec!["role"]);
assert!((t.progress() - 2.0 / 3.0).abs() < 1e-9);

t.cover("role");
assert!(t.all_covered());
```

Optional topics never block completion:

```rust
use agent_topic_tracker::TopicTracker;

let mut t = TopicTracker::new();
t.require("budget").optional("favorite_color");
t.cover("budget");
assert!(t.all_covered()); // favorite_color is optional
```

## API overview

| Method | Description |
| --- | --- |
| `new()` | Create an empty tracker. |
| `require(name)` | Register a required topic (chainable). |
| `optional(name)` | Register an optional topic (chainable). |
| `cover(name)` | Mark a topic covered, auto-registering it if unknown. |
| `uncover(name)` | Un-mark a previously covered topic. |
| `is_covered(name)` | Whether a topic has been covered. |
| `all_covered()` | Whether every required topic is covered. |
| `missing()` | Required topics not yet covered. |
| `covered_names()` | Names of all covered topics. |
| `required_count()` / `covered_count()` / `total_count()` | Counts. |
| `progress()` | Covered fraction of required topics, `0.0`–`1.0`. |
| `reset()` | Clear all coverage and cover counts. |

## Building and testing

```sh
cargo build
cargo test
```

The library ships with an extensive unit-test suite in `src/lib.rs` covering
requirement tracking, optional topics, progress calculation, and resets.

## Tech stack

- **Language:** Rust (edition 2021)
- **Dependencies:** none (standard library only)

## License

Licensed under the [MIT License](Cargo.toml).
