use std::collections::BTreeSet;
use std::fmt;
use std::sync::{PoisonError, RwLock};

const HIDDEN: &str = "[secret]";

/// Every form of every secret of this run. The log replaces them.
static KNOWN: RwLock<BTreeSet<String>> = RwLock::new(BTreeSet::new());

/// A text that can't print itself. No Display, no Serialize, no Clone.
pub struct Secret(String);

impl Secret {
    /// Also tells the scrubber the value.
    pub fn new(value: impl Into<String>) -> Self {
        let value = value.into();
        if !value.is_empty() {
            let mut known = KNOWN.write().unwrap_or_else(PoisonError::into_inner);
            known.extend(list_forms(&value));
        }
        Self(value)
    }

    /// Only where the value is sent or stored. `tests/architecture.rs` has the list of files.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(HIDDEN)
    }
}

/// Replaces every known secret in a text, also one that JSON has already escaped.
pub fn scrub(text: &str) -> String {
    let known = KNOWN.read().unwrap_or_else(PoisonError::into_inner);
    let mut forms: Vec<_> = known.iter().collect();
    // A secret can be a part of another one. The longer one goes first, or its rest would stay.
    forms.sort_by_key(|form| std::cmp::Reverse(form.len()));
    forms
        .into_iter()
        .fold(text.to_owned(), |text, form| text.replace(form, HIDDEN))
}

fn list_forms(value: &str) -> BTreeSet<String> {
    let base64 = encode_base64(value.as_bytes());
    // Not `escape_debug()`, which also escapes the quote that `{:?}` leaves alone.
    let quoted = format!("{value:?}");
    let debug_text = &quoted[1..quoted.len() - 1];
    let mut forms = BTreeSet::from([
        value.to_owned(),
        escape_for_json(value),
        escape_for_json(debug_text),
        base64.replace('+', "-").replace('/', "_"),
        base64,
    ]);
    // Programs differ in which signs they leave alone, and in how they write the hex digits.
    for kept in ["", "-._~"] {
        forms.insert(encode_for_url(value, kept, |byte| format!("%{byte:02X}")));
        forms.insert(encode_for_url(value, kept, |byte| format!("%{byte:02x}")));
    }
    forms
}

fn encode_for_url(value: &str, kept: &str, encode: impl Fn(u8) -> String) -> String {
    value
        .bytes()
        .map(|byte| match char::from(byte) {
            sign if sign.is_ascii_alphanumeric() || kept.contains(sign) => sign.to_string(),
            _ => encode(byte),
        })
        .collect()
}

/// Without the `=` at the end, so that it is found with and without them.
fn encode_base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let byte = |index: usize| u32::from(chunk.get(index).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        // 3 bytes make 4 digits, 2 make 3, 1 makes 2.
        for index in 0..=chunk.len() {
            text.push(char::from(DIGITS[(bits >> (18 - 6 * index) & 63) as usize]));
        }
    }
    text
}

fn escape_for_json(text: &str) -> String {
    let quoted = serde_json::Value::from(text).to_string();
    quoted[1..quoted.len() - 1].to_owned()
}
