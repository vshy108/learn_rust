//! # Rustfinity: Number Formatting
//!
//! Challenge: https://github.com/rustfinity/rustfinity/tree/main/challenges/number-formatting
//!
//! Implement these formatting functions:
//!
//! - `format_padded`: zero-pad an `i32` to a minimum width; keep a negative sign before the zeros.
//! - `format_aligned`: right-align an `i32` in a minimum-width field, padding with spaces.
//! - `format_binary` and `format_binary_prefixed`: binary output without and with `0b`.
//! - `format_hex_lower` and `format_hex_upper_prefixed`: lowercase hex without a prefix and
//!   uppercase hex with a `0x` prefix.
//! - `format_octal`: octal output without a prefix.
//! - `format_float_precision`: fixed decimal output with exactly the requested precision.
//! - `format_scientific`: lowercase scientific notation.
//! - `format_currency`: dollars with two decimal places and a leading minus sign for negatives.
//!
//! Run: `cargo run --example rf_number_formatting`
//! Test this challenge: `cargo test --example rf_number_formatting`
//! Filter its tests: `cargo test --example rf_number_formatting format_padded`

#![allow(unused)]

/// Formats an integer with leading zeros to the specified width.
///
/// The number is padded with leading zeros to reach the specified width.
/// If the number is wider than the specified width, it is not truncated.
/// Negative numbers include the minus sign before the zeros.
pub fn format_padded(num: i32, width: usize) -> String {
    let mut result: String = num.to_string();
    // len() returns the number of bytes, not necessarily the number of characters.
    // For plain ASCII text, byte count and character count are the same.
    // For Unicode text, they may differ.
    let len = result.len();
    // usize - usize is negative, cannot use len - width that overflow
    // width.saturating_sub(len) should be ok, when negative it will become zero
    if len >= width {
        return result;
    }
    // rust no trinary expression
    // result.starts_with('-') as usize;
    let insert_index = if num.is_negative() { 1 } else { 0 };
    // insert_str not return result, 2nd argument is &str
    // as_str() from String to &str
    result.insert_str(insert_index, "0".repeat(width - len).as_str());

    result
}

/// Formats a number with right alignment in a field of the given width.
///
/// The number is right-aligned and padded with spaces on the left.
/// If the number is wider than the specified width, it is not truncated.
pub fn format_aligned(num: i32, width: usize) -> String {
    let mut result: String = num.to_string();
    let len = result.len();
    if len >= width {
        return result;
    }
    let padding_spaces = " ".repeat(width - len);
    result.insert_str(0, &padding_spaces);

    result
}

// String cannot throw Err, but Result can, first is Ok result type, second is Err type
pub fn format_base_less_than_ten(num: u32, base: u32) -> Result<String, &'static str> {
    if base <= 1 {
        // Err need return
        // NOTE: Reject base 1; this algorithm would not reduce the quotient and can loop forever.
        return Err("base must at least 2");
    }

    // if return in if, then better use if instead of else if for idiomatic guard clauses
    if base >= 10 {
        return Err("base must be less than ten");
    }
    if num == 0 {
        return Ok(String::from("0"));
    } else if num < base {
        return Ok(num.to_string());
    }
    let mut q = num / base;
    let mut r = num % base;
    let mut result = String::new();
    while q > 0 {
        // NOTE: Append digits in reverse order, then reverse once to avoid shifting each iteration.
        result.push_str(&(r.to_string()));
        // need to get remainder 1st
        r = q % base;
        q /= base;
    }

    if base == 2 {
        // the last remainder always 1
        result.push_str("1");
    } else {
        result.push_str(&(r.to_string()));
    }

    result = result.chars().rev().collect();

    Ok(result)
}

/// Formats an unsigned integer as binary without prefix.
///
/// Returns the binary representation as a string without the "0b" prefix.
pub fn format_binary(num: u32) -> String {
    // NOTE: dont use match OK, Err but directly return with .expect if it is never happen
    format_base_less_than_ten(num, 2).expect("base 2 is valid")
}

/// Formats an unsigned integer as binary with "0b" prefix.
///
/// Returns the binary representation as a string with the "0b" prefix.
pub fn format_binary_prefixed(num: u32) -> String {
    // String + &String to String + &str
    String::from("0b") + &format_binary(num)
}

fn decimal_to_hex_lower(num: u32) -> Result<String, &'static str> {
    match num {
        // NOTE: do not have to_char hence we use to_string and return String
        0..=9 => Ok(num.to_string()),
        10 => Ok(String::from("a")),
        11 => Ok(String::from("b")),
        12 => Ok(String::from("c")),
        13 => Ok(String::from("d")),
        14 => Ok(String::from("e")),
        15 => Ok(String::from("f")),
        // NOTE: Make the valid digit range explicit instead of silently returning an empty string.
        16.. => Err("hex digit must be between 0 and 15"),
    }
}

/// Formats an unsigned integer as lowercase hexadecimal without prefix.
///
/// Returns the hexadecimal representation as a string without the "0x" prefix.
/// Letters a-f are lowercase.
pub fn format_hex_lower(num: u32) -> String {
    const HEXADECIMAL_LENGTH: u32 = 16;

    if num == 0 {
        return String::from("0");
    }

    let mut q = num / HEXADECIMAL_LENGTH;
    let mut r = num % HEXADECIMAL_LENGTH;
    let mut result = String::new();

    while q > 0 {
        // use expect to unwrap value must be valid
        let digit = decimal_to_hex_lower(r).expect("remainder modulo 16 is a valid hex digit");
        result.push_str(&digit);
        // need to get remainder 1st
        r = q % HEXADECIMAL_LENGTH;
        q /= HEXADECIMAL_LENGTH;
    }

    let digit = decimal_to_hex_lower(r).expect("remainder modulo 16 is a valid hex digit");
    result.push_str(&digit);

    result = result.chars().rev().collect();

    result
}

/// Formats an unsigned integer as uppercase hexadecimal with "0x" prefix.
///
/// Returns the hexadecimal representation as a string with the "0x" prefix.
/// Letters A-F are uppercase.
pub fn format_hex_upper_prefixed(num: u32) -> String {
    const HEXADECIMAL_LENGTH: u32 = 16;

    if num == 0 {
        return String::from("0x0");
    }

    let mut q = num / HEXADECIMAL_LENGTH;
    let mut r = num % HEXADECIMAL_LENGTH;
    let mut result = String::new();

    while q > 0 {
        // to_ascii_uppercase instead of new function for upper case
        let digit = decimal_to_hex_lower(r)
            .expect("remainder modulo 16 is a valid hex digit")
            .to_ascii_uppercase();
        result.push_str(&digit);
        // need to get remainder 1st
        r = q % HEXADECIMAL_LENGTH;
        q /= HEXADECIMAL_LENGTH;
    }

    let digit = decimal_to_hex_lower(r)
        .expect("remainder modulo 16 is a valid hex digit")
        .to_ascii_uppercase();
    result.push_str(&digit);

    result = result.chars().rev().collect();

    String::from("0x") + &result
}

/// Formats an unsigned integer as octal without a prefix.
pub fn format_octal(num: u32) -> String {
    // Learn: the `o` format specifier selects base 8.
    format_base_less_than_ten(num, 8).expect("base 8 is valid")
}

fn carry_add_to_right_most(target: String) -> String {
    // bytes can have +1 to reach next number, chars cannot, b'9' + 1 not b'0'
    let mut rounded = target.into_bytes();
    // if carry settled then can stop
    let mut carry = true;

    for digit in rounded.iter_mut().rev() {
        // *digit to get the value from reference digit
        match *digit {
            b'.' | b'-' => continue,
            b'9' => *digit = b'0',
            b'0'..=b'8' => {
                *digit += 1;
                carry = false;
                break;
            }
            // panic that should never reach
            _ => unreachable!("the string contains decimal digits"),
        }
    }

    if carry {
        let sign_index = if rounded.first() == Some(&b'-') { 1 } else { 0 };
        // insert left most digit after - or not
        rounded.insert(sign_index, b'1');
    }

    // byte back to String by String::from_utf8
    let mut rounded = String::from_utf8(rounded).expect("decimal digits are valid UTF-8");

    // At precision 0, the existing string ends with a decimal point.
    if rounded.ends_with('.') {
        rounded.pop();
    }

    rounded
}

/// Formats a floating-point number with exactly the requested number of decimal places.
pub fn format_float_precision(num: f64, precision: usize) -> String {
    // Learn: precision controls digits after the decimal point and rounds when necessary.
    // round up to certain decimal places, precision can be zero, padding with zeroes if not enough precision
    // precision is number of digits after decimal point, decimal point is always .?
    if !num.is_finite() {
        return num.to_string();
    }

    let num_string = num.to_string();
    match num_string.split_once('.') {
        Some((integer_string, decimal_places_string)) => {
            let decimal_places_len = decimal_places_string.len();
            if decimal_places_len == precision {
                return num_string;
            } else if decimal_places_len < precision {
                let mut filled = num_string.to_owned();
                // generate padding 0 string with .repeat()
                filled.push_str(&"0".repeat(precision - decimal_places_len));

                return filled;
            } else {
                // if decimal_places_len > precision
                let mut decimal_places_chars: Vec<char> = decimal_places_string.chars().collect();
                // make vec of char with specified size with .truncate()
                decimal_places_chars.truncate(precision + 1);
                let last_removed_char: char = decimal_places_chars.pop().unwrap();

                // // &str to String with .to_owned()
                // let mut might_need_plus_one_string = integer_string.to_owned();
                // // String + char with .push()
                // might_need_plus_one_string.push('.');
                // // String + &str with .push_str()
                // might_need_plus_one_string
                //     // collect need turbofish if Rust does not know target data type
                //     .push_str(&decimal_places_chars.iter().collect::<String>());

                // the suffix dot still needed to add last decimal places 3. + 7 becomes 3.7
                let mut might_need_plus_one_string = integer_string.to_owned()
                    + "."
                    + &decimal_places_chars.iter().collect::<String>();

                let last_is_at_least_five = last_removed_char
                    // char to u32 with .to_digit(10)
                    .to_digit(10)
                    // if Some then proceed checking with .is_some_and()
                    .is_some_and(|digit| digit >= 5);
                if last_is_at_least_five {
                    // might_need_plus_one_string.push(last_removed_char);
                    // let factor = 10_f64.powi(precision as i32);
                    // .round() to round up
                    // let might_need_zero_padding =
                    //     ((might_need_plus_one_string.parse::<f64>().unwrap() * factor).round()
                    //         / factor);
                    // // 2 => 2.00, 1.9 => 1.90
                    // format_float_precision(might_need_zero_padding, precision)
                    // NOTE: Round the kept decimal digits with a carry instead of parsing and rounding through f64.
                    carry_add_to_right_most(might_need_plus_one_string)
                } else {
                    // The last character is a dot.
                    // 3.1 => 3 not 3.
                    if might_need_plus_one_string.ends_with('.') {
                        might_need_plus_one_string.pop();
                    }

                    return might_need_plus_one_string;
                }
            }
        }
        None => {
            if precision == 0 {
                return num_string;
            } else {
                return num_string + "." + &("0".repeat(precision));
            }
        }
    }
}

/// Formats a floating-point number in lowercase scientific notation.
pub fn format_scientific(num: f64) -> String {
    // Learn: scientific notation expresses a value as a coefficient times a power of ten.
    // NOTE: format using scientific notation.
    if num == 0f64 {
        return String::from("0e0");
    }

    let is_negative = if num < 0f64 { true } else { false };

    let mut power_10 = 0f64;
    let mut abs_num = num.abs();
    let significant_digits = abs_num
        .to_string()
        .bytes()
        .filter(|byte| byte.is_ascii_digit()) // . false for is_ascii_digit
        .skip_while(|&byte| byte == b'0')
        .count();
    while !(abs_num >= 1f64 && abs_num < 10f64) {
        if abs_num < 1f64 {
            abs_num *= 10f64;
            power_10 -= 1f64;
        } else {
            // might cause "1.2345000000000002"
            abs_num /= 10f64;
            power_10 += 1f64;
        }
    }

    let scaled_text = abs_num.to_string();
    let mut kept_digits = 0;
    let mut mantissa = String::new();

    for ch in scaled_text.chars() {
        if ch == '.' {
            if kept_digits < significant_digits {
                mantissa.push(ch);
            }
        } else if ch.is_ascii_digit() && kept_digits < significant_digits {
            mantissa.push(ch);
            kept_digits += 1;
        }
    }

    if mantissa.ends_with('.') {
        mantissa.pop();
    }

    if is_negative {
        return String::from("-") + &mantissa + &"e" + &power_10.to_string();
    }

    return mantissa + &"e" + &power_10.to_string();
}

/// Formats a dollar amount with two decimal places and a leading minus sign when negative.
pub fn format_currency(amount: f64) -> String {
    // Learn: place the sign before `$`; normalize the magnitude so -0.0 displays as $0.00.
    // NOTE: format the amount as currency.
    if amount == 0f64 {
        return String::from("$0.00");
    }

    if amount < 0f64 {
        return String::from("-$") + &format_float_precision(amount.abs(), 2);
    }

    String::from("$") + &format_float_precision(amount, 2)
}

// Example usage. The starter functions must be implemented before running this example.
fn main() {
    // Padding with zeros
    println!("format_padded(42, 5) = {}", format_padded(42, 5));

    // Right alignment
    println!("format_aligned(42, 5) = '{}'", format_aligned(42, 5));

    // Binary formatting
    println!("format_binary(10) = {}", format_binary(10));
    println!(
        "format_binary_prefixed(10) = {}",
        format_binary_prefixed(10)
    );

    // Hexadecimal formatting
    println!("format_hex_lower(255) = {}", format_hex_lower(255));
    println!(
        "format_hex_upper_prefixed(255) = {}",
        format_hex_upper_prefixed(255)
    );

    // Octal formatting
    println!("format_octal(8) = {}", format_octal(8));

    // Float precision
    println!(
        "format_float_precision(3.14159, 2) = {}",
        format_float_precision(3.14159, 2)
    );

    // Scientific notation
    println!("format_scientific(1234.5) = {}", format_scientific(1234.5));

    // Currency
    println!("format_currency(19.99) = {}", format_currency(19.99));
    println!("format_currency(-5.5) = {}", format_currency(-5.5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_padded_cases() {
        assert_eq!(format_padded(42, 5), "00042");
        assert_eq!(format_padded(-7, 4), "-007");
        assert_eq!(format_padded(12345, 3), "12345");
        assert_eq!(format_padded(0, 3), "000");
        assert_eq!(format_padded(42, 0), "42");
    }

    #[test]
    fn format_aligned_cases() {
        assert_eq!(format_aligned(42, 5), "   42");
        assert_eq!(format_aligned(-7, 5), "   -7");
        assert_eq!(format_aligned(12345, 3), "12345");
        assert_eq!(format_aligned(0, 3), "  0");
        assert_eq!(format_aligned(42, 0), "42");
    }

    #[test]
    fn format_binary_cases() {
        assert_eq!(format_binary(0), "0");
        assert_eq!(format_binary(1), "1");
        assert_eq!(format_binary(10), "1010");
        assert_eq!(format_binary(255), "11111111");
        assert_eq!(format_binary(256), "100000000");
    }

    #[test]
    fn format_binary_prefixed_cases() {
        assert_eq!(format_binary_prefixed(0), "0b0");
        assert_eq!(format_binary_prefixed(10), "0b1010");
        assert_eq!(format_binary_prefixed(255), "0b11111111");
    }

    #[test]
    fn format_hex_lower_cases() {
        assert_eq!(format_hex_lower(0), "0");
        assert_eq!(format_hex_lower(16), "10");
        assert_eq!(format_hex_lower(171), "ab");
        assert_eq!(format_hex_lower(3_735_928_559), "deadbeef");
    }

    #[test]
    fn format_hex_upper_prefixed_cases() {
        assert_eq!(format_hex_upper_prefixed(0), "0x0");
        assert_eq!(format_hex_upper_prefixed(255), "0xFF");
        assert_eq!(format_hex_upper_prefixed(171), "0xAB");
        assert_eq!(format_hex_upper_prefixed(3_735_928_559), "0xDEADBEEF");
    }

    #[test]
    fn format_octal_cases() {
        assert_eq!(format_octal(0), "0");
        assert_eq!(format_octal(8), "10");
        assert_eq!(format_octal(63), "77");
        assert_eq!(format_octal(493), "755");
        assert_eq!(format_octal(420), "644");
    }

    #[test]
    fn format_float_precision_cases() {
        assert_eq!(format_float_precision(3.14159, 2), "3.14");
        assert_eq!(format_float_precision(2.5, 4), "2.5000");
        assert_eq!(format_float_precision(-1.5, 1), "-1.5");
        assert_eq!(format_float_precision(0.0, 3), "0.000");
        assert_eq!(format_float_precision(1.999, 2), "2.00");
        assert_eq!(format_float_precision(-1.999, 2), "-2.00");
        assert_eq!(format_float_precision(1.899, 2), "1.90");
        assert_eq!(format_float_precision(3.7, 0), "4");
        assert_eq!(format_float_precision(3.1, 0), "3");

        // Carry across multiple 9s.
        assert_eq!(format_float_precision(9.999, 2), "10.00");
        assert_eq!(format_float_precision(-1.999, 2), "-2.00");

        // Precision zero.
        assert_eq!(format_float_precision(3.4, 0), "3");
        assert_eq!(format_float_precision(-3.5, 0), "-4");

        // Keep trailing zeros after rounding.
        assert_eq!(format_float_precision(1.995, 2), "2.00");

        // Small value rounding up.
        assert_eq!(format_float_precision(0.0009, 3), "0.001");

        // Non-finite values.
        assert_eq!(format_float_precision(f64::INFINITY, 2), "inf");
        assert_eq!(format_float_precision(f64::NEG_INFINITY, 2), "-inf");
        assert_eq!(format_float_precision(f64::NAN, 2), "NaN");
    }

    #[test]
    fn format_scientific_cases() {
        assert_eq!(format_scientific(1234.5), "1.2345e3");
        assert_eq!(format_scientific(0.00123), "1.23e-3");
        assert_eq!(format_scientific(1.0), "1e0");
        assert_eq!(format_scientific(-5000.0), "-5e3");
        assert_eq!(format_scientific(0.0), "0e0");
    }

    #[test]
    fn format_currency_cases() {
        assert_eq!(format_currency(19.99), "$19.99");
        assert_eq!(format_currency(-5.5), "-$5.50");
        assert_eq!(format_currency(1000.0), "$1000.00");
        assert_eq!(format_currency(9.999), "$10.00");
        assert_eq!(format_currency(-0.99), "-$0.99");
        assert_eq!(format_currency(-0.0), "$0.00");
    }

    #[test]
    fn integration_format_table_columns() {
        let values = [1, 23, 456, 7890];
        let formatted: Vec<String> = values
            .iter()
            .map(|&value| format_aligned(value, 6))
            .collect();
        assert_eq!(formatted, ["     1", "    23", "   456", "  7890"]);
    }

    #[test]
    fn integration_format_same_integer_in_multiple_bases() {
        assert_eq!(format_binary(42), "101010");
        assert_eq!(format_hex_lower(42), "2a");
        assert_eq!(format_octal(42), "52");
    }

    #[test]
    fn integration_format_currency_total() {
        let total = 29.99 * (1.0 + 0.08);
        assert_eq!(format_currency(total), "$32.39");
    }
}
