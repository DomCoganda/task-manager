use std::sync::{Arc, Mutex};
use kairos::{clickable, component, graph, hex, row, spacer, text, ColorSource, Component, Palette, Shrink, SignalBuffer, Space, Text, Widget};
use kairos::PaletteColor::{Accent, Background};
use kairos::column;
use kairos::ColorSource::Palette as ColorPalette;

#[component]
pub struct GraphCard {
    title: Arc<dyn Fn(&Palette) -> Widget + Send + Sync>,
    device: Arc<dyn Fn(&Palette) -> Widget + Send + Sync>,
    value: Text,
    data: SignalBuffer<f32>,
    color: ColorSource,
    width: Space,
    height: Space,
    fill_color: ColorSource,
    fill_opacity: f32,
    on_press: Arc<Mutex<Box<dyn FnMut() + Send>>>,
    active: bool,
    max: f32,
}

impl GraphCard {
    pub fn new() -> Self {
        GraphCard {
            title: Arc::new(|_| Widget::Text(Text::new())),
            device: Arc::new(|_| Widget::Text(Text::new())),
            value: Text::new(),
            data: SignalBuffer::new(60),
            color: ColorPalette(Accent),
            width: Shrink,
            height: Shrink,
            fill_color: ColorPalette(Accent),
            fill_opacity: 0.25,
            on_press: Arc::new(Mutex::new(Box::new(|| {}))),
            active: false,
            max: 0.0,
        }
    }
}

impl Component for GraphCard {
    fn build(&self, palette: &Palette) -> Widget {
        let data = self.data.read();
        let title = (self.title)(palette);
        let device = (self.device)(palette);
        let value = self.value.clone();
        let color = self.color.clone();
        let width = self.width.clone();
        let value = value.color(color.clone());
        let height = self.height.clone();
        let fill_color = self.fill_color.clone();
        let fill_opacity = self.fill_opacity.clone();
        let on_press = self.on_press.clone();
        let active = self.active;
        let max = self.max;

        clickable![
            bindings: [
                MouseButton(Left) => {
                    if let Ok(mut f) = on_press.lock() {
                        f();
                    }
                }
            ],
            column![
                padding: all(Md),
                height: height,
                width: width,
                background: if active { hex("#1E3A5F", 0.25) } else { ColorSource::Palette(Background) },
                children![
                    row![
                        padding: none(),
                        height: Shrink,
                        width: Fill,
                        children![
                            title,
                            spacer![
                                size:Fill,
                                orientation: Horizontal,
                            ],
                            text![
                                content: value.content,
                                style: value.style,
                                color: color.clone(),
                            ],
                        ],
                    ],
                    device,
                    graph!(
                        data: data,
                        color: color,
                        fill_color: fill_color,
                        fill_opacity: fill_opacity,
                        line_width: 2.5,
                        width: Fill,
                        height: Custom(60.0),
                        min: 0.0,
                        max: max,
                        bg_opacity: 0.0,
                    )
                ],
            ]
        ]
    }
}