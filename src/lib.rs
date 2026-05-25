/*!
agent-topic-tracker: track which conversation topics have been covered.

Registers required topics and marks them off as they are addressed. Useful
for ensuring structured interviews, requirement gathering, or onboarding
flows cover all required ground.

```rust
use agent_topic_tracker::TopicTracker;

let mut t = TopicTracker::new();
t.require("name").require("email").require("role");
t.cover("name");
t.cover("email");
assert!(!t.all_covered());
t.cover("role");
assert!(t.all_covered());
```
*/

use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct Topic {
    pub name: String,
    pub covered: bool,
    pub required: bool,
    pub cover_count: u32,
}

/// Tracks required and optional conversation topics.
#[derive(Debug, Default)]
pub struct TopicTracker {
    topics: HashMap<String, Topic>,
}

impl TopicTracker {
    pub fn new() -> Self { Self::default() }

    /// Register a required topic.
    pub fn require(&mut self, name: impl Into<String>) -> &mut Self {
        let name = name.into();
        self.topics.entry(name.clone()).or_insert(Topic {
            name, covered: false, required: true, cover_count: 0,
        });
        self
    }

    /// Register an optional topic.
    pub fn optional(&mut self, name: impl Into<String>) -> &mut Self {
        let name = name.into();
        self.topics.entry(name.clone()).or_insert(Topic {
            name, covered: false, required: false, cover_count: 0,
        });
        self
    }

    /// Mark a topic as covered. Auto-registers if not known.
    pub fn cover(&mut self, name: &str) {
        let entry = self.topics.entry(name.to_string()).or_insert(Topic {
            name: name.to_string(), covered: false, required: false, cover_count: 0,
        });
        entry.covered = true;
        entry.cover_count += 1;
    }

    /// Unmark a topic (e.g., user corrected themselves).
    pub fn uncover(&mut self, name: &str) {
        if let Some(t) = self.topics.get_mut(name) {
            t.covered = false;
        }
    }

    pub fn is_covered(&self, name: &str) -> bool {
        self.topics.get(name).map_or(false, |t| t.covered)
    }

    /// All required topics are covered.
    pub fn all_covered(&self) -> bool {
        self.topics.values().filter(|t| t.required).all(|t| t.covered)
    }

    /// Required topics not yet covered.
    pub fn missing(&self) -> Vec<&str> {
        self.topics.values()
            .filter(|t| t.required && !t.covered)
            .map(|t| t.name.as_str())
            .collect()
    }

    /// All covered topic names.
    pub fn covered_names(&self) -> Vec<&str> {
        self.topics.values().filter(|t| t.covered).map(|t| t.name.as_str()).collect()
    }

    pub fn required_count(&self) -> usize {
        self.topics.values().filter(|t| t.required).count()
    }

    pub fn covered_count(&self) -> usize {
        self.topics.values().filter(|t| t.covered).count()
    }

    pub fn total_count(&self) -> usize { self.topics.len() }

    pub fn progress(&self) -> f64 {
        let req = self.required_count();
        if req == 0 { return 1.0; }
        let done = self.topics.values().filter(|t| t.required && t.covered).count();
        done as f64 / req as f64
    }

    pub fn reset(&mut self) {
        for t in self.topics.values_mut() {
            t.covered = false;
            t.cover_count = 0;
        }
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
        t.uncover("x");
        assert!(!t.is_covered("x"));
    }

    #[test]
    fn optional_not_required() {
        let mut t = TopicTracker::new();
        t.require("a").optional("b");
        t.cover("a");
        assert!(t.all_covered()); // b is optional
    }

    #[test]
    fn cover_auto_registers() {
        let mut t = TopicTracker::new();
        t.cover("spontaneous");
        assert!(t.is_covered("spontaneous"));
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
    }

    #[test]
    fn reset() {
        let mut t = TopicTracker::new();
        t.require("a");
        t.cover("a");
        t.reset();
        assert!(!t.is_covered("a"));
    }

    #[test]
    fn no_required_all_covered() {
        let t = TopicTracker::new();
        assert!(t.all_covered());
    }
}
