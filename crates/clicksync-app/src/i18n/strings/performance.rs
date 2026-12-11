//! Localized strings for mouse performance analysis.

use crate::i18n::{Loc, Locale, loc, tfmt};

pub(crate) const SELECT_AVAILABLE: Loc = loc(
    "请选择可用且不同的鼠标设备。",
    "Select available, distinct mouse devices.",
);
pub(crate) const MOUSE_PERFORMANCE_CHARTS: Loc = loc("鼠标性能图表", "Mouse performance charts");
pub(crate) const CONNECT_MOVE_RESCAN: Loc = loc(
    "请连接并移动鼠标，未出现时重新检测。",
    "Connect and move a mouse. Rescan if it does not appear.",
);
pub(crate) const MOUSE: Loc = loc("鼠标", "MOUSE");
pub(crate) const SCROLL_TO_SEE_ALL_DEVICES: Loc =
    loc("滚动查看全部设备", "Scroll to see all devices");
pub(crate) const OPEN_CHARTS: Loc = loc("进入图表  →", "OPEN CHARTS  →");
pub(crate) const SCAN_DEVICES: Loc = loc("重新检测设备", "Rescan devices");
pub(crate) const CONNECT_MOVE_CONTINUE: Loc = loc(
    "连接并移动鼠标后即可继续。",
    "Connect and move a mouse to continue.",
);
pub(crate) const SELECT_TWO_DISTINCT: Loc = loc(
    "请选择两只不同的鼠标。",
    "Select two distinct mice to continue.",
);
pub(crate) const SELECT_A_MOUSE_TO_CONTINUE: Loc =
    loc("请选择一只鼠标。", "Select a mouse to continue.");
pub(crate) const TEST_MODE: Loc = loc("测试模式", "TEST MODE");
pub(crate) const RECORD_TRAJECTORY: Loc = loc(
    "记录移动轨迹、速度与报告时间间隔。",
    "Record trajectory, speed and report intervals.",
);
pub(crate) const MATCH_EACH_DPI: Loc = loc(
    "DPI 与鼠标当前设置一致，用于计算移动速度。",
    "Match each DPI to the mouse's current setting for accurate speed.",
);
pub(crate) const WINDOW_SHARED_GRAPHICS: Loc = loc(
    "当前窗口与共享图形预算最多同时监看三图。请先移除一图。",
    "The window and shared graphics budget admit three monitors. Remove one first.",
);
pub(crate) const SAVED_MONITOR_SELECTION: Loc = loc(
    "保存的监看选择超过三图准入上限，请调整监看选择。",
    "The saved monitor selection exceeds the three-chart limit. Adjust the selection.",
);
pub(crate) const PAUSE_S: Loc = loc("暂停 · S", "Pause · S");
pub(crate) const RESUME_S: Loc = loc("继续 · S", "Resume · S");
pub(crate) const OVERVIEW: Loc = loc("← 总览", "← Overview");
pub(crate) const SETUP: Loc = loc("设备配置 ↗", "Setup ↗");
pub(crate) const WORKSPACE: Loc = loc("工作区", "Workspace");
pub(crate) const OVERVIEW_PLAIN: Loc = loc("总览", "Overview");
pub(crate) const VIEWS: Loc = loc("视图", "Views");
pub(crate) const START_RECORDING: Loc = loc("开始记录", "Start recording");
pub(crate) const START_NEW_RECORDING: Loc = loc("开始新记录", "Start new recording");
pub(crate) const RESET_RECORDING: Loc = loc("重置记录", "Reset recording");
pub(crate) const RESET_CONFIRM: Loc = loc("确认清空当前记录？", "Clear this recording?");
pub(crate) const PAUSE_TO_ANALYZE: Loc = loc("暂停后可查看详情", "Pause to open details");
pub(crate) const EXPLORE_METRICS: Loc = loc("查看指标 ▾", "Explore metrics ▾");
pub(crate) const IMPORT_EXPORT: Loc = loc("数据导入与导出 ▾", "Import & export ▾");
pub(crate) const LIVE_CHARTS: Loc = loc("实时图表", "Live charts");
pub(crate) const MANAGE_CHARTS: Loc = loc("管理图表", "Manage charts");
pub(crate) const CHOOSE_UP_TO_3_SIDEBAR_CHARTS: Loc =
    loc("选择侧栏图表，最多 3 项", "Choose up to 3 sidebar charts");
pub(crate) const LIVE: Loc = loc("实时", "Live");
pub(crate) const UPDATING: Loc = loc("更新中", "Updating");
pub(crate) const TRAJECTORY: Loc = loc("移动轨迹", "Movement trajectory");
pub(crate) const PENDING: Loc = loc("处理中…", "Pending…");
pub(crate) const RECORDING_INTERRUPTED: Loc = loc("记录已中断", "Recording interrupted");
pub(crate) const VIEW_LATEST: Loc = loc("查看最新结果", "View latest");
pub(crate) const PROCESSING_FILE: Loc = loc("正在处理文件…", "Processing file…");
pub(crate) const RIGHT_CLICK_OR_ESC_TO_PAUSE: Loc =
    loc("右键或 Esc 暂停", "Right click or Esc to pause");
pub(crate) const DOUBLE_CLICK_A_CHART_TO_EXPLORE: Loc =
    loc("双击图表查看详情", "Double-click a chart to explore");
pub(crate) const DRAG_TO_PAN_SCROLL_TO_ZOOM: Loc =
    loc("拖动浏览 · 滚轮缩放", "Drag to pan · Scroll to zoom");
pub(crate) const CLICK_TRAJECTORY_START: Loc = loc(
    "点击轨迹开始新记录",
    "Click the trajectory to start a new capture",
);
pub(crate) const NEW_RECORDING_S: Loc = loc("开始新记录 · S", "New recording · S");
pub(crate) const SELECT_DEVICE: Loc = loc("选择设备", "Select device");
pub(crate) const REPORTS: Loc = loc("报告", "reports");
pub(crate) const PATH: Loc = loc("路径", "path");
pub(crate) const SPEED: Loc = loc("速度", "speed");
pub(crate) const WAITING_FOR_MOVEMENT: Loc = loc("等待鼠标移动", "Waiting for movement");
pub(crate) const READY_TO_CAPTURE: Loc = loc("准备记录轨迹", "Ready to capture");
pub(crate) const MOVE_MOUSE_SHOW: Loc = loc(
    "移动鼠标即可显示真实采样点",
    "Move the mouse to show captured samples",
);
pub(crate) const CLICK_CANVAS_PRESS: Loc = loc(
    "点击画布任意位置或按 S 从中心开始，移动鼠标绘制采样点",
    "Click the canvas or press S to start at the center, then move to draw samples",
);

pub(crate) const RECORDING_LIMIT_SETUP: Loc = loc(
    "单次录制上限：60 秒或 50 万条（双鼠标合计）。",
    "Single capture limit: 60 s or 500k samples across both mice.",
);
pub(crate) const RECORDING_LIMIT_WARNING: Loc = loc(
    "即将达到录制上限，可随时停止并导出。",
    "Approaching the recording limit. Stop and export whenever you are ready.",
);
pub(crate) const RECORDING_LIMIT_REACHED: Loc = loc(
    "已达到单次录制上限，录制已停止。可导出记录或按 S 开始新记录。",
    "The single-capture limit was reached and recording stopped. Export it or press S to start a new recording.",
);
pub(crate) const RECORDING_LIMIT_PROTECTION: Loc = loc(
    "已达到录制保护上限，最后一段数据可能未写入。",
    "The capture protection limit was reached; the final segment may not have been written.",
);

pub(crate) fn recording_status(
    locale: Locale,
    remaining: &str,
    events: &str,
    max_events: &str,
) -> String {
    tfmt!(
        locale,
        "剩余 {remaining} · {events}/{max_events}",
        "{remaining} left · {events}/{max_events}"
    )
}

pub(crate) const MODE_SINGLE: Loc = loc("单鼠标", "Single mouse");
pub(crate) const MODE_DUAL: Loc = loc("双鼠标对比", "Compare two mice");

/// Decorative section wordmark; English by design in every locale.
pub(crate) const SECTION_TITLE: &str = "PERFORMANCE";
