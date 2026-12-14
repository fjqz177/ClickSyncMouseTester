use crate::i18n::strings::calibration as S;
use crate::i18n::strings::shared;

use super::*;
use clicksync_chart::analysis::calibration::CalibrationFrame;

type Submission = (u64, u64, u64, crate::backend::CapturePhase, bool);

#[derive(Default)]
pub(super) struct CalibrationPage {
    pub frame: Option<Arc<CalibrationFrame>>,
    pub rearm_pending: bool,
    pub disconnected: bool,
    device: Option<u32>,
    device_changed: bool,
    copied_angle: Option<f64>,
    pub(super) guide: Option<gpui::Entity<motion_guide::MotionGuide>>,
    submitted: Option<Submission>,
    view: Rc<RefCell<TraceView>>,
}

#[derive(Default)]
struct TraceView {
    current: Option<[f64; 3]>,
    drawn: Option<std::time::Instant>,
}

impl TraceView {
    fn update(
        &mut self,
        target: [f64; 3],
        locked: bool,
        now: std::time::Instant,
    ) -> ([f64; 3], bool) {
        let current = self.current.get_or_insert(target);
        let elapsed = self.drawn.replace(now).map_or(0.0, |drawn| {
            now.saturating_duration_since(drawn).as_secs_f64()
        });
        // Preserve the 60 Hz response while advancing by elapsed display time.
        let factor: f64 = if locked { 0.18 } else { 0.24 };
        let factor = -(elapsed * 60.0 * (1.0 - factor).ln()).exp_m1();
        for i in 0..3 {
            current[i] += (target[i] - current[i]) * factor;
        }
        let active = (target[0] - current[0]).abs() >= 0.15
            || (target[1] - current[1]).abs() >= 0.15
            || (target[2] - current[2]).abs() >= 0.002;
        if !active {
            *current = target;
        }
        (*current, active)
    }
}

impl CalibrationPage {
    pub(super) fn accepts_device(&self, device: Option<u32>) -> bool {
        self.device.is_none() || self.device == device
    }

    pub(super) fn observe_device(&mut self, device: u32) {
        self.device_changed = self.device.is_some_and(|previous| previous != device);
        if self.device_changed {
            self.frame = None;
            self.copied_angle = None;
            self.view = Rc::default();
        }
        self.device = Some(device);
    }
    pub(super) fn now(&self) -> f64 {
        crate::capture_lock::now_ms()
    }
    pub fn should_submit(
        &mut self,
        prefix: &crate::backend::SessionPrefix,
        reset: u64,
        locked: bool,
    ) -> bool {
        let key = (
            prefix.generation,
            reset,
            prefix.received_sequence,
            prefix.phase,
            locked,
        );
        if self.submitted == Some(key) {
            return false;
        }
        self.submitted = Some(key);
        true
    }
}

impl GpuiHost {
    pub(super) fn pump_calibration_motion(&mut self) -> bool {
        if !self.calibration.rearm_pending
            || !self.lock.locked()
            || self.runtime.borrow().pending_action().is_some()
        {
            return false;
        }
        let runtime = self.runtime.clone();
        if let Some(prefix) = runtime
            .borrow()
            .backend
            .as_ref()
            .and_then(|b| b.latest_prefix())
        {
            if matches!(
                prefix.phase,
                crate::backend::CapturePhase::Collecting | crate::backend::CapturePhase::Draining
            ) {
                return false;
            }
            if prefix
                .datasets
                .iter()
                .any(|(_, snapshot)| snapshot.event_count() > 0)
                && self.domain_frame.as_ref().is_none_or(|frame| {
                    frame.generation != prefix.generation
                        || frame.reset != self.domain_reset
                        || frame.received_sequence != prefix.received_sequence
                        || frame.calibration.locked
                })
            {
                return false;
            }
        }
        self.calibration.rearm_pending = false;
        if let Some(backend) = &runtime.borrow().backend {
            backend.set_capture_permitted(true);
        }
        match runtime
            .borrow_mut()
            .observe_motion(self.receiver, None, true, None)
        {
            Ok(_) => self.control_error = None,
            Err(error) => {
                self.lock.release();
                self.control_error = Some(Issue::Diagnostic(error));
            }
        }
        self.observe_capture();
        true
    }
    pub(super) fn calibration_status(&mut self, status: &crate::backend::AppStatus) -> bool {
        let removed = self.business_input.first.is_some_and(|first| {
            !status
                .devices
                .iter()
                .any(|device| device.key == first.device_key)
        });
        if removed {
            self.calibration.disconnected = true;
            self.capture_command("pause");
            return true;
        }
        false
    }
    fn can_reset_calibration(&self) -> bool {
        self.runtime.borrow().pending_action().is_none()
            && (self.lock.locked()
                || self
                    .calibration
                    .frame
                    .as_ref()
                    .is_some_and(|frame| frame.has_data)
                || self.calibration.disconnected)
    }

    pub(super) fn reset_calibration(&mut self) {
        self.lock.release();
        self.runtime.borrow_mut().cancel_motion();
        self.page_generation = self.runtime.borrow_mut().request_page_reset();
        self.backend_error = None;
        self.domain_reset += 1;
        self.domain_frame = None;
        self.calibration = CalibrationPage::default();
        self.business_input = business_input::BusinessInput::default();
        self.selected.clear();
        self.selection_initialized = true;
    }
    pub(super) fn copy_calibration(&self, cx: &mut gpui::App) {
        if let Some(angle) = self
            .calibration
            .frame
            .as_ref()
            .and_then(|frame| frame.recommended_angle)
        {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!("{angle:.1}")));
        }
    }
    pub(super) fn calibration_hint(&self) -> &'static str {
        let frame = self.calibration.frame.as_deref();
        if self.calibration.disconnected {
            return self.t(S::MOUSE_DISCONNECTED);
        }
        if frame.is_some_and(|frame| frame.recommended_angle.is_some()) {
            return if self.lock.locked() {
                self.t(S::MEAN_CORRECTION_READY)
            } else {
                self.t(S::MEAN_CORRECTION_RETAINED)
            };
        }
        if self.lock.locked() {
            if self.calibration.device_changed {
                return self.t(S::DIFFERENT_MOUSE_SELECTED);
            }
            if frame.is_some_and(|frame| frame.has_data) || self.business_input.first.is_some() {
                self.t(S::MEASURING)
            } else {
                self.t(S::LOCKED_WAITING_FIRST)
            }
        } else if frame.is_some_and(|frame| frame.has_data) {
            self.t(S::PAUSED)
        } else if self
            .runtime
            .borrow()
            .status()
            .is_none_or(|status| status.devices.is_empty())
        {
            self.t(S::MOUSE_CURRENTLY_AVAILABLE)
        } else {
            self.t(S::CLICK_MEASUREMENT_FIELD)
        }
    }
    fn calibration_quality(&self) -> String {
        if let Some(quality) = capture_quality(
            self.runtime
                .borrow()
                .status()
                .filter(|status| status.generation >= self.page_generation)
                .as_ref(),
            self.locale(),
        ) {
            return quality;
        }
        let Some(frame) = self
            .calibration
            .frame
            .as_ref()
            .filter(|frame| frame.has_data)
        else {
            return String::new();
        };
        let message = self.t(S::quality(frame.quality_reason));
        S::stroke_counts(
            self.locale(),
            frame.accepted_strokes,
            frame.rejected_strokes,
            message,
        )
    }
    pub(super) fn render_calibration(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let palette = design::Palette::for_theme(self.settings.dark);
        let compact = super::viewport::Viewport::of(window).compact();
        let frame = self.calibration.frame.clone();
        let recommended = frame.as_ref().and_then(|frame| frame.recommended_angle);
        let header = div()
            .grid()
            .grid_cols(3)
            .items_center()
            .gap(px(24.0))
            .py(px(if compact { 16.0 } else { 22.0 }))
            .flex_shrink_0()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .font_family(design::DISPLAY_FONT)
                            .text_size(px(11.0))
                            .text_color(rgb(palette.muted))
                            .child(S::SECTION_TITLE),
                    )
                    .child(
                        div()
                            .text_size(px(26.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(self.t(S::FIND_YOUR_NATURAL_HORIZONTAL)),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(rgb(palette.muted))
                            .child(self.t(S::USE_NORMAL_GRIP)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .items_center()
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(rgb(palette.muted))
                            .child(self.t(S::MEAN_CORRECTION)),
                    )
                    .child(
                        div()
                            .font_family(design::DISPLAY_FONT)
                            .text_size(px(38.0))
                            .line_height(px(44.0))
                            .child(recommended.map_or("—".into(), |angle| format!("{angle:.1}°"))),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(24.0))
                    .child(
                        design::button(
                            "calibration-copy",
                            if recommended.is_some() && self.calibration.copied_angle == recommended
                            {
                                self.t(shared::COPIED)
                            } else {
                                self.t(S::COPY_ANGLE)
                            },
                            palette,
                            self.settings.locale,
                            recommended.is_some(),
                            recommended.is_some(),
                        )
                        .on_click(cx.listener(|host, _, _, cx| {
                            host.copy_calibration(cx);
                            host.calibration.copied_angle = host
                                .calibration
                                .frame
                                .as_ref()
                                .and_then(|frame| frame.recommended_angle);
                            cx.notify();
                        })),
                    )
                    .child(
                        design::button(
                            "calibration-reset",
                            self.t(S::RESET),
                            palette,
                            self.settings.locale,
                            false,
                            self.can_reset_calibration(),
                        )
                        .on_click(cx.listener(|host, _, _, cx| {
                            if host.can_reset_calibration() {
                                host.reset_calibration();
                                cx.notify();
                            }
                        })),
                    ),
            );
        let mut stats = div()
            .grid()
            .grid_cols(3)
            .items_center()
            .gap(px(24.0))
            .px(px(48.0))
            .whitespace_nowrap()
            .py(px(16.0))
            .border_b_1()
            .border_color(rgb(palette.hairline));
        for (label, value) in [
            (
                S::SWIPES,
                format!("{} / 30", frame.as_ref().map_or(0, |f| f.swipe_count)),
            ),
            (
                S::LR_DIFFERENCE,
                frame
                    .as_ref()
                    .and_then(|f| f.direction_difference_degrees)
                    .map_or("--".into(), |v| format!("{v:.1}°")),
            ),
            (
                S::STROKE_SD,
                frame
                    .as_ref()
                    .and_then(|f| f.stroke_spread_degrees)
                    .map_or("--".into(), |v| format!("{v:.1}°")),
            ),
        ] {
            stats = stats.child(
                div()
                    .flex()
                    .justify_center()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(13.0))
                            .text_color(rgb(palette.muted))
                            .child(self.t(label)),
                    )
                    .child(
                        div()
                            .w(px(96.0))
                            .flex_shrink_0()
                            .font(design::tabular_display_font())
                            .text_size(px(18.0))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(value),
                    ),
            );
        }
        let traces = frame.clone();
        let view = self.calibration.view.clone();
        let locked = self.lock.locked();
        let prepaint = frame.clone();
        let trace = canvas(
            move |bounds, window, _| {
                let target = trace_target(
                    prepaint.as_deref(),
                    f64::from(f32::from(bounds.size.width)),
                    f64::from(f32::from(bounds.size.height)),
                );
                let (view, active) =
                    view.borrow_mut()
                        .update(target, locked, std::time::Instant::now());
                if active {
                    window.request_animation_frame();
                }
                view
            },
            move |bounds, view, window, _| {
                let Some(frame) = &traces else { return };
                window.with_content_mask(Some(gpui::ContentMask { bounds }), |window| {
                    for stroke in &frame.traces {
                        if stroke.points.len() < 2 {
                            continue;
                        }
                        let mut path = gpui::PathBuilder::stroke(px(1.65));
                        for (i, p) in stroke.points.iter().enumerate() {
                            let point = gpui::point(
                                bounds.center().x + px(((p[0] - view[0]) * view[2]) as f32),
                                bounds.center().y + px(((p[1] - view[1]) * view[2]) as f32),
                            );
                            if i == 0 {
                                path.move_to(point);
                            } else {
                                path.line_to(point);
                            }
                        }
                        if let Ok(path) = path.build() {
                            window.paint_path(
                                path,
                                gpui::rgba(
                                    ((if stroke.current {
                                        palette.text
                                    } else {
                                        palette.muted
                                    }) << 8)
                                        | if stroke.current { 140 } else { 56 },
                                ),
                            );
                        }
                    }
                });
            },
        )
        .w_full()
        .flex_1();
        let empty = frame.as_ref().is_none_or(|frame| !frame.has_data);
        let available = self
            .runtime
            .borrow()
            .status()
            .is_some_and(|status| !status.devices.is_empty());
        let guide = self
            .calibration
            .guide
            .get_or_insert_with(|| cx.new(|_| motion_guide::MotionGuide::new(false, palette)))
            .clone();
        guide.update(cx, |guide, cx| {
            if guide.palette.background != palette.background {
                guide.palette = palette;
                cx.notify();
            }
        });
        let quality = self.calibration_quality();
        let surface = div()
            .id("calibration-field")
            .relative()
            .bg(rgb(palette.panel))
            .rounded(px(12.0))
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(if compact { 240.0 } else { 320.0 }))
            .px(px(16.0))
            .pt(px(14.0))
            .pb(px(16.0))
            .cursor(gpui::CursorStyle::Crosshair)
            .child(
                div()
                    .text_size(px(13.0))
                    .text_color(rgb(palette.muted))
                    .child(self.calibration_hint()),
            )
            .when(!quality.is_empty(), |surface| {
                surface.child(
                    div()
                        .mt(px(6.0))
                        .text_size(px(12.0))
                        .text_color(rgb(palette.muted))
                        .child(quality),
                )
            })
            .child(div().h(px(10.0)).flex_shrink_0())
            .child(trace)
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(12.0))
                    .text_color(rgb(palette.muted))
                    .child(self.t(S::START_ROTATION_ZERO)),
            )
            .when(empty, |surface| {
                surface.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(10.0))
                        .child(guide)
                        .child(
                            div()
                                .text_size(px(22.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(if !available {
                                    self.t(S::CONNECT_A_MOUSE_TO_BEGIN)
                                } else if locked {
                                    self.t(S::MOVE_THE_MOUSE_SIDE_TO_SIDE)
                                } else {
                                    self.t(S::CLICK_HERE_TO_CALIBRATE)
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(rgb(palette.muted))
                                .child(self.t(S::MAKE_30_SWIPES)),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(rgb(palette.muted))
                                .child(self.t(S::RIGHT_CLICK_ESC)),
                        ),
                )
            })
            .on_click(cx.listener(|host, _, window, cx| {
                host.focus.focus(window);
                host.begin_calibration_motion();
                cx.notify();
            }))
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(|host, _, _, cx| {
                    if host.lock.locked() {
                        host.capture_command("pause");
                        cx.notify();
                    }
                }),
            );
        #[cfg(feature = "ui-restoration-probe")]
        let surface = surface.child(super::probe::control_bounds(self.probe_bottom.clone()));
        div()
            .id("calibration-page")
            .size_full()
            .flex()
            .flex_col()
            .font(design::ui_font())
            .bg(rgb(palette.background))
            .text_color(rgb(palette.text))
            .px(px(32.0))
            .pb(px(20.0))
            .child(header)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .rounded(px(12.0))
                    .overflow_hidden()
                    .border_1()
                    .border_color(rgb(palette.hairline))
                    .child(stats)
                    .child(surface),
            )
    }
}

fn capture_quality(status: Option<&crate::backend::AppStatus>, locale: Locale) -> Option<String> {
    let status = status?;
    let dropped = status.overflow;
    if dropped > 0 {
        return Some(S::queue_overflow(locale, dropped));
    }
    if !capture_incomplete(status) {
        return None;
    }
    if status.capture_fault == Some(crate::backend::CaptureFault::DeviceDisconnected) {
        return Some(locale.of(S::RESULT_DISCONNECTED).to_owned());
    }
    let error = capture_status_error(status)?.text(locale);
    Some(S::result_unreliable(locale, &error))
}

fn trace_target(frame: Option<&CalibrationFrame>, width: f64, height: f64) -> [f64; 3] {
    let mut range = [
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    if let Some(frame) = frame {
        for point in frame.traces.iter().flat_map(|stroke| &stroke.points) {
            range[0] = range[0].min(point[0]);
            range[1] = range[1].max(point[0]);
            range[2] = range[2].min(point[1]);
            range[3] = range[3].max(point[1]);
        }
    }
    if !range.iter().all(|value| value.is_finite()) {
        range = [-200.0, 200.0, -80.0, 80.0];
    }
    let scale = ((width - 52.0).max(32.0) / (range[1] - range[0]).max(1.0))
        .min((height - 52.0).max(32.0) / (range[3] - range[2]).max(1.0))
        .clamp(0.08, 1.8);
    [
        (range[0] + range[1]) * 0.5,
        (range[2] + range[3]) * 0.5,
        scale,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calibration_submission_has_no_wall_clock_expiry_and_tracks_input_identity() {
        let mut page = CalibrationPage::default();
        let mut prefix = crate::backend::SessionPrefix {
            generation: 1,
            received_sequence: 1,
            received_records: 1,
            phase: crate::backend::CapturePhase::Paused,
            complete: true,
            datasets: Vec::new(),
        };
        assert!(page.should_submit(&prefix, 1, false));
        assert!(!page.should_submit(&prefix, 1, false));
        prefix.received_sequence += 1;
        assert!(page.should_submit(&prefix, 1, false));
        assert!(page.should_submit(&prefix, 2, false));
        assert!(page.should_submit(&prefix, 2, true));
        prefix.generation += 1;
        assert!(page.should_submit(&prefix, 2, true));
        prefix.phase = crate::backend::CapturePhase::Collecting;
        assert!(page.should_submit(&prefix, 2, true));
        assert!(!page.should_submit(&prefix, 2, true));
    }

    #[test]
    fn selecting_another_device_clears_the_displayed_measurement_and_copy_state() {
        let mut page = CalibrationPage::default();
        assert!(page.accepts_device(None));
        page.observe_device(1);
        assert!(page.accepts_device(Some(1)));
        let mut engine = clicksync_chart::analysis::calibration::CalibrationEngine::default();
        engine.push(10, 1, 1.0);
        page.frame = Some(Arc::new(engine.frame(1.0)));
        page.copied_angle = Some(1.0);
        page.observe_device(1);
        assert!(page.frame.is_some());
        assert_eq!(page.copied_angle, Some(1.0));
        assert!(!page.device_changed);
        page.observe_device(2);
        assert!(page.frame.is_none());
        assert!(page.copied_angle.is_none());
        assert!(page.device_changed);
        assert!(page.accepts_device(Some(2)));
        assert!(!page.accepts_device(Some(1)));
        assert!(!page.accepts_device(None));
    }

    #[test]
    fn calibration_warnings_describe_directions_and_spread() {
        assert!(
            Locale::En
                .of(S::quality("DirectionMismatch"))
                .contains("compromise")
        );
        assert!(
            Locale::En
                .of(S::quality("HighDispersion"))
                .contains("normal grip")
        );
        assert!(
            Locale::En
                .of(S::quality("HighRejection"))
                .contains("rejected")
        );
        assert!(
            Locale::En
                .of(S::quality("Good"))
                .contains("not an error bound")
        );
    }

    #[test]
    fn capture_quality_reports_non_overflow_faults_even_without_a_business_frame() {
        use crate::backend::{AppStatus, CapturePhase};
        let mut status = AppStatus {
            phase: CapturePhase::Faulted,
            error: Some("retention limit reached".into()),
            ..AppStatus::default()
        };
        assert_eq!(
            capture_quality(Some(&status), Locale::En).unwrap(),
            S::result_unreliable(Locale::En, "retention limit reached")
        );
        assert_eq!(
            capture_quality(Some(&status), Locale::Zh).unwrap(),
            S::result_unreliable(Locale::Zh, "retention limit reached")
        );
        status.error = None;
        assert!(capture_quality(Some(&status), Locale::En).is_some());
        status.phase = CapturePhase::Paused;
        assert!(capture_quality(Some(&status), Locale::En).is_some());
        status.complete = true;
        assert!(capture_quality(Some(&status), Locale::En).is_none());
        status.error = Some("device selection was rejected".into());
        assert!(capture_quality(Some(&status), Locale::En).is_none());
        status.overflow = 7;
        assert_eq!(
            capture_quality(Some(&status), Locale::En).unwrap(),
            S::queue_overflow(Locale::En, 7)
        );
        assert!(capture_quality(None, Locale::En).is_none());
    }

    #[test]
    fn disconnected_capture_quality_is_localized_without_raw_driver_text() {
        let status = crate::backend::AppStatus {
            phase: crate::backend::CapturePhase::Faulted,
            complete: false,
            capture_fault: Some(crate::backend::CaptureFault::DeviceDisconnected),
            error: Some("changed backend diagnostic wording".into()),
            ..Default::default()
        };
        for locale in Locale::ALL {
            let message = capture_quality(Some(&status), locale).unwrap();
            assert!(!message.contains("selected input device disconnected"));
            assert!(!message.contains("changed backend diagnostic wording"));
            assert_eq!(message, locale.of(S::RESULT_DISCONNECTED));
        }
    }
    #[test]
    fn trace_fits_without_stretch_and_converges_from_current_view() {
        let mut view = TraceView::default();
        let start = std::time::Instant::now();
        let frame = Duration::from_secs_f64(1.0 / 60.0);
        assert_eq!(
            view.update([0.0, 0.0, 1.8], false, start).0,
            [0.0, 0.0, 1.8]
        );
        let (intermediate, active) = view.update([500.0, 40.0, 0.8], true, start + frame);
        assert!(active);
        assert!((intermediate[0] - 90.0).abs() < 0.00001);
        let (reversed, _) = view.update([0.0, 0.0, 1.8], false, start + frame * 2);
        assert!(reversed[0] > 0.0 && reversed[0] < intermediate[0]);
        for i in 3..=103 {
            view.update([0.0, 0.0, 1.8], false, start + frame * i);
        }
        assert_eq!(
            view.update([0.0, 0.0, 1.8], false, start + frame * 104),
            ([0.0, 0.0, 1.8], false)
        );
        assert_eq!(trace_target(None, 1000.0, 500.0), [0.0, 0.0, 1.8]);
    }

    #[test]
    fn trace_camera_has_one_response_at_every_refresh_rate_and_duplicate_instant() {
        let start = std::time::Instant::now();
        for locked in [true, false] {
            let factor: f64 = if locked { 0.18 } else { 0.24 };
            let expected = 500.0 * (1.0 - (1.0 - factor).powi(12));
            for hz in [30, 60, 120, 240] {
                let mut view = TraceView::default();
                view.update([0.0, 0.0, 1.8], locked, start);
                for frame in 0..=hz / 5 {
                    let now = start + Duration::from_secs_f64(f64::from(frame) / f64::from(hz));
                    let drawn = view.update([500.0, 40.0, 0.8], locked, now);
                    assert_eq!(view.update([500.0, 40.0, 0.8], locked, now), drawn);
                }
                assert!((view.current.unwrap()[0] - expected).abs() < 0.00001);
            }
        }
        let mut view = TraceView::default();
        view.update([0.0, 0.0, 1.8], true, start);
        assert_eq!(
            view.update([500.0, 40.0, 0.8], true, start),
            ([0.0, 0.0, 1.8], true)
        );
    }
}
