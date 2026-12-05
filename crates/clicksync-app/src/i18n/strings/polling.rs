//! Localized strings for report rate test.

use crate::i18n::{Loc, Locale, loc, tfmt};

pub(crate) const INTERRUPTED_CLEAR: Loc = loc(
    "本次测量已中断，可重新测试或结束并清空。",
    "Measurement interrupted. Start a new test or clear the results.",
);
pub(crate) const NEW_TEST_REQUIRED: Loc = loc("需要重新测试", "New test required");
pub(crate) const MOUSE_CONNECTED: Loc = loc(
    "鼠标已连接，上次测量已中断。可重新测试或清空结果。",
    "Mouse connected. The previous measurement was interrupted. Start a new test or clear the results.",
);
pub(crate) const SAMPLING: Loc = loc("采样中", "Sampling");
pub(crate) const KEEP_MOVING_WHILE: Loc = loc(
    "持续移动鼠标，等待完整测量窗口。",
    "Keep moving while a complete measurement window fills.",
);
pub(crate) const DATA_DELAYED: Loc = loc("数据滞后", "Data delayed");
pub(crate) const HOLDING_LAST_READING: Loc = loc(
    "保留上次读数，等待采集处理跟上。",
    "Holding the last reading while capture catches up.",
);
pub(crate) const START_NEW_MEASUREMENT: Loc = loc(
    "本次测量不可继续，请重新开始。",
    "Start a new measurement to obtain complete data.",
);
pub(crate) const OUT_OF_RANGE: Loc = loc("超出范围", "Out of range");
pub(crate) const REPORT_RATE_EXCEEDS: Loc = loc(
    "报告率超过当前测量范围。",
    "The report rate exceeds the measurement range.",
);
pub(crate) const MEASURING: Loc = loc("检测中", "Measuring");
pub(crate) const MOVE_MOUSE_MEASURE: Loc = loc(
    "移动鼠标，查看实时回报率。",
    "Move the mouse to measure its report rate.",
);
pub(crate) const READINGS_TRACE_SAVED: Loc = loc(
    "读数与曲线已保留，可追加记录。",
    "Readings and trace are saved. Resume to add more reports.",
);
pub(crate) const CLEARED: Loc = loc("已清空", "Cleared");
pub(crate) const RESULTS_CLEARED: Loc = loc(
    "本次结果已清空，可以重新开始测试。",
    "Results cleared. Ready for a new test.",
);
pub(crate) const DISCONNECTED: Loc = loc("设备已断开", "Disconnected");
pub(crate) const RECONNECT_MOUSE_SELECT: Loc = loc(
    "连接鼠标并重新选择设备后开始测试。",
    "Reconnect the mouse and select a device to start again.",
);
pub(crate) const NO_DEVICES: Loc = loc("没有设备", "No devices");
pub(crate) const CONNECT_MOVE_RESCAN: Loc = loc(
    "连接并移动鼠标以确认设备，必要时重新扫描。",
    "Connect and move a mouse to identify it, then rescan if needed.",
);
pub(crate) const SELECT_A_DEVICE: Loc = loc("请选择设备", "Select a device");
pub(crate) const INTERRUPTED_SELECT: Loc = loc(
    "本次测量已中断，请重新选择鼠标后测试。",
    "Measurement interrupted. Select a mouse to start a new test.",
);
pub(crate) const SELECT_MOUSE_START: Loc = loc(
    "选择目标鼠标后开始测试。",
    "Select a mouse to start testing.",
);
pub(crate) const DEVICES_REFRESHED: Loc = loc("设备已刷新", "Devices refreshed");
pub(crate) const DEVICE_LIST_UPDATED: Loc = loc(
    "设备列表已更新，可以开始测试。",
    "Device list updated. Ready to start testing.",
);
pub(crate) const CHOOSE_MOUSE: Loc = loc(
    "选择目标鼠标，开始后持续移动。",
    "Choose a mouse, start the test, then keep moving it.",
);
pub(crate) const PEAK_TIER: Loc = loc("峰值档位", "PEAK TIER");
pub(crate) const EMPTY_PACKETS: Loc = loc("空包率", "EMPTY PACKETS");
pub(crate) const RATE_HISTORY: Loc = loc("回报率历史", "RATE HISTORY");
pub(crate) const LAST_3_SECONDS: Loc = loc("最近 3 秒", "LAST 3 SECONDS");
pub(crate) const NOW: Loc = loc("现在", "NOW");

pub(crate) fn seconds_ago(locale: Locale, seconds: f64) -> String {
    tfmt!(locale, "-{seconds}s", "-{seconds}s")
}
pub(crate) const CONNECT_MOVE_HINT: Loc = loc(
    "请连接并移动鼠标以确认设备。",
    "Connect and move a mouse to identify it.",
);
pub(crate) const TESTING: Loc = loc("正在测试", "TESTING");
pub(crate) const START_NEW_TEST: Loc = loc("重新测试", "START NEW TEST");
pub(crate) const RESUME_TEST: Loc = loc("继续测试", "RESUME TEST");
pub(crate) const START_TEST: Loc = loc("开始测试", "START TEST");
pub(crate) const SCAN_DEVICES: Loc = loc("重新扫描", "Scan devices");
pub(crate) const END_CLEAR: Loc = loc("结束并清空", "End & clear");
pub(crate) const PAUSE_SHORTCUT: Loc = loc("暂停快捷键", "PAUSE SHORTCUT");
pub(crate) const OR: Loc = loc("或", "or");
pub(crate) const RIGHT_CLICK: Loc = loc("鼠标右键", "right-click");
pub(crate) const TEST_SETUP: Loc = loc("测试设置", "TEST SETUP");
pub(crate) const TARGET_DEVICE: Loc = loc("目标设备", "TARGET DEVICE");
pub(crate) const REPORTS_WITH_MOVEMENT: Loc = loc(
    "仅统计非零位移的鼠标报告。",
    "Measures reports with non-zero mouse movement.",
);

/// Decorative section wordmark; English by design in every locale.
pub(crate) const SECTION_TITLE: &str = "REPORT RATE";
