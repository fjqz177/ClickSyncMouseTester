use crate::chart::labels::Unit;
use crate::i18n::strings::shared;
use crate::i18n::{Locale, strings::detail as S};
use clicksync_chart::{
    Axis, Coordinate, Metric,
    analysis::detail::{DetailStatistics, HistogramStatistics, StatisticKind, StatisticUnit},
};

fn label(kind: StatisticKind, axis: Option<Axis>, locale: Locale) -> String {
    let name = locale.of(S::statistic(kind));
    match axis {
        Some(axis) => format!("{} {name}", if axis == Axis::X { "X" } else { "Y" }),
        None => name.into(),
    }
}

fn value(
    value: Option<clicksync_chart::analysis::detail::StatisticValue>,
    unit: StatisticUnit,
    locale: Locale,
) -> String {
    let Some(value) = value else {
        return "—".into();
    };
    let (display, symbol): (Option<Unit>, &'static str) = match unit {
        StatisticUnit::Number => (None, ""),
        StatisticUnit::Counts => (Some(Unit::Count), locale.of(shared::UNIT_COUNT)),
        StatisticUnit::Milliseconds => (Some(Unit::Milliseconds), "ms"),
        StatisticUnit::Hertz => (Some(Unit::Hertz), "Hz"),
        StatisticUnit::MetersPerSecond => (Some(Unit::MetersPerSecond), "m/s"),
        StatisticUnit::Percent => (Some(Unit::Percent), "%"),
    };
    let text = match value {
        clicksync_chart::analysis::detail::StatisticValue::Integer(value) => value.to_string(),
        clicksync_chart::analysis::detail::StatisticValue::Scalar(value) => {
            if !value.is_finite() {
                return "—".into();
            }
            display
                .unwrap_or(Unit::Count)
                .readout(Coordinate::Scalar(value))
        }
    };
    if symbol.is_empty() {
        text
    } else {
        format!("{text} {symbol}")
    }
}

pub(super) fn rows(
    statistics: &DetailStatistics,
    histogram: Option<HistogramStatistics>,
    metric: Metric,
    locale: Locale,
) -> Vec<(String, String)> {
    let mut rows: Vec<_> = statistics
        .rows
        .iter()
        .map(|row| {
            (
                label(row.kind, row.axis, locale),
                value(row.value, row.unit, locale),
            )
        })
        .collect();
    if let Some(histogram) = histogram {
        let unit = Unit::metric(metric);
        rows.push((
            label(StatisticKind::ModalRange, None, locale),
            format!(
                "{} {}",
                unit.histogram_range(metric, histogram.modal_bin, histogram.last),
                unit.symbol()
            ),
        ));
        rows.push((
            label(StatisticKind::ModalShare, None, locale),
            value(
                Some(clicksync_chart::analysis::detail::StatisticValue::Scalar(
                    histogram.modal_share,
                )),
                StatisticUnit::Percent,
                locale,
            ),
        ));
    }
    rows
}

pub(super) fn explanation(metric: Metric, histogram: bool, locale: Locale) -> Option<&'static str> {
    S::explanation(metric, histogram).map(|text| locale.of(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clicksync_chart::analysis::detail::StatisticValue;

    #[test]
    fn exact_integer_and_units_do_not_pass_through_float_conversion() {
        assert_eq!(
            value(
                Some(StatisticValue::Integer(9_007_199_254_740_993)),
                StatisticUnit::Counts,
                Locale::En,
            ),
            "9007199254740993 count"
        );
        assert_eq!(
            value(
                Some(StatisticValue::Integer(9_007_199_254_740_993)),
                StatisticUnit::Counts,
                Locale::Zh,
            ),
            format!("9007199254740993 {}", Locale::Zh.of(shared::UNIT_COUNT))
        );
        assert_eq!(
            value(
                Some(StatisticValue::Scalar(12.5)),
                StatisticUnit::MetersPerSecond,
                Locale::En,
            ),
            "12.5 m/s"
        );
        assert_eq!(value(None, StatisticUnit::Percent, Locale::Zh), "—");
        assert_eq!(
            label(StatisticKind::PeakAbsolute, Some(Axis::Y), Locale::Zh),
            format!(
                "Y {}",
                Locale::Zh.of(S::statistic(StatisticKind::PeakAbsolute))
            )
        );
        assert_eq!(
            label(StatisticKind::Mean, Some(Axis::X), Locale::En),
            "X Mean"
        );
    }

    #[test]
    fn every_statistic_has_text_in_both_languages() {
        const KINDS: [StatisticKind; 16] = [
            StatisticKind::Samples,
            StatisticKind::Mean,
            StatisticKind::StandardDeviation,
            StatisticKind::P05,
            StatisticKind::P95,
            StatisticKind::P99,
            StatisticKind::Maximum,
            StatisticKind::MeanAbsolute,
            StatisticKind::PeakAbsolute,
            StatisticKind::AbsoluteTravel,
            StatisticKind::Span,
            StatisticKind::PathLength,
            StatisticKind::Width,
            StatisticKind::Height,
            StatisticKind::ModalRange,
            StatisticKind::ModalShare,
        ];
        for kind in KINDS {
            let text = S::statistic(kind);
            assert!(!text.zh.is_empty(), "{kind:?} has no Chinese name");
            assert!(!text.en.is_empty(), "{kind:?} has no English name");
        }
    }
}
