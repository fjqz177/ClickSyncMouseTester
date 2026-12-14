//! Localized strings for sensitivity match.

use crate::i18n::{Loc, loc};

pub(crate) const SETUP_GUIDE: Loc = loc(
    "绑定两只鼠标并填写目标 DPI，下一步同步滑动测算推荐值。",
    "Bind both mice and enter target DPI, then move them together to calculate.",
);
pub(crate) const CHECKING: Loc = loc("正在检测…", "Checking…");
pub(crate) const WAITING: Loc = loc("等待移动…", "Waiting…");
pub(crate) const UNBIND: Loc = loc("解除绑定", "Unbind");
pub(crate) const RETRY: Loc = loc("重试绑定", "Retry");
pub(crate) const REBIND: Loc = loc("重新绑定", "Rebind");
pub(crate) const BIND: Loc = loc("绑定", "Bind");
pub(crate) const CHECKING_AVAILABLE_MICE: Loc =
    loc("正在检测可用鼠标…", "Checking available mice…");
pub(crate) const MOVE_ONLY_REFERENCE: Loc = loc(
    "请只移动被复制鼠标，自动完成绑定",
    "Move only the reference mouse to bind it.",
);
pub(crate) const MOVE_ONLY_TARGET: Loc = loc(
    "请只移动目标鼠标，自动完成绑定",
    "Move only the target mouse to bind it.",
);
pub(crate) const CONNECT_MOUSE: Loc = loc(
    "连接鼠标后，点击重新绑定并移动这只鼠标",
    "Connect the mouse, then click Rebind and move it.",
);
pub(crate) const CLICK_BIND: Loc = loc(
    "点击绑定，再移动这只鼠标",
    "Click Bind, then move this mouse.",
);
pub(crate) const NOT_BOUND: Loc = loc("未绑定", "Not bound");
pub(crate) const REFERENCE_MOUSE: Loc = loc("被复制鼠标", "Reference mouse");
pub(crate) const TARGET_MOUSE: Loc = loc("目标鼠标", "Target mouse");
pub(crate) const REBIND_REQUIRED: Loc = loc("需要重新绑定", "Rebind required");
pub(crate) const TARGET_MOUSE_CURRENT_DPI: Loc =
    loc("目标鼠标当前 DPI", "Target mouse current DPI");
pub(crate) const N_50_50000_WHOLE_NUMBER: Loc = loc("50–50000 · 整数", "50–50000 · Whole number");
pub(crate) const NEXT: Loc = loc("下一步", "NEXT");
pub(crate) const STAGE_PREPARING: Loc = loc("准备", "Preparing");
pub(crate) const STAGE_FINISHING: Loc = loc("分析", "Analysing");
pub(crate) const RESULT_EXPIRED: Loc = loc(
    "结果已过期，重新绑定后再使用。",
    "Result expired. Bind the devices again.",
);
pub(crate) const SET_TARGET_DPI: Loc = loc(
    "将目标鼠标设为此 DPI，匹配相同平移下的灵敏度。",
    "Set the target to this DPI to match translation sensitivity.",
);
pub(crate) const HOLD_BOTH_MICE: Loc = loc(
    "先贴稳两只鼠标，提示变化后开始移动。",
    "Hold both mice together. Wait for the move prompt.",
);
pub(crate) const MOVEMENT_COMPLETE: Loc = loc("移动已完成。", "Movement complete.");
pub(crate) const HOLD_BOTH_MOVE_RIGHT: Loc = loc(
    "并排贴稳，保持朝向，一起向右移动。",
    "Hold both mice together. Keep their heading and move right.",
);
pub(crate) const RECOMMENDED: Loc = loc("推荐", "Recommended");
pub(crate) const MEASUREMENT_STATUS: Loc = loc("测量状态", "Measurement status");
pub(crate) const MEASUREMENT_PROGRESS: Loc = loc("测量进度", "Measurement progress");
pub(crate) const SWIPE_DISTANCE: Loc = loc("移动距离", "Swipe distance");
pub(crate) const SCALE: Loc = loc("调整倍率", "Scale");
pub(crate) const MEASUREMENT_COMPLETE: Loc = loc("测量完成", "Measurement complete");
pub(crate) const REMEASURE_REQUIRED: Loc = loc("需要重新测量", "Re-measure needed");
pub(crate) const PRESS_S_THEN_MOVE: Loc = loc(
    "按下\"S\"或点击开始，两只鼠标一起移动。",
    "Press \"S\" or click Start, then move both mice together.",
);
pub(crate) const REBIND_PENDING: Loc = loc("待重新绑定", "Rebind pending");
pub(crate) const NOT_CONNECTED: Loc = loc("等待绑定", "Not connected");
pub(crate) const MOTION_RECEIVED: Loc = loc("已收到运动", "Motion received");
pub(crate) const WAITING_FOR_MOTION: Loc = loc("等待运动", "Waiting for motion");
pub(crate) const DISTANCE_ESTIMATED_FROM_TARGET_DPI: Loc =
    loc("距离按目标 DPI 估算", "Distance estimated from target DPI");
pub(crate) const DISTANCE_ESTIMATED_TARGET: Loc = loc(
    "距离按目标 DPI 估算 · 避免相互滑动或转动",
    "Distance estimated from target DPI · Avoid slipping or twisting",
);
pub(crate) const DEVICES_DPI: Loc = loc("← 设备与 DPI", "← Devices & DPI");

/// Painted into the guide canvas as oversized wordmarks.
pub(crate) const GUIDE_SOURCE: &str = "SOURCE";
pub(crate) const GUIDE_TARGET: &str = "TARGET";
pub(crate) const MEASURE_AGAIN: Loc = loc("再次测量", "Measure again");
pub(crate) const COPY_DPI: Loc = loc("复制 DPI", "Copy DPI");
pub(crate) const CANCEL: Loc = loc("取消测量", "Cancel measurement");
pub(crate) const COMPLETE: Loc = loc("完成测量", "Complete");
pub(crate) const START_S: Loc = loc("开始测量 · S", "Start · S");

pub(crate) const BIND_NO_OTHER_MOUSE: Loc = loc(
    "未检测到另一只鼠标，请连接后重试",
    "No other mouse found. Connect another mouse and retry.",
);
pub(crate) const BIND_NO_MOUSE: Loc = loc(
    "未检测到可绑定的鼠标，请连接后重试",
    "No mouse found. Connect a mouse and retry.",
);
pub(crate) const BIND_NO_MOVEMENT: Loc = loc(
    "未检测到鼠标移动，请点击重试",
    "No movement detected. Click Retry to bind.",
);
pub(crate) const BIND_DISCONNECTED: Loc = loc(
    "鼠标已断开，请连接后重试",
    "Mouse disconnected. Reconnect it and retry.",
);
pub(crate) const BIND_CANCELLED: Loc = loc(
    "绑定已取消，请点击重试",
    "Binding cancelled. Click Retry to bind.",
);

pub(crate) const REBIND_REFERENCE: Loc = loc(
    "被复制鼠标需要重新绑定。",
    "Bind the reference mouse again.",
);
pub(crate) const REBIND_TARGET: Loc = loc(
    "请重新绑定目标鼠标，并填写当前 DPI。",
    "Bind the target mouse again and enter its current DPI.",
);
pub(crate) const REBIND_BOTH: Loc = loc(
    "请重新绑定两只鼠标，并填写目标鼠标当前 DPI。",
    "Bind both mice again and enter the target mouse's current DPI.",
);

pub(crate) const CAPTURE_INCOMPLETE: Loc = loc(
    "采集失败或数据不完整，请重置后重新测量。",
    "Capture failed or data is incomplete. Reset and measure again.",
);

pub(crate) const FAILURE_TIMEOUT: Loc =
    loc("测量超时，请重试。", "Measurement timed out. Try again.");
pub(crate) const FAILURE_TOO_FAST: Loc = loc(
    "移动过快，请放慢一点。",
    "Movement was too fast. Slow down.",
);
pub(crate) const FAILURE_INSUFFICIENT: Loc = loc(
    "有效数据太少。贴稳后以适中速度重试。",
    "Too little usable data. Hold both mice together and retry at a moderate speed.",
);
pub(crate) const FAILURE_DIRECTION: Loc = loc(
    "两只鼠标移动角度差距较大。",
    "The mice moved at different angles.",
);
pub(crate) const FAILURE_PATH: Loc = loc(
    "两只鼠标的轨迹形态不一致。",
    "The mice followed different path shapes.",
);
pub(crate) const FAILURE_SCALE: Loc = loc(
    "前后段比例不一致。贴稳两只鼠标后重试。",
    "The scale changed during the swipe. Hold both mice together and retry.",
);
pub(crate) const FAILURE_INVALID: Loc = loc(
    "输入时间或计数异常，请重新测量。",
    "Invalid input. Please measure again.",
);
pub(crate) const FAILURE_UNSYNCHRONIZED: Loc =
    loc("两只鼠标不同步。", "The mice were not synchronized.");
