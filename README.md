# roman-strict

A small Rust exercise for converting Roman numerals with strict validation. The parser only accepts canonical subtractive forms, so `IIII` and `VX` fail instead of being quietly accepted.

## What it does

- Converts a Roman numeral to an integer with `--to int`.
- Converts an integer from 1 to 3999 with `--to roman`.
- Rejects unknown symbols, empty input, out-of-range values, and non-canonical forms.
- Limits subtractive pairs to IV, IX, XL, XC, CD, and CM.
- Reports errors through a custom `RomanError` enum.

## Usage

```sh
cargo run -- MCMXCIV --to int
# 1994

cargo run -- 1994 --to roman
# MCMXCIV
```

## Edge cases

- `IIII` is invalid; the canonical value is `IV`.
- `VX` is invalid because `V` cannot be subtracted.
- `MMMM` is out of range; the upper bound is 3999.
- An empty argument returns a parse error.
- Extra positional arguments return a usage error.

## Tests

```sh
cargo test
```

The tests cover round trips, known values, invalid symbols, and non-canonical subtractive forms.
