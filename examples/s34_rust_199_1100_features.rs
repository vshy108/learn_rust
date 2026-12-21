// Compare Rust 1.98-compatible code with APIs stabilized in Rust 1.99 and 1.100.
// The repository uses Rust 1.100.1, a patch release with no new stable APIs.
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
    // Each method removes at most one exact match and returns a borrowed slice.
    // Use trim_start_matches or trim_end_matches to remove repeated matches.
    text.trim_prefix("rust-").trim_suffix("-stable")
}

fn decode_before(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn decode_since_1_99(bytes: Vec<u8>) -> String {
    // Consuming the vector lets String reuse its buffer for valid UTF-8.
    // Invalid sequences become U+FFFD. Use String::from_utf8 to reject them instead.
    String::from_utf8_lossy_owned(bytes)
}

fn map_arc_before(value: &Arc<u32>) -> Arc<String> {
    Arc::new(value.to_string())
}

fn map_arc_since_1_100(value: Arc<u32>) -> Arc<String> {
    // This consumes one handle, not the shared value. The String goes in a new Arc;
    // other owners still see the original number.
    Arc::map(value, |number| number.to_string())
}

fn row_labels_before(count: usize) -> Vec<String> {
    (0..count).map(|index| format!("row-{index}")).collect()
}

fn row_labels_since_1_100(count: usize) -> Vec<String> {
    // Use from_fn when you know the length and want one value per index.
    // Use an iterator pipeline when filtering or transforming an existing sequence.
    Vec::from_fn(count, |index| format!("row-{index}"))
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

    // Infallible is an alias for ! on Rust 1.100. Use ! to say directly
    // that this Result cannot contain an error value.
    let result_before: Result<u32, Infallible> = Ok(42);
    let result_since_1_100: Result<u32, !> = Ok(42);
    println!("Never type: before = {result_before:?}, since 1.100 = {result_since_1_100:?}");

    println!(
        "Indexed vector: before = {:?}, since 1.100 = {:?}",
        row_labels_before(3),
        row_labels_since_1_100(3)
    );

    let mut visible = false;
    let visible_before = !visible;
    // toggle mutates the bool in place instead of spelling out `visible = !visible`.
    visible.toggle();
    println!("Toggle: before = {visible_before}, since 1.100 = {visible}");
}

#[cfg(test)]
mod tests {
    use super::{
        Arc, decode_before, decode_since_1_99, map_arc_before, map_arc_since_1_100,
        remove_affixes_before, remove_affixes_since_1_100, row_labels_before,
        row_labels_since_1_100,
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

    #[test]
    fn indexed_vector_matches_the_iterator_for_empty_and_populated_rows() {
        assert!(row_labels_since_1_100(0).is_empty());
        assert_eq!(row_labels_since_1_100(3), row_labels_before(3));
        assert_eq!(row_labels_since_1_100(3), ["row-0", "row-1", "row-2"]);
    }
}
