//! Metric names. Indexed table because chart slots address metrics by position.

use crate::i18n::{Loc, loc};
use clicksync_chart::{Axis, Metric};

pub const METRICS: [(Metric, Loc); 20] = [
    (Metric::Count(Axis::X), loc("X 计数", "X counts")),
    (Metric::Count(Axis::Y), loc("Y 计数", "Y counts")),
    (Metric::DeltaMagnitude, loc("位移大小", "Delta magnitude")),
    (Metric::CountTrend(Axis::X), loc("X 趋势", "X trend")),
    (Metric::CountTrend(Axis::Y), loc("Y 趋势", "Y trend")),
    (Metric::Interval, loc("报告时间间隔", "Report interval")),
    (Metric::RawFrequency, loc("原始频率", "Raw frequency")),
    (Metric::IntervalTrend, loc("间隔趋势", "Interval trend")),
    (Metric::Frequency, loc("报告频率", "Report frequency")),
    (Metric::Cumulative(Axis::X), loc("X 累计", "X cumulative")),
    (Metric::Cumulative(Axis::Y), loc("Y 累计", "Y cumulative")),
    (Metric::Trajectory, loc("轨迹", "Trajectory")),
    (Metric::PathLength, loc("路径长度", "Path length")),
    (Metric::Velocity(Axis::X), loc("X 速度", "X velocity")),
    (Metric::Velocity(Axis::Y), loc("Y 速度", "Y velocity")),
    (
        Metric::VelocityMagnitude,
        loc("速度大小", "Velocity magnitude"),
    ),
    (Metric::PathSpeed, loc("路径速度", "Path speed")),
    (Metric::Count(Axis::X), loc("XY 计数", "XY counts")),
    (Metric::Cumulative(Axis::X), loc("XY 累计", "XY cumulative")),
    (Metric::Velocity(Axis::X), loc("XY 速度", "XY velocity")),
];
