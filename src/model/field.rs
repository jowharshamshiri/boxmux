//! A text field: a box to write in, whose text a script gets when it is sent.

use crate::model::common::deserialize_script;
use crate::model::stream::RunId;
use crate::text_field::Editor;
use serde::{Deserialize, Serialize};

/// The key that sends the text when the configuration names none.
pub const DEFAULT_SUBMIT_KEY: &str = "Enter";

/// A box's `text_field`, as the configuration writes it.
#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct TextFieldSettings {
    /// What the empty field shows.
    pub placeholder: Option<String>,
    /// The file the text is kept in as it is typed, until it is sent. A relative path is
    /// relative to the configuration file's folder.
    pub draft: Option<String>,
    /// The key that sends the text ([`DEFAULT_SUBMIT_KEY`]). With another, Enter starts a new
    /// line.
    pub submit_key: Option<String>,
    /// What the text is sent to, on its standard input.
    #[serde(deserialize_with = "deserialize_script")]
    pub script: Option<Vec<String>>,
}

impl TextFieldSettings {
    pub fn submit_key(&self) -> &str {
        self.submit_key.as_deref().unwrap_or(DEFAULT_SUBMIT_KEY)
    }

    /// Whether Enter sends the text rather than starting a new line.
    pub fn enter_submits(&self) -> bool {
        self.submit_key().trim().eq_ignore_ascii_case("Enter")
    }
}

/// A text field as it runs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Field {
    pub settings: TextFieldSettings,
    pub editor: Editor,
    /// The run the text was sent to, while it goes on: the text is not edited meanwhile.
    pub sending: Option<RunId>,
    /// Whether the draft was read.
    pub loaded: bool,
    /// Why the draft cannot be read. The field takes no text then, which would be written over
    /// a draft nobody has seen.
    pub unreadable: Option<String>,
    /// Whether the text changed since the draft was written.
    pub unsaved: bool,
    /// Whether the cursor moved and is to be scrolled into view.
    pub reveal: bool,
}

impl Field {
    pub fn new(settings: TextFieldSettings) -> Field {
        Field {
            settings,
            ..Field::default()
        }
    }

    /// Whether the text can be edited now.
    pub fn takes_text(&self) -> bool {
        self.sending.is_none() && self.unreadable.is_none()
    }

    /// What the box's bottom border says while the field has the keys, the longest first: how to
    /// send, start a new line and leave.
    pub fn hints(&self) -> Vec<String> {
        if self.sending.is_some() {
            return vec!["sending…".to_string()];
        }
        let key = self.settings.submit_key();
        if self.settings.enter_submits() {
            vec![
                "Enter sends · Ctrl+J or Alt+Enter: new line · Ctrl+] leaves".to_string(),
                "Enter sends · Ctrl+J: new line · Ctrl+] leaves".to_string(),
                "Enter sends · Ctrl+J: new line".to_string(),
                "Ctrl+J: new line".to_string(),
            ]
        } else {
            vec![
                format!("{key} sends · Enter: new line · Ctrl+] leaves"),
                format!("{key} sends · Enter: new line"),
                format!("{key} sends"),
            ]
        }
    }
}
