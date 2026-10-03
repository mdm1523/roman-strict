use roman_core::{parse, to_roman, RomanError};

#[test]
fn parses_standard_values() {
    assert_eq!(parse("MCMXCIV").unwrap(), 1994);
    assert_eq!(parse("XLII").unwrap(), 42);
    assert_eq!(parse("MMXXIV").unwrap(), 2024);
}

#[test]
fn writes_canonical_values() {
    assert_eq!(to_roman(1994).unwrap(), "MCMXCIV");
    assert_eq!(to_roman(9).unwrap(), "IX");
    assert_eq!(to_roman(3999).unwrap(), "MMMCMXCIX");
}

#[test]
fn rejects_non_canonical_subtractive_forms() {
    assert!(matches!(parse("IIII"), Err(RomanError::NotCanonical(_))));
    assert!(matches!(parse("VX"), Err(RomanError::NotCanonical(_))));
    assert!(matches!(parse("IM"), Err(RomanError::NotCanonical(_))));
}

#[test]
fn rejects_empty_and_unknown_symbols() {
    assert_eq!(parse(""), Err(RomanError::Empty));
    assert_eq!(parse("MCMA"), Err(RomanError::InvalidCharacter('A')));
}

#[test]
fn rejects_out_of_range_numbers() {
    assert_eq!(to_roman(0), Err(RomanError::OutOfRange(0)));
    assert_eq!(to_roman(4000), Err(RomanError::OutOfRange(4000)));
    assert!(matches!(parse("MMMM"), Err(RomanError::OutOfRange(4000))));
}

#[test]
fn round_trips_all_values() {
    for value in 1..=3999 {
        let numeral = to_roman(value).unwrap();
        assert_eq!(parse(&numeral).unwrap(), value, "{numeral}");
    }
}
