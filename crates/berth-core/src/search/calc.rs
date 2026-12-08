//! Calculator and web search address for the search box.
//!
//! It parses and prints arithmetic and builds a URL; it does not open the
//! browser and has no notion of variables or functions.

/// Longest expression accepted, which also bounds the parser's recursion.
const MAX_LEN: usize = 200;

/// Evaluates an arithmetic expression typed in the search box.
///
/// Supports `+ - * / ^ %` (`%` is the modulo), the signs `×`, `÷` and `−`,
/// parentheses and unary minus; decimals take a comma or a point. Returns
/// `None` for a lone number (it is not a calculation), a date or phone number
/// such as `2024-12-07`, invalid syntax, a non-finite result or text longer than
/// 200 characters.
pub fn evaluate(text: &str) -> Option<f64> {
    if text.chars().count() > MAX_LEN || is_dashed_number(text) {
        return None;
    }
    let mut parser = Parser {
        chars: text.chars().collect(),
        pos: 0,
        has_operator: false,
    };
    let value = parser.expr()?;
    parser.skip_spaces();
    let done = parser.pos == parser.chars.len();
    (done && parser.has_operator && value.is_finite()).then_some(value)
}

/// Whether `text` is three or more digit groups joined by `-` with nothing else, not
/// even a space: `2024-12-07` or `06-12-34-56` is a date or a phone number typed to be
/// found, not a subtraction. A single `12-7` stays a calculation, and so does any text
/// with spaces, another operator, parentheses or a decimal separator.
fn is_dashed_number(text: &str) -> bool {
    let groups: Vec<&str> = text.trim().split('-').collect();
    groups.len() >= 3
        && groups
            .iter()
            .all(|g| !g.is_empty() && g.bytes().all(|b| b.is_ascii_digit()))
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    has_operator: bool,
}

impl Parser {
    fn skip_spaces(&mut self) {
        while self.chars.get(self.pos).is_some_and(|c| c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn eat(&mut self, accepted: &[char]) -> Option<char> {
        self.skip_spaces();
        let c = *self.chars.get(self.pos)?;
        accepted.contains(&c).then(|| {
            self.pos += 1;
            c
        })
    }

    fn expr(&mut self) -> Option<f64> {
        let mut left = self.term()?;
        while let Some(op) = self.eat(&['+', '-', '−']) {
            self.has_operator = true;
            let right = self.term()?;
            left = if op == '+' {
                left + right
            } else {
                left - right
            };
        }
        Some(left)
    }

    fn term(&mut self) -> Option<f64> {
        let mut left = self.unary()?;
        while let Some(op) = self.eat(&['*', '×', '/', '÷', '%']) {
            self.has_operator = true;
            let right = self.unary()?;
            left = match op {
                '*' | '×' => left * right,
                '/' | '÷' => left / right,
                _ => left % right,
            };
        }
        Some(left)
    }

    fn unary(&mut self) -> Option<f64> {
        if self.eat(&['-', '−']).is_some() {
            return self.unary().map(|v| -v);
        }
        self.power()
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.atom()?;
        if self.eat(&['^']).is_some() {
            self.has_operator = true;
            let exponent = self.unary()?;
            return Some(base.powf(exponent));
        }
        Some(base)
    }

    fn atom(&mut self) -> Option<f64> {
        if self.eat(&['(']).is_some() {
            let value = self.expr()?;
            return self.eat(&[')']).map(|_| value);
        }
        self.skip_spaces();
        let start = self.pos;
        let mut seen_separator = false;
        while let Some(&c) = self.chars.get(self.pos) {
            let is_separator = c == ',' || c == '.';
            if !c.is_ascii_digit() && !(is_separator && !seen_separator) {
                break;
            }
            seen_separator |= is_separator;
            self.pos += 1;
        }
        let literal: String = self.chars[start..self.pos]
            .iter()
            .map(|&c| if c == ',' { '.' } else { c })
            .collect();
        literal.parse().ok()
    }
}

/// Prints `value` the French way: an integer up to 1e15 in full, otherwise at most
/// 10 significant digits, no trailing zeros, a decimal comma, and `1,5e20` style
/// outside 1e-6 to 1e15.
pub fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    // Below 2^53 every integer is exact in an f64, and 1e15 is below it, so the cast
    // loses nothing: `1234567891*11` must not print as 13580246800.
    if value.fract() == 0.0 && value.abs() <= 1e15 {
        return (value as i64).to_string();
    }
    let scientific = format!("{:.9e}", value.abs());
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("`{:e}` always writes an exponent");
    let exponent: i32 = exponent.parse().expect("`{:e}` exponent is an integer");
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let sign = if value < 0.0 { "-" } else { "" };

    if value.abs() > 1e15 || value.abs() < 1e-6 {
        let (first, rest) = digits.split_at(1);
        let fraction = if rest.is_empty() {
            String::new()
        } else {
            format!(",{rest}")
        };
        return format!("{sign}{first}{fraction}e{exponent}");
    }
    if exponent < 0 {
        let zeros = "0".repeat(exponent.unsigned_abs() as usize - 1);
        return format!("{sign}0,{zeros}{digits}");
    }
    let int_len = exponent as usize + 1;
    if digits.len() <= int_len {
        let zeros = "0".repeat(int_len - digits.len());
        return format!("{sign}{digits}{zeros}");
    }
    let (int, fraction) = digits.split_at(int_len);
    format!("{sign}{int},{fraction}")
}

/// Builds the web search address for `query`.
///
/// Every UTF-8 byte except `A-Z a-z 0-9 - _ . ~` is percent-encoded, and a
/// space becomes `+`, so the query cannot inject parameters.
pub fn web_url(query: &str) -> String {
    let mut url = String::from("https://www.google.com/search?q=");
    for byte in query.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                url.push(byte as char)
            }
            b' ' => url.push('+'),
            _ => url.push_str(&format!("%{byte:02X}")),
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calc_basic() {
        assert_eq!(evaluate("12*7"), Some(84.0));
        assert_eq!(evaluate("1,5 + 2"), Some(3.5));
        assert_eq!(evaluate("(1+2)×3"), Some(9.0));
        assert_eq!(evaluate("2^3^2"), Some(512.0));
        assert_eq!(evaluate("-2^2"), Some(-4.0));
        assert_eq!(evaluate("10 % 4"), Some(2.0));
        assert_eq!(evaluate("7 ÷ 2"), Some(3.5));
    }

    #[test]
    fn calc_rejects_garbage() {
        for t in [
            "",
            "42",
            "2+",
            "((",
            "1/0",
            "abc",
            "2++",
            "chrome",
            &"1+".repeat(150),
        ] {
            assert_eq!(evaluate(t), None, "{t}");
        }
    }

    #[test]
    fn numbers_print_the_french_way() {
        assert_eq!(format_number(84.0), "84");
        assert_eq!(format_number(3.5), "3,5");
        assert_eq!(format_number(1.0 / 3.0), "0,3333333333");
        assert_eq!(format_number(-0.0), "0");
        assert_eq!(format_number(1.5e20), "1,5e20");
    }

    #[test]
    fn web_url_encodes_everything() {
        assert_eq!(
            web_url("météo paris"),
            "https://www.google.com/search?q=m%C3%A9t%C3%A9o+paris"
        );
        assert_eq!(
            web_url("a&b=c%\"#"),
            "https://www.google.com/search?q=a%26b%3Dc%25%22%23"
        );
    }

    #[test]
    fn deep_nesting_within_the_limit_is_fine() {
        let text = format!("{}1+1{}", "(".repeat(98), ")".repeat(98));
        assert_eq!(evaluate(&text), Some(2.0));
    }

    #[test]
    fn integers_print_exactly_up_to_1e15() {
        assert_eq!(
            evaluate("1234567891*11").map(format_number).as_deref(),
            Some("13580246801")
        );
        assert_eq!(format_number(-999_999_999_999_999.0), "-999999999999999");
        assert_eq!(format_number(1e15), "1000000000000000");
    }

    #[test]
    fn dates_and_phone_numbers_are_not_calculations() {
        assert_eq!(evaluate("2024-12-07"), None);
        assert_eq!(evaluate("06-12-34-56"), None);
        assert_eq!(evaluate("12-7"), Some(5.0));
        assert_eq!(evaluate("2024-12-07+1"), Some(2006.0));
        assert_eq!(evaluate("10 - 2 - 3"), Some(5.0));
        assert_eq!(evaluate("1,5-1-0,5"), Some(0.0));
    }

    #[test]
    fn negative_numbers_and_rounding_carry() {
        assert_eq!(format_number(-3.5), "-3,5");
        assert_eq!(format_number(9.99999999999), "10");
    }
}
