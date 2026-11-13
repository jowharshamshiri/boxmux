use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::model::appearance::ColorName;
use crate::model::common::{deserialize_script, ExecutionMode};

/// An entry of a box's menu: a label and what activating it does: run a script, copy text to
/// the clipboard, or only tell the control socket's subscribers.
#[derive(Debug, Clone, PartialEq, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub content: Option<String>,
    #[serde(deserialize_with = "deserialize_script", default)]
    pub script: Option<Vec<String>>,
    /// Activating the choice copies this text to the clipboard instead of running a script.
    #[serde(default)]
    pub copy: Option<CopyText>,
    /// Activating the choice asks this first, and runs the script only on an answer other than
    /// cancelling.
    #[serde(default)]
    pub confirm: Option<Confirm>,
    /// Activating the choice tells the control socket's subscribers this value with the choice,
    /// and runs nothing.
    pub emit: Option<String>,
    /// Whether the script's output opens a tab, or is discarded.
    #[serde(default)]
    pub output: ChoiceOutput,
    pub redirect_output: Option<String>,
    pub append_output: Option<bool>,
    #[serde(default)]
    pub execution_mode: ExecutionMode,
    /// The entry's text color in the menu; the box's menu text color when left out.
    pub fg_color: Option<ColorName>,
    /// The entry's background in the menu; the box's menu background when left out.
    pub bg_color: Option<ColorName>,
    /// The entry's text color while it is the selected entry; the box's selected-entry text
    /// color when left out, so the selection stays marked.
    pub selected_fg_color: Option<ColorName>,
    /// The entry's background while it is the selected entry; the box's selected-entry
    /// background when left out.
    pub selected_bg_color: Option<ColorName>,
    /// The entry Enter activates. Runtime state.
    #[serde(skip)]
    pub selected: bool,
    /// The choice's script is running. Runtime state.
    #[serde(skip)]
    pub waiting: bool,
}

/// Where a choice's script output goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChoiceOutput {
    /// A tab of the choice's box, or of its `redirect_output` box, opened when the script first
    /// prints something.
    #[default]
    Tab,
    /// Nowhere: the script runs with its output discarded and opens no tab. A failure is told in
    /// a notice.
    None,
}

/// The question a choice asks before it runs: its text and the answers offered.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Confirm {
    pub text: String,
    /// The answers, in the order they are shown; "Yes" and "Cancel" when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<ConfirmOption>>,
    /// The id of the answer that cancels, one of `options`. Only with `options`: the default
    /// answers cancel with "Cancel".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cancel: Option<String>,
}

/// One answer a confirmation offers.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConfirmOption {
    pub id: String,
    /// The label on its button; the id when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

impl ConfirmOption {
    pub fn label(&self) -> &str {
        self.content.as_deref().unwrap_or(&self.id)
    }
}

/// The id of the default answer that runs the choice.
pub const DEFAULT_CONFIRM_OPTION: &str = "yes";
/// The id of the default answer that cancels.
pub const DEFAULT_CANCEL_OPTION: &str = "cancel";

impl Confirm {
    /// The answers offered, in order: the declared ones, or "Yes" and "Cancel".
    pub fn options(&self) -> Vec<ConfirmOption> {
        match &self.options {
            Some(options) => options.clone(),
            None => vec![
                ConfirmOption {
                    id: DEFAULT_CONFIRM_OPTION.to_string(),
                    content: Some("Yes".to_string()),
                },
                ConfirmOption {
                    id: DEFAULT_CANCEL_OPTION.to_string(),
                    content: Some("Cancel".to_string()),
                },
            ],
        }
    }

    /// The id of the answer that cancels, if one of the answers does.
    pub fn cancel_id(&self) -> Option<&str> {
        match &self.options {
            Some(_) => self.cancel.as_deref(),
            None => Some(DEFAULT_CANCEL_OPTION),
        }
    }
}

impl Choice {
    /// The label as the menu shows it: its content, or its id when it has none.
    pub fn label(&self) -> &str {
        self.content.as_deref().unwrap_or(&self.id)
    }

    /// The text activating the choice copies, if it is a copy choice. A copied label is its
    /// visible text: the escape sequences that color it or make it a link are not copied.
    pub fn copied_text(&self) -> Option<String> {
        self.copy.as_ref().map(|copy| match copy {
            CopyText::Label => crate::utils::strip_ansi_codes(self.label()),
            CopyText::Text(text) => text.clone(),
        })
    }
}

/// What a copy choice copies, written `copy: true` (its label) or `copy: <text>`.
#[derive(Debug, Clone, PartialEq)]
pub enum CopyText {
    Label,
    Text(String),
}

impl Serialize for CopyText {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            CopyText::Label => serializer.serialize_bool(true),
            CopyText::Text(text) => serializer.serialize_str(text),
        }
    }
}

impl<'de> Deserialize<'de> for CopyText {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;

        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Written {
            Flag(bool),
            Text(String),
        }

        match Written::deserialize(deserializer).map_err(|_| {
            D::Error::custom("copy must be true (copy the label) or the text to copy")
        })? {
            Written::Flag(true) => Ok(CopyText::Label),
            Written::Flag(false) => Err(D::Error::custom(
                "copy: false copies nothing; leave copy out for a choice that does not copy",
            )),
            Written::Text(text) if text.is_empty() => {
                Err(D::Error::custom("copy is empty: there is no text to copy"))
            }
            Written::Text(text) => Ok(CopyText::Text(text)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(yaml: &str) -> Choice {
        crate::yaml::from_str::<Choice>(yaml).unwrap()
    }

    #[test]
    fn a_confirmation_without_options_offers_yes_and_cancel_and_cancel_cancels() {
        let confirm = choice("id: go\nscript: [true]\nconfirm: {text: Sure?}\n")
            .confirm
            .unwrap();
        let options = confirm.options();
        let labels: Vec<(&str, &str)> =
            options.iter().map(|o| (o.id.as_str(), o.label())).collect();
        assert_eq!(labels, vec![("yes", "Yes"), ("cancel", "Cancel")]);
        assert_eq!(confirm.cancel_id(), Some("cancel"));
    }

    #[test]
    fn declared_options_are_offered_as_written_and_cancel_only_when_named() {
        let confirm = choice(
            "id: go\nscript: [true]\nconfirm:\n  text: Where?\n  options: [{id: staging}, {id: prod, content: Production}]\n",
        )
        .confirm
        .unwrap();
        let options = confirm.options();
        let labels: Vec<(&str, &str)> =
            options.iter().map(|o| (o.id.as_str(), o.label())).collect();
        assert_eq!(labels, vec![("staging", "staging"), ("prod", "Production")]);
        assert_eq!(confirm.cancel_id(), None);
    }

    #[test]
    fn an_unknown_field_of_a_confirmation_is_refused() {
        let error = crate::yaml::from_str::<Choice>(
            "id: go\nscript: [true]\nconfirm: {text: Sure?, title: Hm}\n",
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("title"), "{error}");
    }

    fn parsed(yaml: &str) -> Result<Choice, String> {
        crate::yaml::from_str::<Choice>(yaml).map_err(|e| e.to_string())
    }

    #[test]
    fn copy_true_copies_the_label_as_shown_and_a_string_copies_itself() {
        let label = parsed(
            r#"
id: cmd
content: "\e[1mcargo \e]8;;https://x.test\e\\test\e]8;;\e\\ --workspace\e[0m"
copy: true
"#,
        )
        .unwrap();
        assert_eq!(label.copy, Some(CopyText::Label));
        assert_eq!(
            label.copied_text().as_deref(),
            Some("cargo test --workspace")
        );

        let bare = parsed("id: just-the-id\ncopy: true\n").unwrap();
        assert_eq!(bare.copied_text().as_deref(), Some("just-the-id"));

        let text =
            parsed("id: cmd\ncontent: Copy it\ncopy: \"git log -1 ; echo 日本 \"\n").unwrap();
        assert_eq!(
            text.copied_text().as_deref(),
            Some("git log -1 ; echo 日本 "),
            "the declared text is copied exactly, its spaces kept"
        );

        let script = parsed("id: run\nscript: [echo]\n").unwrap();
        assert_eq!(script.copied_text(), None);
    }

    #[test]
    fn copy_false_an_empty_copy_and_other_values_are_refused_naming_copy() {
        for yaml in [
            "id: c\ncopy: false\n",
            "id: c\ncopy: \"\"\n",
            "id: c\ncopy: [a]\n",
        ] {
            let error = parsed(yaml).expect_err(yaml);
            assert!(error.contains("copy"), "{}: {}", yaml, error);
        }
    }

    #[test]
    fn a_copy_choice_serializes_back_to_what_was_written() {
        for (yaml, written) in [
            ("id: c\ncopy: true\n", serde_json::json!(true)),
            ("id: c\ncopy: echo hi\n", serde_json::json!("echo hi")),
            ("id: c\n", serde_json::Value::Null),
        ] {
            let parsed = parsed(yaml).unwrap();
            let json = serde_json::to_value(&parsed).unwrap();
            assert_eq!(json["copy"], written, "{}", yaml);
            let again: Choice = serde_json::from_value(json).unwrap();
            assert_eq!(again, parsed);
        }
    }
}
