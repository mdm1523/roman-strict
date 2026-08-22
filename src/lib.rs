use std::fmt;

const NUMERAL_TABLE: &[(u32, &str)] = &[
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RomanError {
    Empty,
    InvalidCharacter(char),
    OutOfRange(u32),
    NotCanonical(String),
}

impl fmt::Display for RomanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RomanError::Empty => write!(f, "input is empty"),
            RomanError::InvalidCharacter(ch) => {
                write!(f, "invalid Roman numeral character: {ch}")
            }
            RomanError::OutOfRange(value) => {
                write!(f, "value {value} is outside 1..=3999")
            }
            RomanError::NotCanonical(input) => {
                write!(f, "non-canonical Roman numeral: {input}")
            }
        }
    }
}

impl std::error::Error for RomanError {}

fn symbol_value(symbol: char) -> Option<i32> {
    match symbol {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        'C' => Some(100),
        'D' => Some(500),
        'M' => Some(1000),
        _ => None,
    }
}

pub fn parse(input: &str) -> Result<u32, RomanError> {
    if input.is_empty() {
        return Err(RomanError::Empty);
    }

    let symbols: Vec<char> = input.chars().collect();
    let mut total = 0i32;

    for (index, symbol) in symbols.iter().enumerate() {
        let value = symbol_value(*symbol).ok_or(RomanError::InvalidCharacter(*symbol))?;
        let next = symbols
            .get(index + 1)
            .and_then(|next_symbol| symbol_value(*next_symbol));

        if let Some(next_value) = next {
            if value < next_value {
                total -= value;
            } else {
                total += value;
            }
        } else {
            total += value;
        }
    }

    if total <= 0 || total > 3999 {
        return Err(RomanError::OutOfRange(total.max(0) as u32));
    }

    let value = total as u32;
    if to_roman(value)? != input {
        return Err(RomanError::NotCanonical(input.to_string()));
    }

    Ok(value)
}

pub fn to_roman(mut value: u32) -> Result<String, RomanError> {
    if !(1..=3999).contains(&value) {
        return Err(RomanError::OutOfRange(value));
    }

    let mut output = String::new();
    for &(amount, symbol) in NUMERAL_TABLE {
        while value >= amount {
            output.push_str(symbol);
            value -= amount;
        }
    }

    Ok(output)
}
