use std::collections::BTreeMap;

use crate::{config::ZellijState, render::FormattedPart, widgets::widget::Widget};

pub struct AttentionWidget {
    format: Vec<FormattedPart>,
}

impl AttentionWidget {
    pub fn new(config: &BTreeMap<String, String>) -> Self {
        let format = config
            .get("attention_format")
            .map_or("Inbox {count}", String::as_str);
        Self {
            format: FormattedPart::multiple_from_format_string(format, config),
        }
    }
}

impl Widget for AttentionWidget {
    fn process(&self, _name: &str, state: &ZellijState) -> String {
        if state.attention_count == 0 {
            return String::new();
        }

        let count = state.attention_count.to_string();
        let mut output = String::new();
        for part in &self.format {
            output.push_str(&part.format_string(&part.content.replace("{count}", &count)));
        }
        output
    }

    fn process_click(&self, _name: &str, _state: &ZellijState, _pos: usize) {}
}
