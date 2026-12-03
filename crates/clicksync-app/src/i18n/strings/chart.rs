//! Labels drawn inside the plot: hover readout rows and render diagnostics.

use crate::i18n::{Loc, Locale, loc, tfmt};

pub(crate) const DATASET: Loc = loc("数据组", "Dataset");
pub(crate) const RANGE: Loc = loc("数值区间", "Value range");
pub(crate) const SHARE: Loc = loc("占比", "Share");
pub(crate) const REPORT: Loc = loc("报告序号", "Report");
pub(crate) const TIME: Loc = loc("时间", "Time");
pub(crate) const VALUE: Loc = loc("数值", "Value");

pub(crate) const LAYER_BUDGET: Loc = loc(
    "图表尺寸超出图层预算，请缩小窗口或减少比较组。",
    "Chart size exceeds the layer budget. Reduce the window size or comparison groups.",
);

pub(crate) fn pipeline(
    locale: Locale,
    data: u64,
    analysis: usize,
    layers: usize,
    gpu: u64,
) -> String {
    tfmt!(
        locale,
        "数据 {data} · 分析 {analysis} · 图层 {layers} · GPU {gpu}",
        "Data {data} · Analysis {analysis} · Layers {layers} · GPU {gpu}"
    )
}
