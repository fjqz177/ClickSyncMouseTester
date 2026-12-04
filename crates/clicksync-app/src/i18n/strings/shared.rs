//! Localized strings for window chrome, device pickers and text shared by several surfaces.

use crate::i18n::{Loc, loc};

pub(crate) const SELECT_TWO_DIFFERENT_MICE: Loc =
    loc("请选择两只不同鼠标", "Select two different mice");
pub(crate) const ENTER_A_VALID_POSITIVE_NUMBER: Loc =
    loc("请输入有效的正数", "Enter a valid positive number");
pub(crate) const ENTER_POSITIVE_NUMBER: Loc = loc(
    "请输入有效的正数；DPI 必须为整数",
    "Enter a positive number; DPI must be an integer",
);
pub(crate) const DARK_LIGHT: Loc = loc("深色 / 浅色", "DARK / LIGHT");
pub(crate) const LIGHT_DARK: Loc = loc("浅色 / 深色", "LIGHT / DARK");
pub(crate) const END: Loc = loc("结束", "End");

pub(crate) const SELECT_MOUSE: Loc = loc("选择鼠标", "Select mouse");
pub(crate) const MOVEMENT_NOT_OBSERVED: Loc = loc("待确认运动", "Movement not yet observed");
pub(crate) const PREPARING_DEVICES: Loc = loc("正在准备设备…", "Preparing devices…");

/// Toggle labels name both languages, so they read the same in either one.
pub(crate) const LANGUAGE_WHILE_ENGLISH: &str = "EN / 简中";
pub(crate) const LANGUAGE_WHILE_CHINESE: &str = "简中 / EN";

/// Phrases more than one surface shows. `guard::one_phrase_lives_in_one_module`
/// keeps them from being redefined per page.
pub(crate) const GLOBAL_VIEW: Loc = loc("全局视图", "Global view");
pub(crate) const FOCUS_VIEW: Loc = loc("主体视图", "Focus view");
pub(crate) const GLOBAL_SHORT: Loc = loc("全局", "Global");
pub(crate) const FOCUS_SHORT: Loc = loc("主体", "Focus");
pub(crate) const INCOMPLETE_DATA: Loc = loc("数据不完整", "Incomplete data");
pub(crate) const SAMPLES: Loc = loc("样本数", "Samples");
pub(crate) const COPIED: Loc = loc("已复制", "Copied");
pub(crate) const PAUSED: Loc = loc("已暂停", "Paused");
pub(crate) const UNIT_COUNT: Loc = loc("计数", "count");
pub(crate) const READY: Loc = loc("准备就绪", "Ready");

/// Menu controls name a language or a theme; they read the same in either locale.
pub(crate) const MENU_CHINESE: &str = "简中";
pub(crate) const MENU_ENGLISH: &str = "EN";
pub(crate) const MENU_LIGHT: &str = "LIGHT";
pub(crate) const MENU_DARK: &str = "DARK";
