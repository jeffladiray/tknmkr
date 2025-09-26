use regex::Regex;
use unicode_normalization::{UnicodeNormalization, is_nfc};

pub struct Normalizer {
    whitespace_regex: Regex,
    control_regex: Regex,
    normalize_unicode: bool,
    remove_extra_whitespaces: bool,
    add_dummy_prefix: bool,
    escape_whitespaces: bool,
}

impl Default for Normalizer {
    fn default() -> Self {
        Self::new()
    }
}

impl Normalizer {
    pub fn new() -> Self {
        Self {
            whitespace_regex: Regex::new(r"\s+").unwrap(),
            control_regex: Regex::new(r"[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]").unwrap(),
            normalize_unicode: true,
            remove_extra_whitespaces: true,
            add_dummy_prefix: true,
            escape_whitespaces: true,
        }
    }

    pub fn with_options(
        normalize_unicode: bool,
        remove_extra_whitespaces: bool,
        add_dummy_prefix: bool,
        escape_whitespaces: bool,
    ) -> Self {
        Self {
            whitespace_regex: Regex::new(r"\s+").unwrap(),
            control_regex: Regex::new(r"[\x00-\x08\x0B\x0C\x0E-\x1F\x7F]").unwrap(),
            normalize_unicode,
            remove_extra_whitespaces,
            add_dummy_prefix,
            escape_whitespaces,
        }
    }

    pub fn normalize(&self, input: &str) -> String {
        let mut text = input.to_string();

        // Remove control characters
        text = self.control_regex.replace_all(&text, "").to_string();

        // Unicode normalization (NFC)
        if self.normalize_unicode && !is_nfc(&text) {
            text = text.nfc().collect::<String>();
        }

        // Remove extra whitespaces
        if self.remove_extra_whitespaces {
            text = self.whitespace_regex.replace_all(&text, " ").to_string();
            text = text.trim().to_string();
        }

        // Add dummy prefix (SentencePiece convention)
        if self.add_dummy_prefix && !text.is_empty() {
            text = format!("▁{}", text);
        }

        // Escape whitespaces with meta symbol
        if self.escape_whitespaces {
            text = text.replace(' ', "▁");
        }

        text
    }

    pub fn denormalize(&self, tokens: &[String]) -> String {
        let mut result = tokens.join("");
        
        // Unescape whitespaces
        if self.escape_whitespaces {
            result = result.replace("▁", " ");
        }

        // Remove dummy prefix if present
        if self.add_dummy_prefix && result.starts_with(' ') {
            result = result[1..].to_string();
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize() {
        let normalizer = Normalizer::new();
        let input = "Hello   world!  ";
        let normalized = normalizer.normalize(input);
        assert_eq!(normalized, "▁Hello▁world!");
    }

    #[test]
    fn test_denormalize() {
        let normalizer = Normalizer::new();
        let tokens = vec!["▁Hello".to_string(), "▁world".to_string(), "!".to_string()];
        let denormalized = normalizer.denormalize(&tokens);
        assert_eq!(denormalized, "Hello world!");
    }
}
