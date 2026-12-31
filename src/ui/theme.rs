use gpui_kit::{Hsla, hsla, white};

pub struct Theme {
    pub text: Hsla,
    pub background: Hsla,
    pub highlight: Hsla,
    pub selected_bg: Hsla,
    pub selected_border: Hsla,
    pub secondary_bg: Hsla,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            text: white(),
            background: hsla(223.0 / 360.0, 0.17, 0.08, 1.0),
            highlight: hsla(223.0 / 360.0, 0.58, 0.82, 1.0),
            selected_bg: hsla(221.0 / 360.0, 0.30, 0.31, 1.0),
            selected_border: hsla(223.0 / 360.0, 0.60, 0.82, 1.0),
            secondary_bg: hsla(226.0 / 360.0, 0.05, 0.49, 1.0),
        }
    }
}
