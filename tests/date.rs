//! Pins date behavior with literal expected values, so a change of date library
//! cannot silently change formula results. Only `date` depends on the library.

use jiff::{
    civil,
    tz::{Offset, TimeZone},
    ZonedDateTime,
};
use std::{fmt::Debug, str::FromStr};
use xlformula_engine::{
    calculate, parse_formula,
    types::{self, XlNum},
    NoCustomFunction,
};

type Date = ZonedDateTime;

#[allow(clippy::too_many_arguments)]
fn date(y: i16, mo: i8, d: i8, h: i8, mi: i8, s: i8, nano: i32, offset_secs: i32) -> Date {
    let offset = Offset::from_seconds(offset_secs).unwrap();
    civil::date(y, mo, d)
        .at(h, mi, s, nano)
        .to_zoned_datetime(TimeZone::fixed(offset))
        .unwrap()
}

fn reference(name: &str) -> Option<Date> {
    Some(match name {
        "utc" => date(2019, 3, 1, 2, 0, 0, 0, 0),
        // Same instant as `utc`, in other offsets.
        "ist" => date(2019, 3, 1, 7, 30, 0, 0, 19800),
        "pst" => date(2019, 2, 28, 18, 0, 0, 0, -28800),
        "later" => date(2019, 8, 30, 2, 0, 0, 0, 0),
        "halfday" => date(2019, 3, 2, 14, 0, 0, 0, 0),
        "jan" => date(2019, 1, 31, 12, 0, 0, 0, 0),
        "leap" => date(2020, 2, 28, 12, 0, 0, 0, 0),
        // Local year differs from the UTC year.
        "nye" => date(2019, 12, 31, 23, 0, 0, 0, -18000),
        "nyd" => date(2020, 1, 1, 1, 0, 0, 0, 19800),
        "old" => date(1899, 12, 30, 0, 0, 0, 0, 0),
        // Just before blank's 02:00 time, a day after blank's date.
        "cutoff" => date(1900, 1, 2, 1, 59, 59, 999_999_999, 0),
        "lastdays" => date(9999, 12, 29, 0, 0, 0, 0, 0),
        "millis" => date(2019, 3, 1, 2, 0, 0, 500_000_000, 0),
        "micros" => date(2019, 3, 1, 2, 0, 0, 123_000, 0),
        "nanos" => date(2019, 3, 1, 2, 0, 0, 1, 0),
        "oddoffset" => date(2019, 3, 1, 2, 0, 0, 0, 3723),
        // The day before the US spring-forward transition.
        "eastern" => civil::date(2024, 3, 9)
            .at(12, 0, 0, 0)
            .to_zoned_datetime(TimeZone::posix("EST5EDT,M3.2.0,M11.1.0").unwrap())
            .unwrap(),
        _ => return None,
    })
}

fn evaluate<N>(formula: &str) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    let data = |name: String| match (name.as_str(), reference(&name)) {
        ("blank", _) => types::Value::Blank,
        (_, Some(d)) => types::Value::Date(d),
        (_, None) => types::Value::Error(types::Error::Reference),
    };
    let formula = parse_formula::parse_string_to_formula(formula, None::<NoCustomFunction<N>>);
    calculate::calculate_formula(formula, Some(&data))
}

fn check(formula: &str, expected: &str) {
    assert_eq!(
        calculate::result_to_string(evaluate::<f32>(formula)),
        expected,
        "f32 {formula}"
    );
    assert_eq!(
        calculate::result_to_string(evaluate::<f64>(formula)),
        expected,
        "f64 {formula}"
    );
}

#[test]
fn displays_dates_with_their_offset() {
    check("=utc", "2019-03-01 02:00:00 +00:00");
    check("=ist", "2019-03-01 07:30:00 +05:30");
    check("=pst", "2019-02-28 18:00:00 -08:00");
    check("=old", "1899-12-30 00:00:00 +00:00");
    check("=millis", "2019-03-01 02:00:00.500 +00:00");
    check("=micros", "2019-03-01 02:00:00.000123 +00:00");
    check("=nanos", "2019-03-01 02:00:00.000000001 +00:00");
    check("=oddoffset", "2019-03-01 02:00:00 +01:02:03");
}

#[test]
fn adds_and_subtracts_whole_days_keeping_the_offset() {
    check("=utc+1", "2019-03-02 02:00:00 +00:00");
    check("=utc+0", "2019-03-01 02:00:00 +00:00");
    check("=utc+1.9", "2019-03-02 02:00:00 +00:00");
    check("=utc+(0-1.9)", "2019-02-28 02:00:00 +00:00");
    check("=utc-1.9", "2019-02-28 02:00:00 +00:00");
    check("=utc-(0-2)", "2019-03-03 02:00:00 +00:00");
    check("=utc+365", "2020-02-29 02:00:00 +00:00");
    check("=later-3", "2019-08-27 02:00:00 +00:00");
    check("=ist+1", "2019-03-02 07:30:00 +05:30");
    check("=pst-1", "2019-02-27 18:00:00 -08:00");
    check("=jan+1", "2019-02-01 12:00:00 +00:00");
    check("=leap+1", "2020-02-29 12:00:00 +00:00");
    check("=leap+2", "2020-03-01 12:00:00 +00:00");
    check("=millis+1", "2019-03-02 02:00:00.500 +00:00");
    check("=oddoffset+1", "2019-03-02 02:00:00 +01:02:03");
    check("=nye+1", "2020-01-01 23:00:00 -05:00");
    // A DST zone behaves like its current fixed offset, as chrono's FixedOffset did.
    check("=eastern+1", "2024-03-10 12:00:00 -05:00");
    check("=eastern-1", "2024-03-08 12:00:00 -05:00");
    check("=DAYS(eastern+1, eastern)", "1");
    // Negative years keep chrono's 4-digit, signed layout.
    check("=utc-3000000", "-6195-06-11 02:00:00 +00:00");
}

#[test]
fn rejects_invalid_date_arithmetic() {
    check("=utc+\"1\"", "#VALUE!");
    check("=utc+utc", "#VALUE!");
    check("=utc-utc", "#VALUE!");
    check("=utc+blank", "#VALUE!");
    check("=1+utc", "#VALUE!");
    check("=utc*2", "#VALUE!");
    // Outside jiff's -9999..=9999 years. chrono returned dates here
    // (+10232-11-19 for the first).
    check("=utc+3000000", "#VALUE!");
    check("=utc-5000000", "#VALUE!");
    check("=lastdays+2", "#VALUE!");
    check("=utc+1000000000000000000000000000000", "#VALUE!");
}

#[test]
fn counts_whole_days_between_instants() {
    check("=DAYS(later, utc)", "182");
    check("=DAYS(utc, later)", "-182");
    check("=DAYS(halfday, utc)", "1");
    check("=DAYS(utc, halfday)", "-1");
    check("=DAYS(ist, utc)", "0");
    check("=DAYS(later, pst)", "182");
    check("=DAYS(later, ist)", "182");
    check("=DAYS(nyd, nye)", "0");
    // Blank stands for 1900-01-01T02:00:00Z.
    check("=DAYS(utc, blank)", "43523");
    check("=DAYS(blank, utc)", "-43523");
    check("=DAYS(old, blank)", "-2");
    check("=DAYS(blank, blank)", "0");
    check("=DAYS(cutoff, blank)", "0");
    check("=DAYS(utc, 5)", "#VALUE!");
}

#[test]
fn reads_year_month_day_in_the_local_offset() {
    check("=YEAR(nye)", "2019");
    check("=MONTH(nye)", "12");
    check("=DAY(nye)", "31");
    check("=YEAR(nyd)", "2020");
    check("=MONTH(nyd)", "1");
    check("=DAY(nyd)", "1");
    check("=DAY(pst)", "28");
    check("=DAY(ist)", "1");
    check("=YEAR(5)", "#VALUE!");
}

#[test]
fn compares_instants_ignoring_offset() {
    check("=IF(utc=ist,1,0)", "1");
    check("=IF(utc=pst,1,0)", "1");
    check("=IF(utc<>ist,1,0)", "0");
    check("=IF(utc<later,1,0)", "1");
    check("=IF(ist>pst,1,0)", "0");
    check("=IF(ist>=pst,1,0)", "1");
    check("=IF(ist<=pst,1,0)", "1");
    check("=IF(later>ist,1,0)", "1");
    check("=IF(millis>utc,1,0)", "1");
    check("=IF(nanos>utc,1,0)", "1");
}

#[test]
fn value_equality_ignores_offset() {
    let utc = types::Value::<f64>::Date(reference("utc").unwrap());
    assert_eq!(utc, types::Value::Date(reference("ist").unwrap()));
    assert_ne!(utc, types::Value::Date(reference("later").unwrap()));
}
