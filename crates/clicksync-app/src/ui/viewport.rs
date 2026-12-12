//! Responsive tiers and the scroll budget each surface needs below its design
//! size. The frame owns the scroll container; pages keep filling their parent.
use gpui::Window;

use super::shell::CAPTION_HEIGHT;

/// The design size stays pixel-identical. Compact and Tight only kick in below
/// the content heights these thresholds imply (712 - 44, 664 - 44).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tier {
    Regular,
    Compact,
    Tight,
}

impl Tier {
    pub(super) fn of(viewport_height: f32) -> Self {
        if viewport_height >= 712.0 {
            Self::Regular
        } else if viewport_height >= 664.0 {
            Self::Compact
        } else {
            Self::Tight
        }
    }

    pub(super) fn compact(self) -> bool {
        self != Self::Regular
    }
}

/// Heights for the chart page. Narrow layouts stack the monitor row below the
/// trajectory, so it has its own fixed row height.
pub(super) struct ChartLayout {
    pub main_min: f32,
    pub monitor_min: f32,
    pub bottom_row: f32,
    pub rail_width: f32,
}

pub(super) struct Viewport {
    pub height: f32,
    pub tier: Tier,
}

impl Viewport {
    pub(super) fn of(window: &Window) -> Self {
        let height = f32::from(window.viewport_size().height);
        Self {
            height,
            tier: Tier::of(height),
        }
    }

    pub(super) fn compact(&self) -> bool {
        self.tier.compact()
    }

    pub(super) fn content_height(&self) -> f32 {
        (self.height - CAPTION_HEIGHT).max(0.0)
    }

    /// Tight is the only tier that may need a page-level scroll; Compact relies
    /// on the measured budgets below and the page probe assertions.
    pub(super) fn page_scrolls(&self, surface: Surface) -> bool {
        self.tier == Tier::Tight && surface.frame_scrolls()
    }

    pub(super) fn chart_layout(&self) -> ChartLayout {
        match self.tier {
            Tier::Regular => ChartLayout {
                main_min: 360.0,
                monitor_min: 160.0,
                bottom_row: 210.0,
                rail_width: 196.0,
            },
            Tier::Compact => ChartLayout {
                main_min: 260.0,
                monitor_min: 120.0,
                bottom_row: 168.0,
                rail_width: 184.0,
            },
            Tier::Tight => ChartLayout {
                main_min: 200.0,
                monitor_min: 96.0,
                bottom_row: 140.0,
                rail_width: 176.0,
            },
        }
    }
}

/// Which page is on screen. Sets that already own a scroll container (keys,
/// chart detail) must not get a second page-level one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Surface {
    Polling,
    Setup,
    Chart,
    Sensitivity,
    Calibration,
    Keys,
}

impl Surface {
    pub(super) fn scroll_id(self) -> usize {
        match self {
            Self::Polling => 0,
            Self::Setup => 1,
            Self::Chart => 2,
            Self::Sensitivity => 3,
            Self::Calibration => 4,
            Self::Keys => 5,
        }
    }

    pub(super) fn frame_scrolls(self) -> bool {
        matches!(
            self,
            Self::Polling | Self::Setup | Self::Sensitivity | Self::Calibration
        )
    }

    /// Natural height of the page's compact layout. Zero means the frame never
    /// adds a page-level scroll container.
    pub(super) fn min_content_height(self, tier: Tier) -> f32 {
        if tier == Tier::Regular {
            return 0.0;
        }
        match self {
            Self::Polling => 610.0,
            Self::Setup => 520.0,
            Self::Sensitivity => 616.0,
            Self::Calibration => 480.0,
            Self::Chart | Self::Keys => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_thresholds_are_stable() {
        assert_eq!(Tier::of(800.0), Tier::Regular);
        assert_eq!(Tier::of(712.0), Tier::Regular);
        assert_eq!(Tier::of(711.0), Tier::Compact);
        assert_eq!(Tier::of(664.0), Tier::Compact);
        assert_eq!(Tier::of(663.0), Tier::Tight);
        assert_eq!(Tier::of(600.0), Tier::Tight);
    }

    #[test]
    fn content_height_excludes_the_caption() {
        let viewport = Viewport {
            height: 800.0,
            tier: Tier::Regular,
        };
        assert_eq!(viewport.content_height(), 800.0 - CAPTION_HEIGHT);
    }

    #[test]
    fn only_tight_form_pages_get_a_frame_scroll() {
        for surface in [
            Surface::Polling,
            Surface::Setup,
            Surface::Sensitivity,
            Surface::Calibration,
        ] {
            assert!(surface.frame_scrolls());
        }
        for surface in [Surface::Chart, Surface::Keys] {
            assert!(!surface.frame_scrolls());
            assert_eq!(surface.min_content_height(Tier::Tight), 0.0);
        }
        let tight = Viewport {
            height: 600.0,
            tier: Tier::Tight,
        };
        assert!(tight.page_scrolls(Surface::Polling));
        assert!(!tight.page_scrolls(Surface::Chart));
        for (height, tier) in [
            (800.0, Tier::Regular),
            (680.0, Tier::Compact),
            (600.0, Tier::Tight),
        ] {
            let viewport = Viewport { height, tier };
            assert_eq!(viewport.compact(), tier != Tier::Regular);
            assert!(!viewport.page_scrolls(Surface::Polling) || tier == Tier::Tight);
        }
    }

    #[test]
    fn compact_budgets_fit_the_compact_content_height() {
        let content = 664.0 - CAPTION_HEIGHT;
        for surface in [
            Surface::Polling,
            Surface::Setup,
            Surface::Sensitivity,
            Surface::Calibration,
        ] {
            let budget = surface.min_content_height(Tier::Compact);
            assert!(budget > 0.0);
            assert!(budget <= content);
            assert_eq!(surface.min_content_height(Tier::Regular), 0.0);
        }
    }

    #[test]
    fn chart_layout_shrinks_with_the_tier() {
        let regular = Viewport {
            height: 800.0,
            tier: Tier::Regular,
        }
        .chart_layout();
        let compact = Viewport {
            height: 680.0,
            tier: Tier::Compact,
        }
        .chart_layout();
        let tight = Viewport {
            height: 600.0,
            tier: Tier::Tight,
        }
        .chart_layout();
        assert!(regular.main_min > compact.main_min && compact.main_min > tight.main_min);
        assert!(
            regular.monitor_min > compact.monitor_min && compact.monitor_min > tight.monitor_min
        );
        assert!(regular.bottom_row > compact.bottom_row && compact.bottom_row > tight.bottom_row);
        assert!(regular.rail_width > compact.rail_width && compact.rail_width > tight.rail_width);
    }
}
