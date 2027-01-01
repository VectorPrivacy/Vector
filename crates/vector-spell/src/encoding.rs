//! System dictionaries are often in an 8-bit encoding, which `SET` names.

use std::borrow::Cow;

fn named(aff: &[u8]) -> Option<&'static encoding_rs::Encoding> {
    let label = aff.split(|&b| b == b'\n').find_map(|line| line.strip_prefix(b"SET "))?;
    let label = std::str::from_utf8(label).ok()?.trim().to_ascii_lowercase();
    // Hunspell's spellings of the labels the web knows.
    let label = match label.strip_prefix("iso8859-") {
        Some(n) => format!("iso-8859-{n}"),
        None => label.replace("microsoft-cp", "windows-"),
    };
    encoding_rs::Encoding::for_label(label.as_bytes())
}

/// Both files as text, by the encoding `aff` declares.
pub(crate) fn decode<'a>(aff: &'a [u8], dic: &'a [u8]) -> (Cow<'a, str>, Cow<'a, str>) {
    let encoding = named(aff).unwrap_or(encoding_rs::UTF_8);
    (encoding.decode(aff).0, encoding.decode(dic).0)
}
