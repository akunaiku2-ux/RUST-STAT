//! Text of a result in both languages of the application.

use std::borrow::Cow;

use stat_contract::Text;

/// A text in Indonesian and English.
///
/// Version 1.0 of the contract has room for one language in a result block, so the blocks carry the
/// English text. Methods give both, so that they need no change when the contract takes the second.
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

    /// The text that goes into a block.
    pub(crate) fn shown(&self) -> String {
        self.en.to_string()
    }
}

/// A text block with one paragraph of Markdown.
pub fn paragraph(id: &str, markdown: Words) -> Text {
    Text::new(id, markdown.shown())
}
