use kairos::*;
use kairos::column;

#[component]
#[export_macro]
pub struct StatCell {
    title: String,
    value: String,
}

impl StatCell {
    pub fn new() -> Self{
        StatCell {
            title: "Title".to_string(),
            value: "Value".to_string(),
        }
    }
}

impl Component for StatCell  {
    fn build(&self, _palette: &Palette) -> Widget {
        column![
            width: Fill,
            height: Shrink,
            padding: none(),
            gap: Xs,
            children![
                text![
                    content: self.title.clone(),
                    style: Label,
                    color: Palette(Secondary),
                ],
                text![
                    content: self.value.clone(),
                    style: H3,
                ],
            ],
        ]
    }
}