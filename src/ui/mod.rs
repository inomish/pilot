mod theme;

use std::{path::PathBuf, process::Command};

use gpui_kit::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, KeystrokeEvent,
    ParentElement, Render, ScrollHandle, StatefulInteractiveElement, Styled, Subscription, Window,
    base::{
        Input,
        input::{InputEditorStyle, InputEvent, InputState},
    },
    div, img,
    prelude::FluentBuilder,
    px, relative,
};

use crate::backend::{DesktopEntry, History, append_history, get_desktop_entries, get_history};
use crate::ui::theme::Theme;

pub struct Main {
    theme: Theme,

    input_state: Entity<InputState>,
    input_is_focused: bool,
    selected_item_id: usize,
    scroll_handle: ScrollHandle,

    desktop_entries: Vec<DesktopEntry>,
    history: History,

    _subscriptions: Vec<Subscription>,
}

impl Render for Main {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(relative(0.3))
                    .h(relative(0.45))
                    .flex()
                    .flex_col()
                    .text_color(self.theme.text)
                    .bg(self.theme.background)
                    .rounded_lg()
                    .on_mouse_down_out(|_, _, cx| cx.quit())
                    .child(self.input_field())
                    .child(self.applications(cx)),
            )
    }
}

impl Main {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Main {
        let theme = Theme::default();

        let input_state =
            cx.new(|cx| InputState::new(window, cx).placeholder("Search applications..."));

        input_state.update(cx, |state, _| {
            state.set_editor_style(InputEditorStyle {
                caret: theme.text,
                ..Default::default()
            })
        });

        // Focusses input field on startup
        input_state.update(cx, |state, cx| state.focus(window, cx));

        let _subscriptions = vec![
            cx.subscribe_in(&input_state, window, {
                |this, _, ev: &InputEvent, _window, cx| match ev {
                    InputEvent::Change => {
                        this.selected_item_id = 0;
                        this.scroll_handle.scroll_to_item(0);
                        cx.notify()
                    }
                    InputEvent::Focus => {
                        this.input_is_focused = true;
                        cx.notify()
                    }
                    InputEvent::Blur => {
                        this.input_is_focused = false;
                        cx.notify();
                    }
                    _ => {}
                }
            }),
            Self::handle_keybinds(cx),
        ];

        let history = get_history();

        Self {
            theme,

            input_state,
            input_is_focused: true,
            selected_item_id: 0,
            scroll_handle: ScrollHandle::new(),

            desktop_entries: get_desktop_entries(&history),
            history,

            _subscriptions,
        }
    }

    fn handle_keybinds(cx: &mut Context<Self>) -> Subscription {
        let listener = cx.listener(|this, ev: &KeystrokeEvent, _, cx| {
            let count = this.filtered_entries(cx).len();
            let ctrl = ev.keystroke.modifiers.control;
            match (ctrl, ev.keystroke.key.as_str()) {
                (_, "down") | (true, "j" | "n") => {
                    if this.selected_item_id + 1 < count {
                        this.selected_item_id += 1;
                        this.scroll_handle.scroll_to_item(this.selected_item_id);
                        cx.notify();
                    }
                }
                (_, "up") | (true, "k" | "p") => {
                    if this.selected_item_id > 0 {
                        this.selected_item_id -= 1;
                        this.scroll_handle.scroll_to_item(this.selected_item_id);
                        cx.notify();
                    }
                }
                (_, "enter") => this.launch(this.selected_item_id, cx),
                _ => {}
            }
        });
        cx.intercept_keystrokes(listener)
    }

    fn launch(&self, id: usize, cx: &mut Context<Self>) {
        let entries = self.filtered_entries(cx);
        let Some(entry) = entries.get(id) else {
            return;
        };
        let Some((program, args)) = entry.exec.split_first() else {
            return;
        };

        if let Err(err) = append_history(&self.history, &entry.id) {
            log::warn!("failed to save history: {err:#}");
        }

        #[expect(
            clippy::zombie_processes,
            reason = "it's an app launcher, an zombie process is the intended behavior"
        )]
        Command::new(program).args(args).spawn().unwrap();
        cx.quit();
    }

    fn filtered_entries(&self, cx: &App) -> Vec<&DesktopEntry> {
        let query = self.input_state.read(cx).value().to_lowercase();
        self.desktop_entries
            .iter()
            .filter(|entry| entry.name.to_lowercase().contains(&query))
            .collect()
    }

    fn input_field(&self) -> impl IntoElement {
        div()
            .m(px(12.))
            .mb(px(2.))
            .px(px(12.))
            .py(px(8.))
            .border_color(self.theme.highlight)
            .border_1()
            .rounded_lg()
            .cursor_text()
            .child(Input::new(&self.input_state))
    }

    fn applications(&self, cx: &Context<Self>) -> impl IntoElement {
        div()
            .id("applications")
            .overflow_y_scroll()
            .track_scroll(&self.scroll_handle)
            .children(
                self.filtered_entries(cx)
                    .into_iter()
                    .enumerate()
                    .map(|(i, entry)| {
                        self.application_tile(
                            i,
                            &entry.name,
                            entry.icon.clone(),
                            i == self.selected_item_id,
                            cx,
                        )
                    }),
            )
    }

    fn application_tile(
        &self,
        id: usize,
        name: &str,
        icon: PathBuf,
        selected: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        div()
            .id(id)
            .flex()
            .items_center()
            .mx(px(12.))
            .my(px(8.))
            .p(px(5.))
            .pl(px(2.))
            .gap(px(12.))
            .rounded_sm()
            .when(selected, |this| {
                this.bg(self.theme.selected_bg)
                    .border_2()
                    .border_color(self.theme.selected_border)
            })
            .hover(|this| this.bg(self.theme.secondary_bg))
            .cursor_pointer()
            .child(img(icon).size(px(48.)))
            .child(div().child(name.to_string()))
            .on_click(cx.listener(move |this, _, _, cx| this.launch(id, cx)))
    }
}
