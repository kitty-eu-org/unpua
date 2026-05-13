# unpua

Resolve Private Use Area (PUA) characters to standard Unicode.

PUA characters (U+E000–U+F8FF, U+F0000–U+FFFFD, U+100000–U+10FFFD) are codepoints reserved for private agreements. They have no standard meaning — old fonts, legacy encodings, and vendor-specific systems use them as stand-ins for real characters. This library maps them back.

## Usage

```rust
use unpua::{is_pua, contains_pua, count_pua, Unpua};

// Free functions — no setup needed
assert!(is_pua('\u{E000}'));
assert!(contains_pua("a\u{E000}b"));
assert_eq!(count_pua("a\u{E000}b\u{F8FF}c"), 2);

// Build a mapping table and convert
let mut u = Unpua::new();
u.register_batch([
    ('\u{E000}', '中'),
    ('\u{E001}', '文'),
]);

assert_eq!(u.convert("\u{E000}\u{E001}"), "中文");
assert_eq!(u.resolve('\u{E000}'), Some('中'));

// Unmapped PUA characters are left unchanged
assert_eq!(u.convert("a\u{E000}\u{E002}b"), "a中\u{E002}b");
```

## API

### Free functions

| Function | Signature |
|----------|-----------|
| `is_pua` | `fn(c: char) -> bool` |
| `contains_pua` | `fn(s: &str) -> bool` |
| `count_pua` | `fn(s: &str) -> usize` |

### `Unpua` struct

| Method | Description |
|--------|-------------|
| `new()` | Create an empty mapping table |
| `register(pua, standard)` | Add a single mapping (chainable) |
| `register_batch(items)` | Add multiple mappings (chainable) |
| `resolve(c) -> Option<char>` | Resolve one character (non-PUA pass through) |
| `convert(s) -> String` | Convert all PUA characters in a string |
| `with_nfkc_fallback(bool)` | Enable NFKC fallback (disabled by default) |

## NFKC fallback

Disabled by default. Enable it with `Unpua::new().with_nfkc_fallback(true)`.

When enabled, unmapped PUA characters are run through NFKC normalization as a last resort. This costs ~28 ns per character and rarely helps (real PUA characters have no standard decomposition), so it's off by default.

```rust
// Default: no NFKC, unmapped PUA resolves in ~1.6 ns
let u = Unpua::new();
assert_eq!(u.resolve('\u{E000}'), None);

// With NFKC: unmapped PUA resolves in ~28 ns
let u = Unpua::new().with_nfkc_fallback(true);
```

## Performance

| Operation | Time |
|-----------|------|
| `is_pua` | ~750 ps |
| `resolve` (non-PUA) | ~1.5 ns |
| `resolve` (mapped, 1 or 10k entries) | ~4.4 ns |
| `resolve` (unmapped, default) | ~1.6 ns |
| `convert` (10 KB, no PUA) | ~20 µs (~470 MiB/s) |
| `contains_pua` (100 KB, PUA at start) | ~1.5 ns (early exit) |
| `contains_pua` (100 KB, no PUA) | ~50 µs (~1.8 GiB/s) |

Run benchmarks locally: `cargo bench`

## License

MIT
