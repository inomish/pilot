mod theme;

use std::path::PathBuf;

use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Subscription, Window,
    base::{
        Input,
        input::{InputEditorStyle, InputEvent, InputState},
    },
    div, img, px, relative,
};

use crate::backend::{DesktopEntry, get_desktop_entries};
use crate::ui::theme::Theme;

pub struct Main {
    theme: Theme,

    input_state: Entity<InputState>,
    input_is_focused: bool,

    desktop_entries: Vec<DesktopEntry>,

    _subscriptions: Vec<Subscription>,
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

        let _subscriptions = vec![cx.subscribe_in(&input_state, window, {
            |this, _, ev: &InputEvent, _window, cx| match ev {
                InputEvent::Change => cx.notify(),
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
        })];
        Self {
            theme,

            input_state,
            input_is_focused: true,

            desktop_entries: get_desktop_entries(),

            _subscriptions,
        }
    }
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
    fn input_field(&self) -> impl IntoElement {
        div()
            .m(px(12.))
            .px(px(12.))
            .py(px(8.))
            .border_color(self.theme.highlight)
            .border_1()
            .rounded_lg()
            .cursor_text()
            .child(Input::new(&self.input_state))
    }

    fn applications(&self, cx: &Context<Self>) -> impl IntoElement {
        let query = self.input_state.read(cx).value().to_lowercase();

        div().flex_1().overflow_hidden().children(
            self.desktop_entries
                .iter()
                .filter(|entry| entry.name.to_lowercase().contains(&query))
                .map(|entry| self.application_tile(&entry.name, entry.icon.clone())),
        )
    }

    fn application_tile(&self, name: &str, icon: PathBuf) -> impl IntoElement {
        div()
            .flex()
            .child(img(icon).size(px(32.)))
            .child(name.to_string())
    }
}
