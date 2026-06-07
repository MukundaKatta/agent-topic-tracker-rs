/*!
`agent-topic-tracker` — track which conversation topics have been covered.

Register the topics a conversation must cover and mark them off as they are
addressed. This is handy for keeping an LLM agent (or a human) on track during
structured interviews, requirement gathering, onboarding flows, or any process
that must cover a fixed checklist of subjects.

The crate has **no dependencies** and a tiny, allocation-light API built around
a single [`TopicTracker`] type.

# Quick start

```rust
use agent_topic_tracker::TopicTracker;

let mut t = TopicTracker::new();
t.require("name").require("email").require("role");

t.cover("name");
t.cover("email");
assert!(!t.all_covered());
assert_eq!(t.missing(), vec!["role"]);

t.cover("role");
assert!(t.all_covered());
assert_eq!(t.progress(), 1.0);
```

# Required vs. optional topics

Only [`require`](TopicTracker::require)d topics count toward
[`all_covered`](TopicTracker::all_covered), [`missing`](TopicTracker::missing)
and [`progress`](TopicTracker::progress). [`optional`](TopicTracker::optional)
topics can still be tracked and reported but never block completion.

```rust
use agent_topic_tracker::TopicTracker;

let mut t = TopicTracker::new();
t.require("budget").optional("timeline");
t.cover("budget");
assert!(t.all_covered()); // "timeline" is optional, so it does not block
```
*/

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

use std::collections::HashMap;

/// A single tracked topic and its coverage state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    /// The topic name (its unique key).
    pub name: String,
    /// Whether the topic has been covered at least once and not since uncovered.
    pub covered: bool,
    /// Whether the topic must be covered for the conversation to be complete.
    pub required: bool,
    /// How many times [`TopicTracker::cover`] has been called for this topic
    /// since creation or the last [`TopicTracker::reset`].
    pub cover_count: u32,
}

/// Tracks required and optional conversation topics and their coverage.
///
/// See the [crate-level docs](crate) for an overview and examples.
#[derive(Debug, Clone, Default)]
pub struct TopicTracker {
    topics: HashMap<String, Topic>,
}

impl TopicTracker {
    /// Create an empty tracker with no topics registered.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a required topic.
    ///
    /// Registration is idempotent: re-registering an existing topic leaves its
    /// coverage state untouched and does **not** change its required flag.
    /// Returns `&mut Self` so calls can be chained.
    pub fn require(&mut self, name: impl Into<String>) -> &mut Self {
        let name = name.into();
        self.topics.entry(name.clone()).or_insert(Topic {
            name,
            covered: false,
            required: true,
            cover_count: 0,
        });
        self
    }

    /// Register several required topics at once.
    ///
    /// ```
    /// use agent_topic_tracker::TopicTracker;
    /// let mut t = TopicTracker::new();
    /// t.require_all(["name", "email", "role"]);
    /// assert_eq!(t.required_count(), 3);
    /// ```
    pub fn require_all<I, S>(&mut self, names: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for name in names {
            self.require(name);
        }
        self
    }

    /// Register an optional topic.
    ///
    /// Optional topics are tracked but never count toward completion.
    /// Registration is idempotent and chainable.
    pub fn optional(&mut self, name: impl Into<String>) -> &mut Self {
        let name = name.into();
        self.topics.entry(name.clone()).or_insert(Topic {
            name,
            covered: false,
            required: false,
            cover_count: 0,
        });
        self
    }

    /// Mark a topic as covered, incrementing its cover count.
    ///
    /// If the topic was not previously registered it is auto-registered as an
    /// *optional* topic, so spontaneously-covered subjects are still recorded
    /// without affecting [`all_covered`](Self::all_covered).
    pub fn cover(&mut self, name: &str) {
        let entry = self.topics.entry(name.to_string()).or_insert(Topic {
            name: name.to_string(),
            covered: false,
            required: false,
            cover_count: 0,
        });
        entry.covered = true;
        entry.cover_count += 1;
    }

    /// Unmark a topic (e.g. the user corrected themselves).
    ///
    /// This clears the `covered` flag but preserves the cover count. Returns
    /// `true` if the topic existed.
    pub fn uncover(&mut self, name: &str) -> bool {
        match self.topics.get_mut(name) {
            Some(t) => {
                t.covered = false;
                true
            }
            None => false,
        }
    }

    /// Whether the given topic is currently covered.
    ///
    /// Returns `false` for unknown topics.
    pub fn is_covered(&self, name: &str) -> bool {
        self.topics.get(name).is_some_and(|t| t.covered)
    }

    /// Whether the given topic is registered (regardless of coverage).
    pub fn contains(&self, name: &str) -> bool {
        self.topics.contains_key(name)
    }

    /// Borrow a single [`Topic`] by name, if registered.
    pub fn get(&self, name: &str) -> Option<&Topic> {
        self.topics.get(name)
    }

    /// How many times the given topic has been covered.
    ///
    /// Returns `0` for unknown topics.
    pub fn cover_count(&self, name: &str) -> u32 {
        self.topics.get(name).map_or(0, |t| t.cover_count)
    }

    /// Whether all *required* topics are covered.
    ///
    /// Returns `true` when there are no required topics.
    pub fn all_covered(&self) -> bool {
        self.topics
            .values()
            .filter(|t| t.required)
            .all(|t| t.covered)
    }

    /// Names of required topics that are not yet covered.
    ///
    /// The order is unspecified (backed by a `HashMap`); sort the result if a
    /// stable order is needed.
    pub fn missing(&self) -> Vec<&str> {
        self.topics
            .values()
            .filter(|t| t.required && !t.covered)
            .map(|t| t.name.as_str())
            .collect()
    }

    /// Names of all covered topics (required and optional).
    pub fn covered_names(&self) -> Vec<&str> {
        self.topics
            .values()
            .filter(|t| t.covered)
            .map(|t| t.name.as_str())
            .collect()
    }

    /// Iterate over every registered topic.
    pub fn topics(&self) -> impl Iterator<Item = &Topic> {
        self.topics.values()
    }

    /// Number of required topics.
    pub fn required_count(&self) -> usize {
        self.topics.values().filter(|t| t.required).count()
    }

    /// Number of covered topics (required and optional).
    pub fn covered_count(&self) -> usize {
        self.topics.values().filter(|t| t.covered).count()
    }

    /// Total number of registered topics.
    pub fn total_count(&self) -> usize {
        self.topics.len()
    }

    /// Whether no topics are registered.
    pub fn is_empty(&self) -> bool {
        self.topics.is_empty()
    }

    /// Fraction of required topics covered, in `0.0..=1.0`.
    ///
    /// Returns `1.0` when there are no required topics.
    pub fn progress(&self) -> f64 {
        let req = self.required_count();
        if req == 0 {
            return 1.0;
        }
        let done = self
            .topics
            .values()
            .filter(|t| t.required && t.covered)
            .count();
        done as f64 / req as f64
    }

    /// Clear coverage for every topic without removing the topics themselves.
    ///
    /// Both the `covered` flag and `cover_count` are reset.
    pub fn reset(&mut self) {
        for t in self.topics.values_mut() {
            t.covered = false;
            t.cover_count = 0;
        }
    }

    /// Remove all topics, leaving an empty tracker.
    pub fn clear(&mut self) {
        self.topics.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_and_cover() {
        let mut t = TopicTracker::new();
        t.require("name");
        t.cover("name");
        assert!(t.is_covered("name"));
        assert_eq!(t.cover_count("name"), 1);
    }

    #[test]
    fn all_covered_false_with_missing() {
        let mut t = TopicTracker::new();
        t.require("a").require("b");
        t.cover("a");
        assert!(!t.all_covered());
    }

    #[test]
    fn all_covered_true() {
        let mut t = TopicTracker::new();
        t.require("a").require("b");
        t.cover("a");
        t.cover("b");
        assert!(t.all_covered());
    }

    #[test]
    fn missing_returns_uncovered() {
        let mut t = TopicTracker::new();
        t.require("a").require("b");
        t.cover("a");
        let m = t.missing();
        assert_eq!(m, vec!["b"]);
    }

    #[test]
    fn uncover_removes_coverage() {
        let mut t = TopicTracker::new();
        t.require("x");
        t.cover("x");
        assert!(t.uncover("x"));
        assert!(!t.is_covered("x"));
    }

    #[test]
    fn uncover_unknown_returns_false() {
        let mut t = TopicTracker::new();
        assert!(!t.uncover("nope"));
    }

    #[test]
    fn uncover_preserves_cover_count() {
        let mut t = TopicTracker::new();
        t.cover("x");
        t.cover("x");
        t.uncover("x");
        assert_eq!(t.cover_count("x"), 2);
    }

    #[test]
    fn optional_not_required() {
        let mut t = TopicTracker::new();
        t.require("a").optional("b");
        t.cover("a");
        assert!(t.all_covered()); // b is optional
    }

    #[test]
    fn cover_auto_registers_as_optional() {
        let mut t = TopicTracker::new();
        t.cover("spontaneous");
        assert!(t.is_covered("spontaneous"));
        assert_eq!(t.required_count(), 0);
    }

    #[test]
    fn cover_count_increments() {
        let mut t = TopicTracker::new();
        t.cover("a");
        t.cover("a");
        t.cover("a");
        assert_eq!(t.cover_count("a"), 3);
    }

    #[test]
    fn cover_count_unknown_is_zero() {
        let t = TopicTracker::new();
        assert_eq!(t.cover_count("missing"), 0);
    }

    #[test]
    fn progress_zero() {
        let mut t = TopicTracker::new();
        t.require("a").require("b");
        assert_eq!(t.progress(), 0.0);
    }

    #[test]
    fn progress_half() {
        let mut t = TopicTracker::new();
        t.require("a").require("b");
        t.cover("a");
        assert!((t.progress() - 0.5).abs() < 0.001);
    }

    #[test]
    fn progress_full() {
        let mut t = TopicTracker::new();
        t.require("a");
        t.cover("a");
        assert_eq!(t.progress(), 1.0);
    }

    #[test]
    fn counts() {
        let mut t = TopicTracker::new();
        t.require("a").require("b").optional("c");
        t.cover("a");
        t.cover("c");
        assert_eq!(t.required_count(), 2);
        assert_eq!(t.covered_count(), 2);
        assert_eq!(t.total_count(), 3);
    }

    #[test]
    fn reset_clears_coverage_and_counts() {
        let mut t = TopicTracker::new();
        t.require("a");
        t.cover("a");
        t.cover("a");
        t.reset();
        assert!(!t.is_covered("a"));
        assert_eq!(t.cover_count("a"), 0);
        assert!(t.contains("a")); // topic itself survives reset
    }

    #[test]
    fn clear_removes_topics() {
        let mut t = TopicTracker::new();
        t.require("a").optional("b");
        t.clear();
        assert!(t.is_empty());
        assert!(!t.contains("a"));
    }

    #[test]
    fn no_required_all_covered() {
        let t = TopicTracker::new();
        assert!(t.all_covered());
        assert_eq!(t.progress(), 1.0);
    }

    #[test]
    fn require_is_idempotent() {
        let mut t = TopicTracker::new();
        t.require("a");
        t.cover("a");
        t.require("a"); // must not wipe coverage
        assert!(t.is_covered("a"));
        assert_eq!(t.required_count(), 1);
    }

    #[test]
    fn require_does_not_demote_then_promote() {
        // A topic auto-registered as optional via cover() stays optional even if
        // require() is later called, since registration is idempotent.
        let mut t = TopicTracker::new();
        t.cover("a");
        t.require("a");
        assert_eq!(t.required_count(), 0);
    }

    #[test]
    fn require_all_registers_many() {
        let mut t = TopicTracker::new();
        t.require_all(["a", "b", "c"]);
        assert_eq!(t.required_count(), 3);
    }

    #[test]
    fn contains_and_get() {
        let mut t = TopicTracker::new();
        t.require("a");
        assert!(t.contains("a"));
        assert!(!t.contains("b"));
        let topic = t.get("a").expect("a should exist");
        assert_eq!(topic.name, "a");
        assert!(topic.required);
        assert!(t.get("b").is_none());
    }

    #[test]
    fn topics_iterates_all() {
        let mut t = TopicTracker::new();
        t.require("a").optional("b");
        let mut names: Vec<&str> = t.topics().map(|t| t.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, vec!["a", "b"]);
    }

    #[test]
    fn covered_names_sorted() {
        let mut t = TopicTracker::new();
        t.require("a").require("b").optional("c");
        t.cover("a");
        t.cover("c");
        let mut names = t.covered_names();
        names.sort_unstable();
        assert_eq!(names, vec!["a", "c"]);
    }
}
