//! A text field's words. A password's or a key's are wiped once nothing holds them.

use std::ops::Deref;
use std::sync::Arc;

use gpui::SharedString;
use zeroize::Zeroizing;

#[derive(Clone)]
pub(crate) enum FieldText {
    Plain(SharedString),
    Secret(Arc<Zeroizing<String>>),
}

impl FieldText {
    /// The three joined in one allocation, so a secret leaves no shorter copy behind.
    pub fn join(secret: bool, before: &str, new: &str, after: &str) -> Self {
        let mut out = String::with_capacity(before.len() + new.len() + after.len());
        out.push_str(before);
        out.push_str(new);
        out.push_str(after);
        if secret { Self::Secret(Arc::new(Zeroizing::new(out))) } else { Self::Plain(out.into()) }
    }

    pub fn of(secret: bool, text: &str) -> Self {
        Self::join(secret, text, "", "")
    }

    /// For what draws or caches the words. A secret's is a copy that can't be wiped.
    pub fn shared(&self) -> SharedString {
        match self {
            Self::Plain(text) => text.clone(),
            Self::Secret(text) => SharedString::from(text.as_str().to_owned()),
        }
    }
}

impl Default for FieldText {
    fn default() -> Self {
        Self::Plain(SharedString::default())
    }
}

impl Deref for FieldText {
    type Target = str;

    fn deref(&self) -> &str {
        match self {
            Self::Plain(text) => text,
            Self::Secret(text) => text,
        }
    }
}

impl PartialEq for FieldText {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
