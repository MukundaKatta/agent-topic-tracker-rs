# agent-topic-tracker

[![CI](https://github.com/MukundaKatta/agent-topic-tracker-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/MukundaKatta/agent-topic-tracker-rs/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/agent-topic-tracker.svg)](https://crates.io/crates/agent-topic-tracker)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Track which conversation topics have been covered.

`agent-topic-tracker` is a tiny, **dependency-free** Rust crate for keeping a
conversation on track. You register the topics that must be covered, mark them
off as they are addressed, and ask whether everything required has been covered
yet. It is useful for keeping an LLM agent (or a human) on script during:

- structured interviews
- requirement / discovery sessions
- onboarding and intake flows
- any process that must work through a fixed checklist

## Features

- Required and optional topics — only required ones gate completion.
- Idempotent registration and chainable builder-style calls.
- Coverage progress as a `0.0..=1.0` fraction.
- Cover counts (how many times each topic came up).
- Uncover / reset / clear for corrections and reuse.
- No dependencies, no `unsafe`.

## Installation

Add it to your `Cargo.toml`:

```toml
[dependencies]
agent-topic-tracker = "0.1"
```

Or with cargo:

```sh
cargo add agent-topic-tracker
```

## Usage

```rust
use agent_topic_tracker::TopicTracker;

let mut tracker = TopicTracker::new();

// Register what the conversation must cover.
tracker
    .require("name")
    .require("email")
    .require("role")
    .optional("hobbies");

// Mark topics off as they come up.
tracker.cover("name");
tracker.cover("email");

// Not done yet — "role" is still required.
assert!(!tracker.all_covered());
assert_eq!(tracker.missing(), vec!["role"]);

// Optional topics never block completion.
tracker.cover("hobbies");
assert!(!tracker.all_covered());

tracker.cover("role");
assert!(tracker.all_covered());
assert_eq!(tracker.progress(), 1.0);
```

Register several required topics at once:

```rust
use agent_topic_tracker::TopicTracker;

let mut tracker = TopicTracker::new();
tracker.require_all(["budget", "timeline", "stakeholders"]);
assert_eq!(tracker.required_count(), 3);
```

Handle a correction by uncovering, then recover later:

```rust
use agent_topic_tracker::TopicTracker;

let mut tracker = TopicTracker::new();
tracker.require("budget");
tracker.cover("budget");
assert!(tracker.all_covered());

tracker.uncover("budget"); // user retracted the answer
assert!(!tracker.all_covered());

tracker.cover("budget");
assert!(tracker.all_covered());
assert_eq!(tracker.cover_count("budget"), 2); // count is preserved
```

## API overview

| Method | Description |
| --- | --- |
| `new()` | Create an empty tracker. |
| `require(name)` | Register a required topic (chainable). |
| `require_all(names)` | Register many required topics at once (chainable). |
| `optional(name)` | Register an optional topic (chainable). |
| `cover(name)` | Mark a topic covered; auto-registers unknown topics as optional. |
| `uncover(name) -> bool` | Clear coverage (keeps cover count); `true` if it existed. |
| `reset()` | Clear coverage and counts for all topics, keeping the topics. |
| `clear()` | Remove all topics. |
| `is_covered(name) -> bool` | Whether a topic is currently covered. |
| `contains(name) -> bool` | Whether a topic is registered. |
| `get(name) -> Option<&Topic>` | Borrow a single topic. |
| `cover_count(name) -> u32` | How many times a topic was covered. |
| `all_covered() -> bool` | Whether every required topic is covered. |
| `missing() -> Vec<&str>` | Required topics not yet covered. |
| `covered_names() -> Vec<&str>` | All covered topic names. |
| `topics()` | Iterator over every registered topic. |
| `required_count()` / `covered_count()` / `total_count()` | Counts. |
| `is_empty() -> bool` | Whether no topics are registered. |
| `progress() -> f64` | Fraction of required topics covered (`0.0..=1.0`). |

> Note: methods returning `Vec<&str>` (`missing`, `covered_names`) are backed by
> a `HashMap`, so their order is unspecified — sort the result if you need a
> stable order.

## Development

```sh
cargo build
cargo test          # unit + integration + doc tests
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## License

Licensed under the [MIT License](LICENSE).
