// Compare Rust 1.98-compatible code with APIs stabilized in Rust 1.99 and 1.100.
//
// Run:
//   cargo run --example s34_rust_199_1100_features
//   cargo test --example s34_rust_199_1100_features

use std::convert::Infallible;
use std::sync::Arc;

fn remove_affixes_before(text: &str) -> &str {
    let without_prefix = text.strip_prefix("rust-").unwrap_or(text);
    without_prefix
        .strip_suffix("-stable")
        .unwrap_or(without_prefix)
}

fn remove_affixes_since_1_100(text: &str) -> &str {
    // Both methods return a slice of the original string, without allocating.
    text.trim_prefix("rust-").trim_suffix("-stable")
}

fn decode_before(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn decode_since_1_99(bytes: Vec<u8>) -> String {
    // Consuming the vector allows its buffer to be reused when the bytes are valid UTF-8.
    String::from_utf8_lossy_owned(bytes)
}

fn map_arc_before(value: &Arc<u32>) -> Arc<String> {
    Arc::new(value.to_string())
}

fn map_arc_since_1_100(value: Arc<u32>) -> Arc<String> {
    // Arc::map consumes this handle; any other cloned handles remain valid.
    Arc::map(value, |number| number.to_string())
}

fn main() {
    let version = "rust-1.100-stable";
    println!(
        "Affixes: before = {}, since 1.100 = {}",
        remove_affixes_before(version),
        remove_affixes_since_1_100(version)
    );

    let bytes = b"Rust 1.99".to_vec();
    let decoded_before = decode_before(&bytes);
    let decoded_now = decode_since_1_99(bytes);
    println!("UTF-8: before = {decoded_before}, since 1.99 = {decoded_now}");

    let shared = Arc::new(42_u32);
    let other_owner = Arc::clone(&shared);
    let mapped_before = map_arc_before(&shared);
    let mapped_now = map_arc_since_1_100(shared);
    println!(
        "Arc: before = {mapped_before}, since 1.100 = {mapped_now}, other owner = {other_owner}"
    );

    // Both error types describe a value that can never exist.
    let result_before: Result<u32, Infallible> = Ok(42);
    let result_since_1_100: Result<u32, !> = Ok(42);
    println!("Never type: before = {result_before:?}, since 1.100 = {result_since_1_100:?}");
}

#[cfg(test)]
mod tests {
    use super::{
        Arc, decode_before, decode_since_1_99, map_arc_before, map_arc_since_1_100,
        remove_affixes_before, remove_affixes_since_1_100,
    };

    #[test]
    fn affix_methods_match_for_present_absent_and_repeated_affixes() {
        for (input, expected) in [
            ("rust-1.100-stable", "1.100"),
            ("1.100", "1.100"),
            ("rust-rust-1.100-stable-stable", "rust-1.100-stable"),
            ("rust-1.100", "1.100"),
            ("1.100-stable", "1.100"),
        ] {
            assert_eq!(remove_affixes_before(input), expected);
            assert_eq!(remove_affixes_since_1_100(input), expected);
        }
    }

    #[test]
    fn lossy_decoding_matches_for_valid_and_invalid_utf8() {
        for (input, expected) in [
            (&b""[..], ""),
            (&b"Rust"[..], "Rust"),
            (&b"Rust \xff"[..], "Rust \u{fffd}"),
        ] {
            assert_eq!(decode_before(input), expected);
            assert_eq!(decode_since_1_99(input.to_vec()), expected);
        }
    }

    #[test]
    fn arc_mapping_keeps_other_owners_unchanged() {
        let shared = Arc::new(42_u32);
        let other_owner = Arc::clone(&shared);
        let before = map_arc_before(&shared);
        let after = map_arc_since_1_100(shared);

        assert_eq!(before.as_str(), "42");
        assert_eq!(after.as_str(), "42");
        assert_eq!(*other_owner, 42);
    }
}
