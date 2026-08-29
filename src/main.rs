use std::env;
use std::process::ExitCode;

use roman_core::RomanError;

const HELP: &str = r#"Usage: roman <value> [--to int|roman]

Convert between Roman numerals and integers from 1 to 3999.

Examples:
  roman MCMXCIV --to int
  roman 1994 --to roman
"#;

#[derive(Debug)]
enum CliError {
    Usage(String),
    Conversion(RomanError),
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::Usage(message) => write!(f, "{message}"),
            CliError::Conversion(error) => write!(f, "{error}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Int,
    Roman,
}

fn parse_target(value: &str) -> Result<Target, CliError> {
    match value {
        "int" => Ok(Target::Int),
        "roman" => Ok(Target::Roman),
        other => Err(CliError::Usage(format!(
            "--to expects int or roman, got {other}"
        ))),
    }
}

fn run<I>(args: I) -> Result<String, CliError>
where
    I: IntoIterator<Item = String>,
{
    let mut input = None;
    let mut target = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(HELP.to_string()),
            "--to" => {
                let value = args.next().ok_or_else(|| {
                    CliError::Usage("--to needs a value: int or roman".to_string())
                })?;
                target = Some(parse_target(&value)?);
            }
            other if other.starts_with('-') => {
                return Err(CliError::Usage(format!("unknown option: {other}")));
            }
            other => {
                if input.is_some() {
                    return Err(CliError::Usage(
                        "only one value can be converted".to_string(),
                    ));
                }
                input = Some(other.to_string());
            }
        }
    }

    let input = input.ok_or_else(|| CliError::Usage("missing value to convert".to_string()))?;
    let target = target.unwrap_or(Target::Int);

    match target {
        Target::Int => roman_core::parse(&input)
            .map(|value| value.to_string())
            .map_err(CliError::Conversion),
        Target::Roman => {
            let value = input
                .parse::<u32>()
                .map_err(|_| CliError::Usage("--to roman expects an integer".to_string()))?;
            roman_core::to_roman(value).map_err(CliError::Conversion)
        }
    }
}

fn main() -> ExitCode {
    match run(env::args().skip(1)) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(CliError::Usage(message)) => {
            eprintln!("usage error: {message}");
            ExitCode::from(2)
        }
        Err(CliError::Conversion(error)) => {
            eprintln!("conversion error: {error}");
            ExitCode::from(1)
        }
    }
}
