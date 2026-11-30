use super::result_to_string;
use crate::types::{self, XlNum};
use jiff::ZonedDateTime;

pub fn show_number<N>(number: N) -> String
where
    N: XlNum,
{
    if number.is_infinite() {
        types::Error::Div0.to_string()
    } else {
        number.to_string()
    }
}

pub fn show_iterator<N>(value_vec: Vec<types::Value<N>>) -> String
where
    N: XlNum,
{
    let mut result = "{".to_string();
    for top in value_vec {
        result = format!("{result}{},", result_to_string(top));
    }
    result = result.trim_end_matches(',').to_string();
    result + "}"
}

pub fn show_blank<N>() -> String
where
    N: XlNum,
{
    show_number(N::zero())
}

/// Keeps chrono's `DateTime<FixedOffset>` display, e.g. `2019-03-01 02:00:00.500 +05:30`:
/// negative years padded to 4 digits and fractional seconds in groups of 3 digits.
pub fn show_date(date: &ZonedDateTime) -> String {
    let year = match date.year() {
        y if y < 0 => format!("{y:+05}"),
        y => format!("{y:04}"),
    };
    let fraction = match date.subsec_nanosecond() {
        0 => String::new(),
        n if n % 1_000_000 == 0 => format!(".{:03}", n / 1_000_000),
        n if n % 1_000 == 0 => format!(".{:06}", n / 1_000),
        n => format!(".{n:09}"),
    };
    format!(
        "{year}{}{fraction}{}",
        date.strftime("-%m-%d %H:%M:%S"),
        date.strftime(" %:z")
    )
}
