//! Localized strings for sensor angle calibration.

use crate::i18n::{Loc, Locale, loc, tfmt};

/// Decorative English section eyebrow; intentionally stays in English in both locales.
pub(crate) const SECTION_TITLE: &str = "ANGLE CALIBRATION";

pub(crate) const MOUSE_DISCONNECTED: Loc = loc(
    "当前鼠标已断开；点击继续，同一鼠标保留测量，更换鼠标将重新计数。",
    "Mouse disconnected. Click to resume; the same mouse retains its measurement, a different mouse starts fresh.",
);
pub(crate) const MEAN_CORRECTION_READY: Loc = loc(
    "平均补偿角已可用：结合笔间波动和左右差判断是否可重复；右键暂停。",
    "Mean correction is ready. Check stroke spread and left/right difference for repeatability; right click pauses.",
);
pub(crate) const MEAN_CORRECTION_RETAINED: Loc = loc(
    "平均补偿角已保留：点击继续；更换鼠标会重新计数，应用设置后请重置复测。",
    "Mean correction retained. Click to resume; a different mouse starts fresh. Reset after applying the setting.",
);
pub(crate) const DIFFERENT_MOUSE_SELECTED: Loc = loc(
    "已更换测量鼠标，正在重新计数；保持日常握姿自然横扫。",
    "A different mouse was selected. Measurement restarted; swipe naturally with your normal grip.",
);
pub(crate) const MEASURING: Loc = loc(
    "测量中：移动当前测量鼠标左右来回滑动至少 30 次。右键暂停。",
    "Measuring: move the current measurement mouse left and right at least 30 times. Right click pauses.",
);
pub(crate) const LOCKED_WAITING_FIRST: Loc = loc(
    "已锁定：等待任意鼠标产生第一条位移来开始测量。右键暂停。",
    "Locked and waiting for the first movement from any mouse to begin measuring. Right click pauses.",
);
pub(crate) const PAUSED: Loc = loc(
    "已暂停：点击继续；同一鼠标保留测量，更换鼠标将重新计数。",
    "Paused. Click to resume; the same mouse retains its measurement, a different mouse starts fresh.",
);
pub(crate) const MOUSE_CURRENTLY_AVAILABLE: Loc = loc(
    "未检测到可用鼠标，连接任意鼠标后再开始传感器角度校准。",
    "No mouse is currently available, so angle calibration cannot start.",
);
pub(crate) const CLICK_MEASUREMENT_FIELD: Loc = loc(
    "点击测量区域开始并锁定光标；锁定后移动任意鼠标开始测量。",
    "Click the measurement field to lock the cursor, then move any mouse to begin measuring.",
);
pub(crate) const FIND_YOUR_NATURAL_HORIZONTAL: Loc =
    loc("找到自然的水平线", "Find your natural horizontal");
pub(crate) const USE_NORMAL_GRIP: Loc = loc(
    "保持日常握姿，左右往返移动鼠标。",
    "Use your normal grip and move the mouse side to side.",
);
pub(crate) const MEAN_CORRECTION: Loc = loc("平均补偿角", "Mean correction");
pub(crate) const COPY_ANGLE: Loc = loc("复制角度", "Copy angle");
pub(crate) const RESET: Loc = loc("重新测量", "Restart");
pub(crate) const START_ROTATION_ZERO: Loc = loc(
    "初测前将旋转归零、关闭角度吸附并固定 DPI。核对驱动正负方向，应用后重置复测剩余偏角。",
    "Start with rotation at zero, angle snapping off and fixed DPI. Check your driver's sign convention; reset and remeasure after applying.",
);
pub(crate) const CONNECT_A_MOUSE_TO_BEGIN: Loc = loc("连接鼠标后开始", "Connect a mouse to begin");
pub(crate) const MOVE_THE_MOUSE_SIDE_TO_SIDE: Loc =
    loc("左右移动鼠标", "Move the mouse side to side");
pub(crate) const CLICK_HERE_TO_CALIBRATE: Loc = loc("点击这里开始校准", "Click here to calibrate");
pub(crate) const MAKE_30_SWIPES: Loc = loc(
    "自然横扫至少 30 次，弧线也可以参与测量。",
    "Make at least 30 natural swipes. Gentle arcs are welcome.",
);
pub(crate) const RIGHT_CLICK_ESC: Loc = loc(
    "右键或 Esc 暂停 · 点击继续",
    "Right click or Esc to pause · Click to resume",
);

pub(crate) const SWIPES: Loc = loc("往返进度", "Swipes");
pub(crate) const LR_DIFFERENCE: Loc = loc("左右差", "L/R difference");
pub(crate) const STROKE_SD: Loc = loc("笔间波动", "Stroke SD");

/// Why the accepted strokes are, or are not, a usable sample.
pub(crate) fn quality(reason: &str) -> Loc {
    match reason {
        "InsufficientProgress" => loc(
            "继续补充自然横扫；次数是最低采集量，不代表测量精度。",
            "Add more natural swipes. The count is a minimum sample size, not a precision guarantee.",
        ),
        "Imbalance" => loc(
            "左右两侧都需要足够的有效笔画。",
            "Both directions need enough accepted strokes.",
        ),
        "DirectionMismatch" => loc(
            "左右方向差较大，平均角只是折中，无法同时对齐两侧。",
            "Left and right directions differ. The mean is a compromise and cannot align both sides.",
        ),
        "HighDispersion" => loc(
            "每笔方向变化较大，单一角度的代表性有限；保持日常握姿复测。",
            "Stroke directions vary. One angle may not represent your motion; repeat with your normal grip.",
        ),
        "TooManyOutliers" => loc(
            "部分笔画方向不同；波动统计保留这些笔画，请检查握姿或动作幅度是否变化。",
            "Some strokes have different directions; they remain in the spread statistic. Check grip or range changes.",
        ),
        "HighRejection" => loc(
            "未采用的笔画较多；使用足够幅度的自然横扫，检查采集是否正常。",
            "Many strokes were rejected. Use sufficiently wide natural swipes and check capture.",
        ),
        "Good" => loc(
            "结合左右差与笔间波动判断重复性；笔间波动是方向内标准差，不是误差范围。",
            "Check L/R difference and stroke SD for repeatability. SD is within-direction variation, not an error bound.",
        ),
        _ => loc("正在记录自然横扫。", "Recording natural swipes."),
    }
}

pub(crate) fn stroke_counts(
    locale: Locale,
    accepted: usize,
    rejected: usize,
    message: &str,
) -> String {
    tfmt!(
        locale,
        "有效笔画 {accepted} · 未采用 {rejected} — {message}",
        "Accepted {accepted} · Rejected {rejected} — {message}"
    )
}

pub(crate) fn queue_overflow(locale: Locale, dropped: u64) -> String {
    tfmt!(
        locale,
        "采集队列曾溢出并丢弃 {dropped} 个包；当前结果可能被工具侧压力影响，建议重置后重测。",
        "The capture queue overflowed and dropped {dropped} packets. This result may be distorted by tool-side pressure, so reset and measure again."
    )
}

pub(crate) const RESULT_DISCONNECTED: Loc = loc(
    "鼠标连接已中断，本次结果不完整。请重新连接鼠标，重置后重新测量。",
    "Mouse connection interrupted. This result is incomplete. Reconnect the mouse, then reset and measure again.",
);

pub(crate) fn result_unreliable(locale: Locale, error: &str) -> String {
    tfmt!(
        locale,
        "采集失败或数据不完整，当前结果不可靠；请重置后重测。{error}",
        "Capture failed or data is incomplete. This result is not reliable; reset and measure again. {error}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reasons the chart crate can report today. A new one falls through to the
    /// catch-all until someone names it here, which this test makes visible.
    const REASONS: [&str; 7] = [
        "InsufficientProgress",
        "Imbalance",
        "DirectionMismatch",
        "HighDispersion",
        "TooManyOutliers",
        "HighRejection",
        "Good",
    ];

    #[test]
    fn every_quality_reason_has_its_own_message() {
        let mut seen = Vec::new();
        for reason in REASONS {
            let text = quality(reason);
            assert!(
                !seen.contains(&text),
                "{reason} repeats another reason's message"
            );
            seen.push(text);
        }
        assert!(!seen.contains(&quality("an-unlisted-reason")));
    }

    #[test]
    fn quality_messages_read_in_both_languages() {
        for reason in REASONS {
            let text = quality(reason);
            for locale in Locale::ALL {
                assert!(!locale.of(text).is_empty(), "{reason} has an empty half");
            }
        }
    }
}
