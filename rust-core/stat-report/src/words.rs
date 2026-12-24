//! Text of a result in both languages of the application.

use std::borrow::Cow;

use stat_contract::{Text, TextId};

/// A text in Indonesian and English.
///
/// Blocks carry the English text, and the Indonesian one in `text_id` where it differs. Names from the
/// data are the same in both languages, so they never get a translation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub id: Cow<'static, str>,
    pub en: Cow<'static, str>,
}

impl Words {
    pub fn new(id: impl Into<Cow<'static, str>>, en: impl Into<Cow<'static, str>>) -> Self {
        Self {
            id: id.into(),
            en: en.into(),
        }
    }

    /// A text that is not translated, such as the name of a variable or `R²`.
    pub fn same(text: &str) -> Self {
        Self::new(text.to_string(), text.to_string())
    }

    /// The English text; the Indonesian one goes to `pointer` (RFC 6901, relative to the block).
    pub(crate) fn place(&self, pointer: String, text_id: &mut TextId) -> String {
        if self.id != self.en {
            text_id.insert(pointer, self.id.to_string());
        }
        self.en.to_string()
    }
}

/// A text block with one paragraph of Markdown.
pub fn paragraph(id: &str, markdown: Words) -> Text {
    let mut text = Text::new(id, "");
    text.markdown = markdown.place("/markdown".to_string(), &mut text.text_id);
    text
}
