# Rust Cheatsheet

## Run

```bash
cargo run --example s01_println_macro
cargo run --example s34_rust_199_1100_features
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --all --check
```

The [release example](examples/s34_rust_199_1100_features.rs) shows when to use
exact affix removal, owned lossy UTF-8 decoding, and index-based vector construction.

## Ownership

```rust
let value = String::from("hello");
let moved = value;
// value is no longer usable here.

let borrowed = &moved;
println!("{borrowed}");
```

## Result And Option

```rust
fn parse_count(input: &str) -> Result<i32, std::num::ParseIntError> {
    input.trim().parse()
}

let maybe_first = [1, 2, 3].first().copied();
```

## Iterators

```rust
let doubled: Vec<_> = [1, 2, 3]
    .into_iter()
    .map(|n| n * 2)
    .collect();
```

## Traits

```rust
trait Describe {
    fn describe(&self) -> String;
}
```

## Tests

```rust
#[test]
fn adds_numbers() {
    assert_eq!(2 + 2, 4);
}
```