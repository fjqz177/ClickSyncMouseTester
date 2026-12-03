//! Page names and the navigation captions.
//!
//! The captions under each page name are brand text: one English line in every
//! locale. They used to pick a different sentence per locale, which read as two
//! products rather than one translation.

use crate::i18n::{Loc, loc};

pub(crate) const PAGE_PERFORMANCE: Loc = loc("鼠标性能分析", "Mouse Performance");
pub(crate) const PAGE_POLLING: Loc = loc("回报率检测", "Report Rate");
pub(crate) const PAGE_KEYS: Loc = loc("按键双击检测", "Key Detection");
pub(crate) const PAGE_SENSITIVITY: Loc = loc("鼠标灵敏度复制", "Sensitivity Match");
pub(crate) const PAGE_CALIBRATION: Loc = loc("传感器角度校准", "Angle Calibration");
pub(crate) const PAGE_SETTINGS: Loc = loc("设置", "Settings");

pub(crate) const META_PERFORMANCE: &str = "MOUSE PERFORMANCE ANALYSIS";
pub(crate) const META_POLLING: &str = "REPORT RATE TEST";
pub(crate) const META_KEYS: &str = "BUTTON / WHEEL / KEY CHECK";
pub(crate) const META_SENSITIVITY: &str = "SENSITIVITY MATCH TOOL";
pub(crate) const META_CALIBRATION: &str = "ANGLE CALIBRATION";
pub(crate) const META_SETTINGS: &str = "";
