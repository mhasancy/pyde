//! The views about the last run: Bird's eye trace, Exception, Stack,
//! Variables, Heap, Object inspector and Plotter.

use gpui_kit::component::chart::LineChart;

use super::*;

/// The file name without its folders.
fn short(file: &str) -> &str {
    file.rsplit(['/', '\\']).next().unwrap_or(file)
}

/// A value as `name = value` chips show it.
fn chip(text: String, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .px(u(6.))
        .rounded(u(4.))
        .bg(theme.muted)
        .font_family(theme.mono_font_family.clone())
        .text_size(u(SMALL))
        .child(text)
}

impl Workspace {
    /// The calls of an error or of a waiting program, one row each.
    fn frame_rows(
        &self,
        id: &'static str,
        frames: &[FrameInfo],
        jumpable: bool,
        cx: &mut Context<Self>,
    ) -> Vec<Motion> {
        let muted = cx.theme().muted_foreground;
        let mono = cx.theme().mono_font_family.clone();
        frames
            .iter()
            .enumerate()
            .map(|(index, frame)| {
                let line = frame.line;
                let content = v_flex()
                    .w_full()
                    .child(
                        h_flex()
                            .justify_between()
                            .gap(u(8.))
                            .child(format!("{}:{line}", short(&frame.file)))
                            .child(div().text_color(muted).child(frame.function.clone())),
                    )
                    .children(frame.code.clone().map(|code| {
                        div()
                            .truncate()
                            .font_family(mono.clone())
                            .text_size(u(SMALL))
                            .text_color(muted)
                            .child(code)
                    }));
                // Rows inside Python itself cannot be opened.
                row((id, index), 0, content)
                    .accessibility_label(format!(
                        "{}, line {line}, {}",
                        short(&frame.file),
                        frame.function
                    ))
                    .disabled(!jumpable || !frame.is_user)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.jump_to_line(line, window, cx)),
                    )
            })
            .collect()
    }

    pub(super) fn exception_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(report) = self.views.findings.report.as_ref() else {
            return hint(
                "No error yet. When a program stops with one, it shows here.",
                cx,
            );
        };
        let jumpable = self.showing_the_run(cx);
        let rows = self.frame_rows("exception-frame", &report.frames, jumpable, cx);
        let theme = cx.theme();
        v_flex()
            .py(u(4.))
            .child(
                v_flex()
                    .px(u(12.))
                    .py(u(6.))
                    .gap(u(4.))
                    .child(
                        div()
                            .text_size(u(BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.danger)
                            .child(report.error_type.clone()),
                    )
                    .child(div().text_size(u(LABEL)).child(report.message.clone()))
                    .children(report.line.map(|line| {
                        div()
                            .text_size(u(SMALL))
                            .text_color(theme.muted_foreground)
                            .child(format!("Line {line} of {}", short(&report.file)))
                    })),
            )
            .children(rows)
            .into_any_element()
    }

    pub(super) fn stack_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let findings = &self.views.findings;
        let frames = match (&findings.paused, &findings.report) {
            (Some((frames, _)), _) => frames,
            (None, Some(report)) => &report.frames,
            (None, None) => {
                return hint(
                    "While the debugger waits, or after an error, this shows the calls the \
                     program is inside.",
                    cx,
                );
            }
        };
        let jumpable = self.showing_the_run(cx);
        let library = frames.iter().any(|frame| !frame.is_user);
        let rows = self.frame_rows("stack-frame", frames, jumpable, cx);
        v_flex()
            .py(u(4.))
            .children(rows)
            .when(library, |this| {
                this.child(hint(
                    "Faded rows are inside Python itself, not your file.",
                    cx,
                ))
            })
            .into_any_element()
    }

    /// Variables: one line for each name. Heap: everything known about each.
    pub(super) fn values_view(&self, detail: bool, cx: &mut Context<Self>) -> AnyElement {
        let findings = &self.views.findings;
        let values = findings
            .paused
            .as_ref()
            .map(|(_, locals)| locals)
            .or(findings.variables.as_ref());
        let Some(values) = values else {
            return hint(
                "Run a program and its top-level names appear here when it ends.",
                cx,
            );
        };
        if values.is_empty() {
            return hint("There are no names to show.", cx);
        }
        let muted = cx.theme().muted_foreground;
        let mono = cx.theme().mono_font_family.clone();
        let id = if detail { "heap" } else { "variable" };
        let rows: Vec<_> = values
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let top = h_flex()
                    .gap(u(8.))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(value.name.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(value.repr.clone()),
                    );
                let facts = detail.then(|| {
                    let mut facts = value.type_name.clone();
                    if let Some(length) = value.length {
                        facts.push_str(&format!(", length {length}"));
                    }
                    if let Some(keys) = &value.keys {
                        facts.push_str(&format!(", keys {}", keys.join(", ")));
                    }
                    div().truncate().text_color(muted).child(facts)
                });
                let chosen = value.clone();
                let content = v_flex()
                    .w_full()
                    .font_family(mono.clone())
                    .child(top)
                    .children(facts);
                row((id, index), 0, content)
                    .accessibility_label(format!("{} = {}", value.name, value.repr))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.views.inspected = Some(chosen.clone());
                        panels::show(ViewId::Inspector, cx);
                        cx.notify();
                    }))
            })
            .collect();
        v_flex().py(u(4.)).children(rows).into_any_element()
    }

    pub(super) fn inspector_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(value) = self.views.inspected.as_ref() else {
            return hint(
                "Choose a value in Variables or Heap to look at it here.",
                cx,
            );
        };
        let close = Motion::new("close-inspector")
            .small()
            .label("Close")
            .on_click(cx.listener(|this, _, _, cx| {
                this.views.inspected = None;
                cx.notify();
            }));
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let items = value.length.map(|length| {
            if length == 1 {
                "Holds 1 item.".to_string()
            } else {
                format!("Holds {length} items.")
            }
        });
        v_flex()
            .p(u(12.))
            .gap(u(6.))
            .text_size(u(LABEL))
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_size(u(BODY))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(value.name.clone()),
                    )
                    .child(close),
            )
            .child(div().text_color(muted).child(value.type_name.clone()))
            .child(
                div()
                    .p(u(8.))
                    .rounded(u(6.))
                    .bg(theme.muted)
                    .font_family(theme.mono_font_family.clone())
                    .child(value.repr.clone()),
            )
            .children(items.map(|items| div().child(items)))
            .children(value.keys.as_ref().map(|keys| {
                v_flex()
                    .gap(u(2.))
                    .child(div().text_color(muted).child("First keys:"))
                    .children(keys.iter().map(|key| {
                        div()
                            .font_family(theme.mono_font_family.clone())
                            .child(key.clone())
                    }))
            }))
            .into_any_element()
    }

    pub(super) fn birdseye_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(trace) = self.views.findings.trace.as_ref() else {
            return hint(
                "Choose Record Values on Every Line in the Run menu, and each line shows the \
                 values its names had there.",
                cx,
            );
        };
        let jumpable = self.showing_the_run(cx);
        let source: Vec<&str> = self.last_source.lines().collect();
        let muted = cx.theme().muted_foreground;
        let mono = cx.theme().mono_font_family.clone();
        let current = self.views.trace_step;
        let shown = trace.lines.len().min(MAX_ROWS);
        let place = match current {
            Some(step) => format!("Step {} of {shown}", step + 1),
            None => format!("{shown} steps recorded"),
        };
        let controls = h_flex()
            .px(u(12.))
            .py(u(4.))
            .gap(u(4.))
            .child(
                icon_button("trace-earlier", IconName::ChevronLeft, "Step Back")
                    .disabled(current == Some(0) || shown == 0)
                    .on_click(cx.listener(|this, _, _, cx| this.step_trace(false, cx))),
            )
            .child(
                icon_button("trace-later", IconName::ChevronRight, "Step Forward")
                    .disabled(current == Some(shown.saturating_sub(1)) || shown == 0)
                    .on_click(cx.listener(|this, _, _, cx| this.step_trace(true, cx))),
            )
            .child(div().text_size(u(SMALL)).text_color(muted).child(place));
        let rows: Vec<_> = trace
            .lines
            .iter()
            .take(MAX_ROWS)
            .enumerate()
            .map(|(index, record)| {
                let line = record.line;
                let code = source
                    .get(line.saturating_sub(1) as usize)
                    .map(|code| code.trim().to_string())
                    .unwrap_or_default();
                let chips: Vec<_> = record
                    .values
                    .iter()
                    .map(|value| chip(format!("{} = {}", value.name, value.repr), cx))
                    .collect();
                let content = v_flex()
                    .w_full()
                    .gap(u(2.))
                    .child(
                        h_flex()
                            .gap(u(8.))
                            .font_family(mono.clone())
                            .child(div().text_color(muted).child(line.to_string()))
                            .child(div().flex_1().min_w_0().truncate().child(code)),
                    )
                    .child(h_flex().flex_wrap().gap(u(4.)).children(chips));
                row(("trace", index), 0, content)
                    .toggled(current == Some(index))
                    .accessibility_label(format!("Step {}, line {line}", index + 1))
                    .disabled(!jumpable)
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.jump_to_line(line, window, cx)),
                    )
            })
            .collect();
        v_flex()
            .py(u(4.))
            .child(controls)
            .children(rows)
            .when(trace.skipped, |this| {
                this.child(hint(
                    "Recording stopped after 500 steps. The rest of the program ran as usual.",
                    cx,
                ))
            })
            .into_any_element()
    }

    pub(super) fn plotter_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let series = self.views.plot.series.clone();
        if series.is_empty() {
            return hint(
                "Print numbers while your program runs, such as print(temp) in a loop, and \
                 they are drawn here. Words before a number name its line: \
                 print(\"speed\", speed).",
                cx,
            );
        }
        let muted = cx.theme().muted_foreground;
        let charts: Vec<_> = series
            .into_iter()
            .enumerate()
            .map(|(index, series)| {
                let last = series.values.last().copied().unwrap_or_default();
                let count = series.values.len();
                let points: Vec<(SharedString, f64)> = series
                    .values
                    .iter()
                    .enumerate()
                    .map(|(at, value)| ((at + 1).to_string().into(), *value))
                    .collect();
                let label = format!("{}: {count} values, the last is {last}", series.name);
                v_flex()
                    .gap(u(4.))
                    .child(
                        h_flex()
                            .justify_between()
                            .text_size(u(LABEL))
                            .child(series.name.clone())
                            .child(div().text_color(muted).child(format!("last {last}"))),
                    )
                    .child(
                        div().h(u(90.)).child(
                            LineChart::new(points)
                                .id(("plot", index))
                                .x(|point| point.0.clone())
                                .y(|point| point.1)
                                // A single point, which a line alone would not show.
                                .when(count == 1, |chart| chart.dot())
                                .accessibility_label(label)
                                .appear(false),
                        ),
                    )
            })
            .collect();
        v_flex()
            .p(u(12.))
            .gap(u(14.))
            .children(charts)
            .into_any_element()
    }
}
