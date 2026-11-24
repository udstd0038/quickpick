use crate::{
    button_feedback::{Feedback, Motion},
    ui::*,
};

/// Keeps Kit focus, semantics and activation while animating paint-only colors.
#[derive(IntoElement)]
pub struct MotionButton {
    id: ElementId,
    button: Button,
    disabled: bool,
    primary: bool,
    selected: bool,
    loading: bool,
}
#[derive(Clone)]
struct Interaction {
    feedback: Feedback,
    motion: Motion,
    focus: FocusHandle,
}
impl MotionButton {
    pub fn new(id: ElementId, button: Button) -> Self {
        Self {
            id,
            button,
            disabled: false,
            primary: false,
            selected: false,
            loading: false,
        }
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self.button = self.button.disabled(value);
        self
    }
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self.button = self.button.primary();
        self
    }
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self.button = self.button.selected(value);
        self
    }
    pub fn toggled(mut self, value: bool) -> Self {
        self.button = self.button.toggled(value);
        self
    }
    pub fn loading(mut self, value: bool) -> Self {
        self.loading = value;
        self.button = self.button.loading(value);
        self
    }
    pub fn icon(mut self, value: AppIcon) -> Self {
        self.button = self.button.icon(value);
        self
    }
    pub fn tooltip(mut self, value: impl Into<SharedString>) -> Self {
        self.button = self.button.tooltip(value);
        self
    }
    pub fn accessibility_label(mut self, value: impl Into<SharedString>) -> Self {
        self.button = self.button.accessibility_label(value);
        self
    }
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.button = self.button.on_click(handler);
        self
    }
}
impl Styled for MotionButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}
impl RenderOnce for MotionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state =
            window.use_keyed_state((self.id.clone(), "interaction"), cx, |_, cx| Interaction {
                feedback: Feedback::default(),
                motion: Motion::new(cx.background_executor().now()),
                focus: cx.focus_handle(),
            });
        let inert = self.disabled || self.loading;
        if inert || !window.is_window_active() {
            state.update(cx, |s, _| {
                s.feedback.reset();
            });
        }
        let Interaction {
            feedback, focus, ..
        } = state.read(cx).clone();
        let focused = focus.is_focused(window);
        let now = cx.background_executor().now();
        let snap = inert || !window.is_window_active() || cx.reduce_motion();
        let frame = state.update(cx, |s, _| {
            s.motion.sample(&feedback, focused && !inert, now, snap)
        });
        if frame.running {
            window.request_animation_frame();
        }
        let colors = &cx.theme().colors;
        let mut bg = if self.primary {
            colors.primary
        } else if self.selected {
            let mut c = colors.primary;
            c.a = 0.22;
            c
        } else {
            colors.button
        };
        if inert {
            bg = if self.primary {
                colors.primary.opacity(0.25)
            } else {
                colors.muted
            };
        }
        use gpui_kit::base::Interpolate;
        let hovered_bg = if self.primary {
            colors.primary_hover
        } else {
            colors.button_hover
        };
        let pressed_bg = if self.primary {
            colors.primary_active
        } else {
            colors.button_active
        };
        let painted_bg = bg
            .interpolate(&hovered_bg, frame.hover)
            .interpolate(&pressed_bg, frame.press);
        let painted_border = colors
            .border
            .interpolate(&colors.primary.opacity(0.85), frame.hover)
            .interpolate(&colors.ring, frame.focus)
            .interpolate(&colors.foreground.opacity(0.65), frame.press);
        let scale = if snap { 1. } else { frame.scale() };
        let button = self
            .button
            .track_focus(&focus)
            .bg(transparent_black())
            .border_color(transparent_black())
            .shadow_none()
            .on_hover({
                let state = state.clone();
                move |hovered, _, cx| {
                    state.update(cx, |s, cx| {
                        s.feedback
                            .hover(*hovered && !inert, cx.background_executor().now());
                        cx.notify();
                    });
                }
            })
            .capture_any_mouse_down({
                let state = state.clone();
                move |event, _, cx| {
                    if event.button == MouseButton::Left && !inert {
                        state.update(cx, |s, cx| {
                            s.feedback.press();
                            cx.notify();
                        });
                    }
                }
            })
            .capture_any_mouse_up({
                let state = state.clone();
                move |event, _, cx| {
                    if event.button == MouseButton::Left {
                        state.update(cx, |s, cx| {
                            s.feedback.release(cx.background_executor().now());
                            cx.notify();
                        });
                    }
                }
            })
            .on_mouse_up_out(MouseButton::Left, {
                let state = state.clone();
                move |_, _, cx| {
                    state.update(cx, |s, cx| {
                        s.feedback.release(cx.background_executor().now());
                        cx.notify();
                    });
                }
            })
            .capture_key_down({
                let state = state.clone();
                move |event, window, cx| {
                    if !inert
                        && state.read(cx).focus.is_focused(window)
                        && matches!(event.keystroke.key.as_str(), "enter" | "space")
                    {
                        state.update(cx, |s, cx| {
                            s.feedback.press();
                            cx.notify();
                        });
                    }
                }
            })
            .capture_key_up(move |event, _, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    state.update(cx, |s, cx| {
                        s.feedback.release(cx.background_executor().now());
                        cx.notify();
                    });
                }
            });
        ButtonFace {
            inner: button.into_any_element(),
            background: painted_bg,
            border: painted_border,
            scale,
        }
    }
}

/// Draws the contracting surface behind the unchanged Kit layout and hitboxes.
struct ButtonFace {
    inner: AnyElement,
    background: Hsla,
    border: Hsla,
    scale: f32,
}
impl IntoElement for ButtonFace {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}
impl Element for ButtonFace {
    type RequestLayoutState = ();
    type PrepaintState = ();
    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }
    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.inner.request_layout(window, cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.inner.prepaint(window, cx);
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let inset = point(
            bounds.size.width * (1. - self.scale) * 0.5,
            bounds.size.height * (1. - self.scale) * 0.5,
        );
        let face = Bounds::new(
            bounds.origin + inset,
            size(
                bounds.size.width * self.scale,
                bounds.size.height * self.scale,
            ),
        );
        window.paint_quad(quad(
            face,
            px(7.) * self.scale,
            self.background,
            px(1.),
            self.border,
            BorderStyle::Solid,
        ));
        self.inner.paint(window, cx);
    }
}
