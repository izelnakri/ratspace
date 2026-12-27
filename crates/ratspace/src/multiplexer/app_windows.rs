//! Additional application windows share the launching shell without spawning PTYs.
use super::{Multiplexer, Pane, PaneId, SplitAxis};

impl Multiplexer {
    pub(crate) fn open_window(&mut self, parent: PaneId, axis: SplitAxis) -> Option<PaneId> {
        let id = self.next_pane_id();
        let index = self.tab_for_pane(parent)?;
        let tab = &mut self.tabs[index];
        let active = tab.active_pane;
        if !tab.split(parent, id, axis) {
            return None;
        }
        if active != parent {
            tab.active_pane = active;
        }
        self.insert_pane(Pane::window(parent, false));
        Some(id)
    }

    /// Keep the PTY's original pane ID (including RATSPACE_PANE in the shell).
    /// The window-only placeholder takes the old slot and is immediately removed.
    pub(crate) fn inherit_window(&mut self, shell: PaneId, child: PaneId) {
        for tab in &mut self.tabs {
            tab.layout.exchange_ids(shell, child);
            if let Some(layout) = &mut tab.resized_layout {
                layout.exchange_ids(shell, child);
            }
            if tab.active_pane == shell && !tab.layout.contains(shell) {
                tab.active_pane = child;
            } else if tab.active_pane == child {
                tab.active_pane = shell;
            }
            // (A zoom follows its pane through the exchange, as focus does.)
            if tab.zoomed == Some(shell) && !tab.layout.contains(shell) {
                tab.zoomed = Some(child);
            } else if tab.zoomed == Some(child) {
                tab.zoomed = Some(shell);
            }
            tab.floating.remove(&shell);
            if tab.floating.remove(&child) {
                tab.floating.insert(shell);
            }
            for map in [&mut tab.floating_positions, &mut tab.floating_sizes] {
                map.remove(&shell);
                if let Some(value) = map.remove(&child) {
                    map.insert(shell, value);
                }
            }
        }
        let pinned = self.panes[&child].pin_all;
        self.panes.get_mut(&shell).unwrap().pin_all = pinned;
        for pane in self.panes.values_mut() {
            if let Some(dest) = &mut pane.destination
                && dest.pane == child
            {
                dest.pane = shell;
            }
            if pane.sources.contains(&child) {
                if pane.sources.contains(&shell) {
                    pane.sources.retain(|id| *id != child);
                } else {
                    for id in &mut pane.sources {
                        if *id == child {
                            *id = shell;
                        }
                    }
                }
                pane.invalidate();
            }
        }
    }
}
