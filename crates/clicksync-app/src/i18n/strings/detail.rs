//! Localized strings for plot detail, statistics and file dialogs.

use crate::i18n::{Loc, Locale, loc, tfmt};

pub(crate) const PAUSE_TO_OPEN_DETAIL: Loc = loc(
    "请先暂停采集，再打开图表详情。",
    "Pause capture to open plot detail.",
);
pub(crate) const RANGE_INVALID: Loc = loc(
    "范围需要有效的非负起点和不小于起点的终点。",
    "Use a non-negative start and an end at or after the start.",
);
pub(crate) const ENTER_A_VALID_TIME_RANGE: Loc =
    loc("请输入有效的时间范围。", "Enter a valid time range.");
pub(crate) const DISTRIBUTION: Loc = loc("分布", "Distribution");
pub(crate) const VIEW_CURVE: Loc = loc("曲线", "Curve");

pub(crate) const LAYER_LINES: Loc = loc("连线", "Lines");
pub(crate) const LAYER_STEMS: Loc = loc("采样线", "Stems");
pub(crate) const LAYER_TREND: Loc = loc("趋势线", "Trend");
pub(crate) const LAYER_GAPS: Loc = loc("标记缺口", "Gaps");

pub(crate) const GROUP_MOTION: Loc = loc("移动与速度", "Motion & speed");
pub(crate) const GROUP_TIMING: Loc = loc("采样与计数", "Timing & counts");
pub(crate) const GROUP_OTHER: Loc = loc("其他指标", "Other metrics");

pub(crate) const FILE_IMPORT: Loc = loc("导入数据 JSON…", "Import data JSON…");
pub(crate) const FILE_COMPARE: Loc = loc("导入比较数据 JSON…", "Import comparison JSON…");
pub(crate) const FILE_EXPORT: Loc = loc("导出完整数据 JSON…", "Export full data JSON…");

pub(crate) fn file_export_named(locale: Locale, name: &str) -> String {
    tfmt!(
        locale,
        "导出完整数据 JSON ({name})…",
        "Export full data JSON ({name})…"
    )
}

pub(crate) fn statistic(kind: clicksync_chart::analysis::detail::StatisticKind) -> Loc {
    use clicksync_chart::analysis::detail::StatisticKind as K;
    match kind {
        K::Samples => loc("有效样本数", "Valid samples"),
        K::Mean => loc("均值", "Mean"),
        K::StandardDeviation => loc("标准差", "Std. deviation"),
        K::P05 => loc("P5", "P5"),
        K::P95 => loc("P95", "P95"),
        K::P99 => loc("P99", "P99"),
        K::Maximum => loc("最大值", "Maximum"),
        K::MeanAbsolute => loc("平均绝对值", "Mean absolute"),
        K::PeakAbsolute => loc("绝对峰值", "Absolute peak"),
        K::AbsoluteTravel => loc("轴向总路程", "Axis travel"),
        K::Span => loc("坐标跨度", "Coordinate span"),
        K::PathLength => loc("累计路程", "Total travel"),
        K::Width => loc("横向覆盖", "X coverage"),
        K::Height => loc("纵向覆盖", "Y coverage"),
        K::ModalRange => loc("最高柱区间", "Modal bin"),
        K::ModalShare => loc("最高柱占比", "Modal share"),
    }
}

/// One line explaining what a statistic summarizes, when the name is not enough.
pub(crate) fn explanation(metric: clicksync_chart::Metric, histogram: bool) -> Option<Loc> {
    use clicksync_chart::Metric;
    if histogram {
        return Some(loc(
            "按样本值统计，不使用柱高。",
            "Summarizes sample values, not bar heights.",
        ));
    }
    match metric {
        Metric::Trajectory | Metric::PathLength => Some(loc(
            "路程累加所选报告的位移。",
            "Travel sums selected report deltas.",
        )),
        Metric::Velocity(_) | Metric::VelocityMagnitude | Metric::PathSpeed => Some(loc(
            "按滤波后的样本统计，非时长加权。",
            "Filtered samples; not time-weighted.",
        )),
        Metric::IntervalTrend | Metric::Frequency | Metric::CountTrend(_) => {
            Some(loc("统计平滑后的样本。", "Summarizes smoothed samples."))
        }
        Metric::RawFrequency => Some(loc(
            "逐报告 Hz 的均值，并非整体报告率。",
            "Mean per-report Hz, not the overall report rate.",
        )),
        Metric::Count(_) | Metric::DeltaMagnitude | Metric::Cumulative(_) | Metric::Interval => {
            None
        }
    }
}
pub(crate) const CAPTURE_TIME: Loc = loc("采集时间", "Capture time");
pub(crate) const SESSION_TIME: Loc = loc("会话时间", "Session time");
pub(crate) const FROM: Loc = loc("从", "From");
pub(crate) const TO: Loc = loc("至", "To");
pub(crate) const RESET_RANGE: Loc = loc("重置范围", "Reset range");
pub(crate) const USE_CURRENT_VIEW: Loc = loc("应用当前视野", "Use current view");
pub(crate) const GAP_TARGET: Loc = loc("缺口目标", "Gap target");
pub(crate) const SHARE: Loc = loc("占比 %", "Share %");
pub(crate) const LOCK_BINS: Loc = loc("锁定分箱", "Lock bins");
pub(crate) const PREPARING_PLOT: Loc = loc("正在准备图表…", "Preparing plot…");
pub(crate) const LAYERS_VIEW: Loc = loc("图层与视野", "Layers & view");
pub(crate) const HINT_PAN_ZOOM: Loc = loc(
    "拖动平移 · 滚轮缩放 · 双击复原\nEsc 返回总览",
    "Drag to pan · Scroll to zoom · Double-click to reset\nEsc to overview",
);
pub(crate) const HINT_PAN_ZOOM_AXES: Loc = loc(
    "拖动平移 · 滚轮缩放 · 双击复原\nShift + 拖动：框选范围 · Esc 返回",
    "Drag to pan · Scroll to zoom · Double-click to reset\nShift + drag: select range · Esc to overview",
);
pub(crate) const WINDOW_GAPS: Loc = loc("当前窗口缺口", "Window gaps");
pub(crate) const GAP_COUNT: Loc = loc("缺口数量", "Gap count");
pub(crate) const MEAN_INTERVAL: Loc = loc("平均间隔", "Mean interval");
pub(crate) const STATISTICS: Loc = loc("统计", "Statistics");
pub(crate) const COPY_SHORT: Loc = loc("复制", "Copy");
pub(crate) const CALCULATING: Loc = loc("正在计算…", "Calculating…");
pub(crate) const NO_VALID_SAMPLES_IN_THIS_RANGE: Loc =
    loc("此范围暂无有效样本", "No valid samples in this range");
pub(crate) const SELECTED_TIME_RANGE: Loc = loc("所选时间范围", "Selected time range");
pub(crate) const FULL_CAPTURE: Loc = loc("全部采集数据", "Full capture");
pub(crate) const EXPORT_DATASET_RECORDS: Loc = loc(
    "导出所选数据组的全部记录，不受时间范围限制。",
    "Exports all records of the selected dataset, independent of the time range.",
);
pub(crate) const DATASET_FOR_STATISTICS_EXPORT: Loc =
    loc("统计与导出使用的数据组", "Dataset for statistics & export");
pub(crate) const REMOVE: Loc = loc("移除", "Remove");
pub(crate) const REPLACE_COMPARISON_GROUP: Loc = loc(
    "比较组已满。替换最早导入的一组？",
    "Comparison slots are full. Replace the oldest import?",
);
pub(crate) const REPLACE: Loc = loc("替换", "Replace");
pub(crate) const CANCEL: Loc = loc("取消", "Cancel");
pub(crate) const EXPORTED: Loc = loc("已导出", "Exported");
pub(crate) const THIS_DATASET_IS_ALREADY_PRESENT: Loc =
    loc("该数据组已存在。", "This dataset is already present.");
pub(crate) const RANGE_BASIS_MISMATCH: Loc = loc(
    "这个范围在另一时间基准中无法保持同一组报告。请清除范围后切换。",
    "This range cannot keep the same reports in the other time basis. Clear the range first.",
);
