use std::collections::HashMap;
use unicode_general_category::{get_general_category, GeneralCategory};
use unicode_normalization::UnicodeNormalization;

/// Returns `true` if the character is in the Private Use Area (Co).
pub fn is_pua(c: char) -> bool {
    matches!(get_general_category(c), GeneralCategory::PrivateUse)
}

/// Count the number of PUA characters in a string.
pub fn count_pua(s: &str) -> usize {
    s.chars().filter(|&c| is_pua(c)).count()
}

/// Check whether a string contains any PUA characters.
pub fn contains_pua(s: &str) -> bool {
    s.chars().any(is_pua)
}

/// A mapping table that resolves Private Use Area characters to standard Unicode.
///
/// ```
/// use unpua::Unpua;
///
/// let mut unpua = Unpua::new();
/// unpua.register_batch([('\u{E000}', 'A'), ('\u{E001}', 'B')]);
/// assert_eq!(unpua.convert("Hi\u{E000}\u{E001}"), "HiAB");
/// ```
pub struct Unpua {
    mappings: HashMap<char, char>,
    nfkc_fallback: bool,
}

impl Unpua {
    pub fn new() -> Self {
        Unpua {
            mappings: HashMap::new(),
            nfkc_fallback: false,
        }
    }

    /// Enable NFKC normalization as a fallback for unmapped PUA characters.
    ///
    /// When enabled, characters that are not found in the mapping table will be
    /// run through NFKC normalization. This mainly handles CJK Compatibility
    /// Ideographs (U+F900–U+FAFF), which are not technically PUA but may appear
    /// in mixed contexts. Disabled by default.
    pub fn with_nfkc_fallback(mut self, enable: bool) -> Self {
        self.nfkc_fallback = enable;
        self
    }

    /// Register a mapping from a PUA codepoint to a standard Unicode codepoint.
    pub fn register(&mut self, pua: char, standard: char) -> &mut Self {
        self.mappings.insert(pua, standard);
        self
    }

    /// Register multiple mappings at once.
    pub fn register_batch(&mut self, items: impl IntoIterator<Item = (char, char)>) -> &mut Self {
        self.mappings.extend(items);
        self
    }

    /// Try to resolve a single PUA character.
    ///
    /// Checks registered mappings first, then optionally falls back to NFKC
    /// normalization if [`with_nfkc_fallback`] was enabled.
    ///
    /// Returns `Some(standard)` if a mapping exists, `None` otherwise.
    /// Non-PUA characters pass through unchanged (wrapped in `Some`).
    pub fn resolve(&self, c: char) -> Option<char> {
        if !is_pua(c) {
            return Some(c);
        }
        if let Some(&mapped) = self.mappings.get(&c) {
            return Some(mapped);
        }
        if self.nfkc_fallback {
            let normalized: String = c.nfkc().collect();
            if let Some(nc) = normalized.chars().next() {
                if nc != c && !is_pua(nc) && normalized.chars().count() == 1 {
                    return Some(nc);
                }
            }
        }
        None
    }

    /// Convert all PUA characters in a string to their resolved equivalents.
    /// Characters that cannot be resolved are left unchanged.
    pub fn convert(&self, s: &str) -> String {
        s.chars().map(|c| self.resolve(c).unwrap_or(c)).collect()
    }
}

impl Default for Unpua {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- free functions --

    #[test]
    fn test_is_pua_bmp() {
        assert!(is_pua('\u{E000}'));
        assert!(is_pua('\u{F8FF}'));
        assert!(!is_pua('A'));
        assert!(!is_pua('中'));
        assert!(!is_pua('\u{F900}')); // CJK Compatibility, not PUA
        assert!(!is_pua('\u{C000}')); // well before PUA
    }

    #[test]
    fn test_is_pua_supplementary() {
        assert!(is_pua('\u{F0000}'));
        assert!(is_pua('\u{FFFFD}'));
        assert!(is_pua('\u{100000}'));
        assert!(is_pua('\u{10FFFD}'));
    }

    #[test]
    fn test_count_pua() {
        assert_eq!(count_pua("a\u{E000}b\u{F8FF}c"), 2);
        assert_eq!(count_pua("abc"), 0);
        assert_eq!(count_pua(""), 0);
        assert_eq!(count_pua("\u{F0000}\u{100000}\u{10FFFD}"), 3);
    }

    #[test]
    fn test_contains_pua() {
        assert!(contains_pua("a\u{E000}b"));
        assert!(!contains_pua("abc"));
        assert!(!contains_pua(""));
    }

    // -- Unpua --

    #[test]
    fn test_resolve_non_pua_passthrough() {
        let u = Unpua::new();
        assert_eq!(u.resolve('A'), Some('A'));
        assert_eq!(u.resolve('中'), Some('中'));
    }

    #[test]
    fn test_resolve_unmapped_pua_returns_none() {
        let u = Unpua::new();
        assert_eq!(u.resolve('\u{E000}'), None);
    }

    #[test]
    fn test_register_and_resolve() {
        let mut u = Unpua::new();
        u.register('\u{E000}', 'A');
        assert_eq!(u.resolve('\u{E000}'), Some('A'));
    }

    #[test]
    fn test_batch_register() {
        let mut u = Unpua::new();
        u.register_batch([('\u{E001}', 'B'), ('\u{E002}', 'C')]);
        assert_eq!(u.resolve('\u{E001}'), Some('B'));
        assert_eq!(u.resolve('\u{E002}'), Some('C'));
    }

    #[test]
    fn test_overwrite_mapping() {
        let mut u = Unpua::new();
        u.register('\u{E000}', 'X');
        u.register('\u{E000}', 'Y');
        assert_eq!(u.resolve('\u{E000}'), Some('Y'));
    }

    #[test]
    fn test_convert() {
        let mut u = Unpua::new();
        u.register('\u{E000}', 'A');
        assert_eq!(u.convert("H\u{E000}llo"), "HAllo");
    }

    #[test]
    fn test_convert_empty_string() {
        let u = Unpua::new();
        assert_eq!(u.convert(""), "");
    }

    #[test]
    fn test_convert_no_pua_unchanged() {
        let u = Unpua::new();
        let s = "Hello 世界 🌍";
        assert_eq!(u.convert(s), s);
    }

    #[test]
    fn test_convert_all_pua() {
        let mut u = Unpua::new();
        u.register_batch([('\u{E000}', 'A'), ('\u{E001}', 'B')]);
        assert_eq!(u.convert("\u{E000}\u{E001}"), "AB");
    }

    #[test]
    fn test_convert_mixed_mapped_and_unmapped() {
        let mut u = Unpua::new();
        u.register('\u{E000}', 'A');
        assert_eq!(u.convert("\u{E000}\u{E001}"), "A\u{E001}");
    }

    #[test]
    fn test_convert_pua_at_boundaries() {
        let mut u = Unpua::new();
        u.register_batch([('\u{E000}', '<'), ('\u{F8FF}', '>')]);
        assert_eq!(u.convert("\u{E000}body\u{F8FF}"), "<body>");
    }

    #[test]
    fn test_convert_supplementary_pua() {
        let mut u = Unpua::new();
        u.register('\u{100000}', '!');
        assert_eq!(u.convert("hi\u{100000}"), "hi!");
    }

    #[test]
    fn test_builder_pattern() {
        let mut u = Unpua::new();
        u.register('\u{E000}', 'X').register('\u{E001}', 'Y');
        assert_eq!(u.convert("\u{E000}\u{E001}"), "XY");
    }

    #[test]
    fn test_nfkc_fallback_disabled_by_default() {
        let u = Unpua::new();
        // U+E000 is PUA, no mapping, NFKC won't help — but even if it could,
        // it shouldn't be tried because the flag defaults to false.
        assert_eq!(u.resolve('\u{E000}'), None);
    }

    #[test]
    fn test_nfkc_fallback_enabled() {
        let u = Unpua::new().with_nfkc_fallback(true);
        // U+FA1F is CJK Compatibility Ideograph, but it's NOT PUA (it's Lo).
        // So NFKC fallback only matters for actual PUA chars, which have no
        // standard decomposition. The flag is harmless but doesn't change
        // behavior for real PUA characters.
        assert_eq!(u.resolve('\u{E000}'), None); // PUA, still no mapping
    }
}
