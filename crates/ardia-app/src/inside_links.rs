use ardia_engine::EngineTabId;
use ardia_state::ProfileId;

use crate::coordinator::AppCoordinator;
use crate::links::{BatchOpened, plan_decision};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenedInside {
    PageLink,
    Typed,
}

pub fn page_link_moves(disposition: &str) -> bool {
    matches!(disposition, "foreground_tab" | "background_tab" | "window")
}

impl AppCoordinator {
    pub(crate) fn open_inside_link(&self, url: &str, from: &ProfileId, via: OpenedInside) -> bool {
        let state = self.store().snapshot();
        let Some(decision) = state.route_inside_link(url, from) else {
            return false;
        };
        log::info!(
            "an Air Traffic Control rule moves a link opened inside Ardia to {}",
            decision.profile_id
        );
        let plan = plan_decision(&state, decision);
        self.open_planned_link(url.to_owned(), plan, 0, None, &BatchOpened::default());
        ardia_telemetry::counts::count(match via {
            OpenedInside::PageLink => "air_traffic_inside_page_links",
            OpenedInside::Typed => "air_traffic_inside_typed_links",
        });
        true
    }

    pub(crate) fn move_page_link(
        &self,
        tab: EngineTabId,
        url: &str,
        from: Option<&ProfileId>,
        disposition: &str,
    ) -> bool {
        let moved = page_link_moves(disposition)
            && from.is_some_and(|from| self.open_inside_link(url, from, OpenedInside::PageLink));
        if moved {
            self.bridge.lock().closing_tabs.insert(tab);
            if let Some(engine) = self.engine() {
                let _ = engine.close_now(tab);
            }
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::page_link_moves;

    #[test]
    fn only_link_tabs_and_shift_click_windows_move() {
        assert!(page_link_moves("foreground_tab"));
        assert!(page_link_moves("background_tab"));
        assert!(page_link_moves("window"));
        assert!(!page_link_moves("popup"));
        assert!(!page_link_moves("current_tab"));
    }
}
