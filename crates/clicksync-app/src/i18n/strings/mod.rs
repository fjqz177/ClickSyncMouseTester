//! Every user-visible string, one module per surface.
//!
//! Rules, enforced by `i18n::guard`:
//! - this is the only place in the crate allowed to hold Chinese literals;
//! - one module per view, read order top to bottom, never alphabetical;
//! - anything used twice is hoisted here rather than duplicated at both call
//!   sites, so the two screens cannot drift apart.
//! - translated prose is `Loc`; captions that are brand text in every locale
//!   (menu meta, section wordmarks) are plain `&str` and say why.

pub(crate) mod calibration;
pub(crate) mod chart;
pub(crate) mod detail;
pub(crate) mod errors;
pub(crate) mod keys;
pub(crate) mod menu;
pub(crate) mod metrics;
pub(crate) mod performance;
pub(crate) mod polling;
pub(crate) mod sensitivity;
pub(crate) mod shared;
