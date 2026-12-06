use gpui::{
    Div, Entity, Render, SharedString, Stateful, Window, deferred, div, prelude::*, relative,
};

use crate::AppState;

pub struct Dropdown {
    id: SharedString,
    app_state: Entity<AppState>,
    options: Vec<String>,
    get: fn(&AppState) -> String,
    set: fn(&mut AppState, String),

    opened: bool,
    closed_by_outside: bool,
}

impl Dropdown {
    pub fn new(
        id: impl Into<SharedString>,
        app_state: Entity<AppState>,
        options: impl Into<Vec<String>>,
        get: fn(&AppState) -> String,
        set: fn(&mut AppState, String),
    ) -> Self {
        Self {
            id: id.into(),
            app_state,
            options: options.into(),
            get,
            set,

            opened: false,
            closed_by_outside: false,
        }
    }
}

impl Render for Dropdown {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.app_state.read(cx);
        let theme = state.theme.clone();
        let current_value = (self.get)(state);

        let trigger_id = format!("{}-trigger", self.id);

        div()
            .id(self.id.clone())
            .relative()
            .min_w(relative(0.1))
            .bg(theme.text_muted)
            .text_center()
            .child(
                div()
                    .id(trigger_id)
                    .p_1()
                    .border_4()
                    .hover(|style| style.border_color(theme.primary))
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        if this.closed_by_outside {
                            // prevent it opening again after closing, due to on_mouse_down_out
                            // also firing when clicking on trigger
                            this.closed_by_outside = false;
                        } else if !this.opened {
                            this.opened = true;
                            cx.notify();
                        }
                    }))
                    .cursor_pointer()
                    .child(current_value.clone() + " ▼"),
            )
            .when(self.opened, |el| {
                el.child(deferred(
                    div()
                        .on_mouse_down_out(cx.listener(|this, _event, _window, cx| {
                            if this.opened {
                                this.opened = false;
                                this.closed_by_outside = true;
                                cx.notify();
                            }
                        }))
                        .absolute()
                        .right_0()
                        .top_full()
                        .min_w_full()
                        .occlude()
                        .bg(theme.text_muted)
                        .children(
                            self.options
                                .iter()
                                .enumerate()
                                .filter_map(|(idx, opt)| -> Option<Stateful<Div>> {
                                    if opt == &current_value {
                                        None
                                    } else {
                                        let value = opt.clone();
                                        let id = format!("{}-opt-{}", self.id, idx);
                                        let state_ent = self.app_state.clone();
                                        let set_fn = self.set;

                                        Some(
                                            div()
                                                .id(id)
                                                .pl_2()
                                                .cursor_pointer()
                                                .hover(|style| style.bg(theme.primary))
                                                .on_click(cx.listener(
                                                    move |this, _event, _window, cx| {
                                                        state_ent.update(cx, |state, cx| {
                                                            set_fn(state, value.clone());
                                                            this.opened = false;
                                                            cx.notify();
                                                        });
                                                    },
                                                ))
                                                .whitespace_nowrap()
                                                .child(opt.clone()),
                                        )
                                    }
                                })
                                .collect::<Vec<_>>(),
                        ),
                ))
            })
    }
}
