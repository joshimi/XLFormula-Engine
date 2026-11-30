use crate::types::{self, XlNum};
use jiff::{civil, tz::TimeZone, Span, ZonedDateTime};
use std::{fmt::Debug, str::FromStr};

// Shifts in the value's current offset, so a day is 24 hours and the offset is
// kept even for a DST time zone, as with chrono's `DateTime<FixedOffset>`.
// Results outside jiff's range (roughly years -9999..=9999; the UTC instant
// must also fit, which rejects the last hours of 9999 in positive offsets)
// become #VALUE! where chrono returned a date or panicked.
fn shift_days<N>(d: &ZonedDateTime, days: N) -> types::Value<N>
where
    N: XlNum,
{
    match Span::new().try_days::<i64>(days.as_()).and_then(|span| {
        d.with_time_zone(TimeZone::fixed(d.offset()))
            .checked_add(span)
    }) {
        Ok(shifted) => types::Value::Date(shifted),
        Err(_) => types::Value::Error(types::Error::Value),
    }
}

// Whole days between the instants, truncated toward zero like chrono's
// `TimeDelta::num_days`.
fn whole_days(end: &ZonedDateTime, start: &ZonedDateTime) -> i64 {
    end.duration_since(start).as_secs() / 86_400
}

pub fn add_days_to_date<N>(d: ZonedDateTime, rhs: types::Value<N>) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    match rhs {
        types::Value::Number(x) => shift_days(&d, x),
        _ => types::Value::Error(types::Error::Value),
    }
}

pub fn subtract_days_from_date<N>(d: ZonedDateTime, rhs: types::Value<N>) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    match rhs {
        types::Value::Number(x) => shift_days(&d, -x),
        _ => types::Value::Error(types::Error::Value),
    }
}

pub fn calculate_days<N>(start: types::Value<N>, end: types::Value<N>) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    let begin_of_date = civil::date(1900, 1, 1)
        .at(2, 0, 0, 0)
        .to_zoned_datetime(TimeZone::UTC)
        .unwrap();
    match (start, end) {
        (types::Value::Date(start), types::Value::Date(end)) => {
            types::Value::Number(N::from_i64(whole_days(&end, &start)).unwrap())
        }
        (types::Value::Blank, types::Value::Date(end)) => {
            types::Value::Number(N::from_i64(whole_days(&end, &begin_of_date)).unwrap())
        }
        (types::Value::Date(start), types::Value::Blank) => {
            types::Value::Number(N::from_i64(whole_days(&begin_of_date, &start)).unwrap())
        }
        (types::Value::Blank, types::Value::Blank) => types::Value::Number(N::zero()),
        _ => types::Value::Error(types::Error::Value),
    }
}

pub fn calculate_year<N>(date_value: types::Value<N>) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    match date_value {
        types::Value::Date(d) => match N::from_i16(d.year()) {
            Some(year) => types::Value::Number(year),
            None => types::Value::Error(types::Error::Value),
        },
        _ => types::Value::Error(types::Error::Value),
    }
}

pub fn calculate_month<N>(date_value: types::Value<N>) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    match date_value {
        types::Value::Date(d) => match N::from_i8(d.month()) {
            Some(year) => types::Value::Number(year),
            None => types::Value::Error(types::Error::Value),
        },
        _ => types::Value::Error(types::Error::Value),
    }
}

pub fn calculate_day<N>(date_value: types::Value<N>) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    match date_value {
        types::Value::Date(d) => match N::from_i8(d.day()) {
            Some(year) => types::Value::Number(year),
            None => types::Value::Error(types::Error::Value),
        },
        _ => types::Value::Error(types::Error::Value),
    }
}

pub fn compare_dates<N>(
    date1: ZonedDateTime,
    date2: ZonedDateTime,
    f: fn(d1: ZonedDateTime, d2: ZonedDateTime) -> bool,
) -> types::Value<N>
where
    N: XlNum,
    <N as FromStr>::Err: Debug,
{
    types::Value::Boolean(f(date1, date2).into())
}
