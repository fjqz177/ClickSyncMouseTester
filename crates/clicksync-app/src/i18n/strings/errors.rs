//! Text for capture state and backend diagnostics.
//!
//! Diagnostics stay English on purpose: they are what a bug report quotes, and
//! a half-translated technical string is worse than none. Everything a person
//! reads as prose goes through a typed variant instead of a string lookup.

use crate::backend::CapturePhase;
use crate::i18n::strings::shared;
use crate::i18n::{Loc, loc};

/// Prose for a capture phase. Exhaustive, so a new phase cannot ship untranslated.
pub(crate) fn phase(phase: CapturePhase) -> Loc {
    match phase {
        CapturePhase::Empty => loc("就绪", "Empty"),
        CapturePhase::Collecting => loc("采集中", "Collecting"),
        CapturePhase::Paused => shared::PAUSED,
        CapturePhase::Stopped => loc("已停止", "Stopped"),
        CapturePhase::Draining => loc("正在收尾", "Draining"),
        CapturePhase::Faulted => loc("采集失败", "Faulted"),
    }
}

/// What a capture fault means to the person watching. Keyed by the typed fault,
/// never by the text the backend happened to produce.
pub(crate) const DEVICE_DISCONNECTED: Loc = loc(
    "鼠标连接已中断，请重新连接后开始新测量。",
    "Mouse connection interrupted. Reconnect it and start a new measurement.",
);
pub(crate) const QUEUE_OVERFLOW: Loc = loc(
    "采集队列溢出，本次数据不完整，请重新开始测量。",
    "The capture queue overflowed. This data is incomplete; start a new measurement.",
);
pub(crate) const INCOMPLETE: Loc = loc(
    "本次数据不完整，请重新开始测量。",
    "Capture data is incomplete; start a new measurement.",
);
pub(crate) const CAPTURE_FAILED: Loc = loc(
    "采集已停止，请重置后重新测量。",
    "Capture failed; reset and measure again.",
);

pub(crate) const RECORDING_STOPPED: Loc = loc(
    "鼠标连接已中断，记录已停止。重新连接并选择设备后，开始新记录。",
    "Mouse connection interrupted. Reconnect and select a device, then start a new recording.",
);

pub(crate) const RECONNECTED_INCOMPLETE: Loc = loc(
    "鼠标已重新连接，上次记录仍不完整。开始新记录以继续。",
    "Mouse reconnected. The previous recording is incomplete. Start a new recording to continue.",
);

pub(crate) const BANNER_INTERRUPTED: Loc = loc("采集中断：", "Capture interrupted:");
pub(crate) const BANNER_NOTICE: Loc = loc("采集提示：", "Capture notice:");

pub(crate) const WINDOW_INACTIVE: Loc = loc(
    "请先激活 ClickSync 窗口",
    "Activate the ClickSync window first",
);
pub(crate) const NO_MOUSE: Loc = loc("没有可用的鼠标设备", "No mouse device available");
pub(crate) const NEED_TWO_MICE: Loc = loc(
    "灵敏度匹配需要选择两只不同鼠标",
    "Sensitivity match needs two different mice",
);

pub(crate) const CAPTURE_NOT_STARTED: Loc =
    loc("采集未能开始，请重试", "Capture could not start; try again");
