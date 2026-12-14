//! Localized strings for button and key detection.

use crate::i18n::{Loc, loc};

/// Decorative English section eyebrow; intentionally stays in English in both locales.
pub(crate) const SECTION_TITLE: &str = "KEY DETECTION";

pub(crate) const CHOOSE_A_KEY_TO_BEGIN: Loc = loc("选择一个键，开始检测", "Choose a key to begin");
pub(crate) const PRESS_ANY_KEY_ESC_TO_CANCEL: Loc = loc(
    "按下键盘上的任意键 · Esc 取消",
    "Press any key · Esc to cancel",
);
pub(crate) const SELECTION_CANCELLED: Loc = loc("已取消选键", "Selection cancelled");
pub(crate) const READY_TO_TEST: Loc = loc("已就绪，按键即可测试", "Ready to test");
pub(crate) const HELD_DOWN: Loc = loc("正在按住", "Held down");
pub(crate) const RELEASED: Loc = loc("已抬起", "Released");
pub(crate) const DOWN: Loc = loc("按下", "Down");
pub(crate) const UP: Loc = loc("抬起", "Up");
pub(crate) const DOUBLE_CLICKS: Loc = loc("双击次数", "Double clicks");
pub(crate) const DOWN_COUNT: Loc = loc("按下计数", "Down count");
pub(crate) const UP_COUNT: Loc = loc("抬起计数", "Up count");
pub(crate) const MOUSE_DOUBLE_CLICK_THRESHOLD: Loc =
    loc("鼠标双击阈值", "Mouse double-click threshold");
pub(crate) const THRESHOLD_HINT: Loc = loc(
    "建议 60–120 ms，数值越小，判定越严格。",
    "Recommended: 60–120 ms. Lower is stricter.",
);
pub(crate) const SCROLL_WHEEL: Loc = loc("滚轮", "Scroll wheel");
pub(crate) const PRESSES: Loc = loc("按下次数", "Presses");
pub(crate) const RELEASES: Loc = loc("抬起次数", "Releases");
pub(crate) const PRESS_A_KEY: Loc = loc("请按键", "Press a key");
pub(crate) const NO_KEY_SELECTED: Loc = loc("未选择", "No key selected");
pub(crate) const CUSTOM_KEY_DETECTION: Loc = loc("自定义键位检测", "Custom key detection");
pub(crate) const DOUBLE_CLICK_THRESHOLD: Loc = loc("双击阈值", "Double-click threshold");
pub(crate) const INPUT_OVERFLOW: Loc = loc("输入溢出", "Input overflow");
pub(crate) const RESET_STATISTICS: Loc = loc("重置统计", "Reset statistics");
pub(crate) const CANCEL: Loc = loc("取消选键", "Cancel pick");
pub(crate) const CHANGE_KEY: Loc = loc("更换按键", "Change key");
pub(crate) const CHOOSE_KEY: Loc = loc("选择按键", "Choose key");
pub(crate) const CLEAR_KEY: Loc = loc("清除按键", "Clear key");
pub(crate) const PRESS_INTERVAL: Loc = loc("连按间隔", "Press interval");
pub(crate) const HOLD_DURATION: Loc = loc("按住时长", "Hold duration");
pub(crate) const MIN: Loc = loc("最小", "Min");
pub(crate) const AVG: Loc = loc("平均", "Avg");

pub(crate) const BUTTON_LEFT: Loc = loc("左键", "Left");
pub(crate) const BUTTON_MIDDLE: Loc = loc("中键", "Middle");
pub(crate) const BUTTON_RIGHT: Loc = loc("右键", "Right");
pub(crate) const BUTTON_FORWARD: Loc = loc("前进", "Forward");
pub(crate) const BUTTON_BACK: Loc = loc("后退", "Back");

pub(crate) const WHEEL_UP: Loc = loc("上滚", "Scroll up");
pub(crate) const WHEEL_DOWN: Loc = loc("下滚", "Scroll down");
