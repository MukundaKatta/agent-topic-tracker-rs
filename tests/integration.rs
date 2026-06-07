//! Integration tests exercising the public API the way a consumer would.

use agent_topic_tracker::TopicTracker;

#[test]
fn structured_interview_flow() {
    let mut t = TopicTracker::new();
    t.require_all(["name", "email", "role"]).optional("hobbies");

    assert_eq!(t.required_count(), 3);
    assert!(!t.all_covered());
    assert_eq!(t.progress(), 0.0);

    t.cover("name");
    t.cover("email");
    assert!(!t.all_covered());

    let mut missing = t.missing();
    missing.sort_unstable();
    assert_eq!(missing, vec!["role"]);

    // Optional coverage does not change required progress.
    t.cover("hobbies");
    assert!(!t.all_covered());
    assert!((t.progress() - 2.0 / 3.0).abs() < 1e-9);

    t.cover("role");
    assert!(t.all_covered());
    assert_eq!(t.progress(), 1.0);

    let mut covered = t.covered_names();
    covered.sort_unstable();
    assert_eq!(covered, vec!["email", "hobbies", "name", "role"]);
}

#[test]
fn correction_then_recover() {
    let mut t = TopicTracker::new();
    t.require("budget");
    t.cover("budget");
    assert!(t.all_covered());

    // User retracts the answer.
    assert!(t.uncover("budget"));
    assert!(!t.all_covered());
    assert_eq!(t.missing(), vec!["budget"]);

    // Cover count is preserved across uncover/cover cycles.
    t.cover("budget");
    assert!(t.all_covered());
    assert_eq!(t.cover_count("budget"), 2);
}

#[test]
fn reset_then_reuse_same_topics() {
    let mut t = TopicTracker::new();
    t.require_all(["a", "b"]);
    t.cover("a");
    t.cover("b");
    assert!(t.all_covered());

    t.reset();
    assert!(!t.all_covered());
    assert_eq!(t.covered_count(), 0);
    // Topics survive reset, so the checklist can be run again.
    assert_eq!(t.required_count(), 2);
}

#[test]
fn empty_tracker_is_complete() {
    let t = TopicTracker::new();
    assert!(t.is_empty());
    assert!(t.all_covered());
    assert_eq!(t.progress(), 1.0);
    assert!(!t.is_covered("anything"));
    assert_eq!(t.cover_count("anything"), 0);
}

#[test]
fn cloned_tracker_is_independent() {
    let mut t = TopicTracker::new();
    t.require("a");
    let mut clone = t.clone();
    clone.cover("a");
    assert!(clone.is_covered("a"));
    assert!(!t.is_covered("a"));
}
