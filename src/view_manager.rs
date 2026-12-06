use crate::domain::SectionKind;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Manages which sections are visible and allows dynamic filtering for different views
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewManager {
    /// Named views that can be switched between (e.g., "keyboard", "guitar", "rhythm")
    pub views: Vec<NamedView>,
    /// Current active view index
    pub current_view: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedView {
    pub name: String,
    pub description: Option<String>,
    pub visible_sections: Vec<SectionKind>,
}

impl ViewManager {
    /// Create a new view manager with default views for different instruments
    pub fn new() -> Self {
        Self {
            views: vec![
                NamedView {
                    name: "All".to_string(),
                    description: Some("Show all available sections".to_string()),
                    visible_sections: vec![
                        SectionKind::ChordChart,
                        SectionKind::Lyrics,
                        SectionKind::Melody,
                        SectionKind::GuitarEffects,
                        SectionKind::SynthPatch,
                        SectionKind::Sample,
                        SectionKind::Cue,
                    ],
                },
                NamedView {
                    name: "Keyboard".to_string(),
                    description: Some("Optimized for keyboard player".to_string()),
                    visible_sections: vec![
                        SectionKind::ChordChart,
                        SectionKind::Lyrics,
                        SectionKind::Melody,
                        SectionKind::SynthPatch,
                        SectionKind::Cue,
                    ],
                },
                NamedView {
                    name: "Guitar".to_string(),
                    description: Some("Optimized for guitar player".to_string()),
                    visible_sections: vec![
                        SectionKind::ChordChart,
                        SectionKind::Lyrics,
                        SectionKind::GuitarEffects,
                        SectionKind::Cue,
                    ],
                },
                NamedView {
                    name: "Chords Only".to_string(),
                    description: Some("Minimal view - just chords".to_string()),
                    visible_sections: vec![SectionKind::ChordChart, SectionKind::Cue],
                },
                NamedView {
                    name: "Lyrics".to_string(),
                    description: Some("Lyrics with chords".to_string()),
                    visible_sections: vec![
                        SectionKind::Lyrics,
                        SectionKind::ChordChart,
                        SectionKind::Cue,
                    ],
                },
            ],
            current_view: 0,
        }
    }

    /// Get the currently active view
    pub fn current(&self) -> &NamedView {
        &self.views[self.current_view % self.views.len()]
    }

    /// Switch to next view
    pub fn next_view(&mut self) {
        self.current_view = (self.current_view + 1) % self.views.len();
    }

    /// Switch to previous view
    pub fn previous_view(&mut self) {
        self.current_view =
            (self.current_view + self.views.len() - 1) % self.views.len();
    }

    /// Find view by name (case-insensitive)
    pub fn find_view(&self, name: &str) -> Option<usize> {
        self.views
            .iter()
            .position(|v| v.name.eq_ignore_ascii_case(name))
    }

    /// Switch to a view by name
    pub fn switch_view_by_name(&mut self, name: &str) -> bool {
        if let Some(idx) = self.find_view(name) {
            self.current_view = idx;
            true
        } else {
            false
        }
    }

    /// Check if a section should be visible in current view
    pub fn is_visible(&self, section: SectionKind) -> bool {
        self.current()
            .visible_sections
            .contains(&section)
    }

    /// Add a new custom view
    pub fn add_view(&mut self, name: String, description: Option<String>, sections: Vec<SectionKind>) {
        self.views.push(NamedView {
            name,
            description,
            visible_sections: sections,
        });
    }

    /// Remove a view by index (cannot remove if it's the last view or currently active)
    pub fn remove_view(&mut self, index: usize) -> bool {
        if self.views.len() <= 1 || index == self.current_view {
            return false;
        }
        self.views.remove(index);
        if self.current_view >= self.views.len() {
            self.current_view = self.views.len() - 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_manager_has_default_views() {
        let vm = ViewManager::new();
        assert!(vm.views.len() >= 5);
        assert_eq!(vm.current().name, "All");
    }

    #[test]
    fn can_switch_views() {
        let mut vm = ViewManager::new();
        assert_eq!(vm.current().name, "All");
        vm.next_view();
        assert_eq!(vm.current().name, "Keyboard");
        vm.previous_view();
        assert_eq!(vm.current().name, "All");
    }

    #[test]
    fn can_find_and_switch_by_name() {
        let mut vm = ViewManager::new();
        assert!(vm.switch_view_by_name("Guitar"));
        assert_eq!(vm.current().name, "Guitar");
        assert!(!vm.switch_view_by_name("NonExistent"));
    }

    #[test]
    fn view_wraps_around() {
        let mut vm = ViewManager::new();
        let count = vm.views.len();
        for _ in 0..count {
            vm.next_view();
        }
        assert_eq!(vm.current_view, 0);
    }

    #[test]
    fn can_add_custom_views() {
        let mut vm = ViewManager::new();
        let initial_count = vm.views.len();
        vm.add_view(
            "Custom".to_string(),
            Some("Custom view".to_string()),
            vec![SectionKind::Lyrics],
        );
        assert_eq!(vm.views.len(), initial_count + 1);
        assert!(vm.switch_view_by_name("Custom"));
    }

    #[test]
    fn view_visibility_filtering() {
        let vm = ViewManager::new();
        vm.switch_view_by_name("Chords Only");
        // Note: This would need to be tested after switching, but current() is immutable
        let chords_view = &vm.views[vm.find_view("Chords Only").unwrap()];
        assert!(chords_view.visible_sections.contains(&SectionKind::ChordChart));
        assert!(!chords_view.visible_sections.contains(&SectionKind::Lyrics));
    }

    #[test]
    fn cannot_remove_last_or_current_view() {
        let mut vm = ViewManager::new();
        let count = vm.views.len();
        
        // Try to remove current view - should fail
        assert!(!vm.remove_view(vm.current_view));
        assert_eq!(vm.views.len(), count);
        
        // Switch to a non-current view and remove it - should succeed
        vm.next_view();
        let other_idx = (vm.current_view + 1) % vm.views.len();
        if other_idx != vm.current_view {
            assert!(vm.remove_view(other_idx));
            assert_eq!(vm.views.len(), count - 1);
        }
    }
}
