use kairos::{LabelContent, Padding, hex, Component, Widget, Signal, widget_style, border, Icon, Text, button, component, Palette};
use kairos::LabelContent::{Both, Label};
use kairos::BorderSides;
use kairos::{horizontal, Symmetrical};
use kairos::Space::Custom;
use kairos::PaletteColor::Primary;
use kairos::PaletteColor::Accent;
use kairos::WidgetStyle;
use crate::Page;

#[component]
pub struct NavButton {
    label: LabelContent,
    page: Page,
    signal: Signal<Page>,
    collapsed: Signal<bool>,
    icon: Widget
}

impl Component for NavButton {
    fn build(&self, _palette: &Palette) -> Widget {
        let signal = self.signal.clone();
        let page = self.page;
        let is_active = self.signal.get() == page;
        let background = if is_active { kairos::ColorSource::Palette(Primary) } else { hex("#000015", 1.0) };
        let is_collapsed = self.collapsed.get();
        let icon = match self.icon.clone() {
            Widget::Icon(i) => i,
            _ => Icon::new(),
        };
        let label = if is_collapsed {
            LabelContent::Icon(Box::new(Widget::Icon(icon)))
        } else {
            match &self.label {
                Label(t) => Both(t.clone(), Box::new(Widget::Icon(icon))),
                other => other.clone(),
            }
        };
        let active_border_sides = BorderSides::Custom {
            top: false,
            bottom: true,
            left: false,
            right: true,
        };

        button![
            label: label,
            height: Custom(44.0),
            width: Fill,
            padding: if is_collapsed { Padding::none() } else { horizontal(Symmetrical(Custom(16.0))) },
            on_press: { signal.set(page); },
            style: widget_style![
                background: background,
                text_color: Palette(Text),
                border: border![
                    thickness: if is_active { 2.0 } else { 0.0 },
                    color: kairos::ColorSource::Palette(Accent),
                    sides: active_border_sides,
                ],
            ],
        ]
    }
}

impl NavButton {
    pub fn new() -> NavButton {
        NavButton {
            label: Label(Text::new()),
            signal: Signal::new(Page::Performance),
            page: Page::Performance,
            collapsed: Signal::new(false),
            icon: Widget::Icon(Icon::new()),
        }
    }
}