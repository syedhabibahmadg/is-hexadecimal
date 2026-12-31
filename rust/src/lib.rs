/// Checks the first character for an ASCII hexadecimal digit.
pub fn is_hexadecimal(input: &str) -> bool {
    input.as_bytes().first().is_some_and(u8::is_ascii_hexdigit)
}

/// Checks a numeric code point using the original JavaScript range comparisons.
pub fn is_hexadecimal_code(code: f64) -> bool {
    (48.0..=57.0).contains(&code)
        || (65.0..=70.0).contains(&code)
        || (97.0..=102.0).contains(&code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_upstream() {
        for line in include_str!("fixtures.txt").lines() {
            let (kind, fields) = line.split_once('|').unwrap();
            let (value, expected) = fields.rsplit_once('|').unwrap();
            let actual = match kind {
                "text" => is_hexadecimal(value),
                "code" => is_hexadecimal_code(value.parse().unwrap()),
                _ => panic!("unknown fixture type"),
            };
            assert_eq!(actual, expected == "true", "{line}");
        }
    }
}
