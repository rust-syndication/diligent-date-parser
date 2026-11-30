//! This is a library to parse dates in unknown format.
//! It diligently tries to apply known patterns and returns
//! best found match.
//!
//! # Examples
//!
//! ```rust
//! use diligent_date_parser::parse_date;
//! use diligent_date_parser::jiff::{civil::date, tz};
//!
//! assert_eq!(
//!     parse_date("Mon, 2 Jan 2006 15:04:05 MST"),
//!     date(2006, 1, 2).at(15, 4, 5, 0).to_zoned_datetime(tz::offset(-7).to_time_zone()).ok(),
//! );
//! assert_eq!(
//!     parse_date("Apr 21 2016"),
//!     date(2016, 4, 21).to_zoned_datetime(tz::TimeZone::UTC).ok(),
//! );
//! assert_eq!(
//!     parse_date("Sun Dec 24 13:19:25 +0200 2017"),
//!     date(2017, 12, 24).at(11, 19, 25, 0).to_zoned_datetime(tz::TimeZone::UTC).ok(),
//! );
//! assert_eq!(
//!     parse_date("Yesterday"),
//!     None,
//! );
//! ```

pub use jiff;
pub use jiff::ZonedDateTime;
use jiff::{
    civil::{Date, DateTime},
    fmt::temporal::Pieces,
    tz::TimeZone,
};
use std::convert::AsRef;

fn cut(string: &str, len: usize) -> Option<&str> {
    if string.len() >= len && string.is_char_boundary(len) {
        Some(&string[..len])
    } else {
        None
    }
}

fn suffix(string: &str, suffix: &'static str) -> String {
    format!("{}{}", string, suffix)
}

// `Pieces`, unlike `Timestamp`, keeps the offset and, unlike `ZonedDateTime`,
// does not require a time zone annotation.
fn rfc3339<T: AsRef<str>>(string: T) -> Option<ZonedDateTime> {
    let pieces = Pieces::parse(string.as_ref()).ok()?;
    let datetime = pieces.date().to_datetime(pieces.time()?);
    let offset = pieces.to_numeric_offset()?;
    datetime.to_zoned_datetime(offset.to_time_zone()).ok()
}

fn rfc2822<T: AsRef<str>>(string: T) -> Option<ZonedDateTime> {
    jiff::fmt::rfc2822::parse(string.as_ref()).ok()
}

fn offset_datetime(string: &str, format: &str) -> Option<ZonedDateTime> {
    ZonedDateTime::strptime(format, string).ok()
}

fn utc_datetime(string: &str, format: &str) -> Option<ZonedDateTime> {
    let datetime = DateTime::strptime(format, string).ok()?;
    datetime.to_zoned_datetime(TimeZone::UTC).ok()
}

fn utc_date(string: &str, format: &str) -> Option<ZonedDateTime> {
    let date = Date::strptime(format, string).ok()?;
    date.to_zoned_datetime(TimeZone::UTC).ok()
}

/// Parses a string using multiple formats
///
/// # Example
///
/// ```rust
/// # use diligent_date_parser::parse_date;
/// # use diligent_date_parser::jiff::{civil::date, tz};
/// let datetime = parse_date("Mon, 2 Jan 2006 15:04:05 MST");
/// let expected = date(2006, 1, 2).at(15, 4, 5, 0).to_zoned_datetime(tz::offset(-7).to_time_zone());
/// assert_eq!(datetime, expected.ok());
/// ```
pub fn parse_date(string: &str) -> Option<ZonedDateTime> {
    let trimmed = string.trim();
    None.or_else(|| rfc3339(trimmed))
        // `%z` only matches `+HHMM`, and `%:z` only matches `+HH:MM`
        .or_else(|| offset_datetime(trimmed, "%Y-%m-%d %H:%M:%S%.f %z"))
        .or_else(|| offset_datetime(trimmed, "%Y-%m-%d %H:%M:%S%.f %:z"))
        .or_else(|| utc_datetime(trimmed, "%Y-%m-%d %H:%M:%S%.f"))
        .or_else(|| cut(trimmed, 20).and_then(rfc3339))
        .or_else(|| cut(trimmed, 19).map(|s| suffix(s, "Z")).and_then(rfc3339))
        .or_else(|| {
            cut(trimmed, 16)
                .map(|s| suffix(s, ":00Z"))
                .and_then(rfc3339)
        })
        .or_else(|| {
            cut(trimmed, 13)
                .map(|s| suffix(s, ":00:00Z"))
                .and_then(rfc3339)
        })
        .or_else(|| {
            cut(trimmed, 10)
                .map(|s| suffix(s, "T00:00:00Z"))
                .and_then(rfc3339)
        })
        .or_else(|| rfc2822(trimmed))
        .or_else(|| rfc2822(suffix(trimmed, " +0000")))
        .or_else(|| rfc2822(suffix(trimmed, ":00 +0000")))
        .or_else(|| rfc2822(suffix(trimmed, ":00:00 +0000")))
        .or_else(|| rfc2822(suffix(trimmed, " 00:00:00 +0000")))
        .or_else(|| offset_datetime(trimmed, "%a %b %d %H:%M:%S %z %Y")) // twitter's format
        .or_else(|| offset_datetime(trimmed, "%a %b %d %H:%M:%S %:z %Y"))
        .or_else(|| utc_date(trimmed, "%b %d %Y"))
        .or_else(|| utc_date(trimmed, "%b %e %Y"))
        .or_else(|| utc_date(trimmed, "%B %d %Y"))
        .or_else(|| utc_date(trimmed, "%B %e %Y"))
        .or_else(|| utc_date(trimmed, "%b %d, %Y"))
        .or_else(|| utc_date(trimmed, "%b %e, %Y"))
        .or_else(|| utc_date(trimmed, "%B %d, %Y"))
        .or_else(|| utc_date(trimmed, "%B %e, %Y"))
        .or_else(|| utc_date(trimmed, "%m/%d/%Y"))
        .or_else(|| utc_date(trimmed, "%d.%m.%Y"))
}

#[cfg(test)]
mod test {
    use super::*;
    use jiff::{civil::date, tz, SignedDuration};

    fn utc(year: i16, mon: i8, day: i8, hour: i8, min: i8, sec: i8) -> ZonedDateTime {
        date(year, mon, day)
            .at(hour, min, sec, 0)
            .to_zoned_datetime(TimeZone::UTC)
            .unwrap()
    }

    #[test]
    fn test_parse_date() {
        assert_eq!(
            parse_date("2011-11-17T08:00:00-08:00"),
            Some(utc(2011, 11, 17, 16, 0, 0))
        );
        assert_eq!(
            parse_date("2011-11-17T08:00:00-08:00"),
            Some(
                date(2011, 11, 17)
                    .at(8, 0, 0, 0)
                    .to_zoned_datetime(tz::offset(-8).to_time_zone())
                    .unwrap()
            )
        );
        assert_eq!(
            parse_date("2011-11-23T18:12:20Z"),
            Some(utc(2011, 11, 23, 18, 12, 20))
        );
        assert_eq!(
            parse_date("2011-12-10T14:32:42+00:00"),
            Some(utc(2011, 12, 10, 14, 32, 42))
        );
        assert_eq!(
            parse_date("2010-02-17T00:00:00ZT00:00:00-08:00"),
            Some(utc(2010, 2, 17, 0, 0, 0))
        );
        assert_eq!(
            parse_date("2010-12-21T19:57:37+00:00"),
            Some(utc(2010, 12, 21, 19, 57, 37))
        );
        assert_eq!(
            parse_date("2012-02-14T17:58:00-08:00"),
            Some(utc(2012, 2, 15, 1, 58, 0))
        );
        assert_eq!(
            parse_date("2012-02-15T12:24:00+02:00"),
            Some(utc(2012, 2, 15, 10, 24, 0))
        );
        assert_eq!(
            parse_date("2013-03-20T10:46:37.600732+02:00"),
            Some(utc(2013, 3, 20, 8, 46, 37) + SignedDuration::from_micros(600732))
        );
        assert_eq!(
            parse_date("2013-03-20T14:00:00.000000+02:00"),
            Some(utc(2013, 3, 20, 12, 0, 0))
        );
        assert_eq!(
            parse_date("2013-10-21T18:23:10.394069+03:00"),
            Some(utc(2013, 10, 21, 15, 23, 10) + SignedDuration::from_micros(394069))
        );
        assert_eq!(
            parse_date("2014-01-08T01:18:21"),
            Some(utc(2014, 1, 8, 1, 18, 21))
        );
        assert_eq!(
            parse_date("2014-01-07T20:45"),
            Some(utc(2014, 1, 7, 20, 45, 0))
        );
        assert_eq!(parse_date("2014-01-08T13"), Some(utc(2014, 1, 8, 13, 0, 0)));
        assert_eq!(parse_date("2014-01-11"), Some(utc(2014, 1, 11, 0, 0, 0)));

        assert_eq!(
            parse_date("2014-01-11 01:18:21 +0000"),
            Some(utc(2014, 01, 11, 1, 18, 21))
        );
        assert_eq!(
            parse_date("2014-01-11 01:18:21 +0100"),
            Some(
                date(2014, 1, 11)
                    .at(1, 18, 21, 0)
                    .to_zoned_datetime(tz::offset(1).to_time_zone())
                    .unwrap()
            )
        );
        assert_eq!(
            parse_date(" 2014-01-11 01:18:21 "),
            Some(utc(2014, 01, 11, 1, 18, 21))
        );
        assert_eq!(
            parse_date(" 2014-01-11 01:18:21.125 "),
            Some(utc(2014, 01, 11, 1, 18, 21) + SignedDuration::from_millis(125))
        );
        assert_eq!(
            parse_date("Fri, 12 Feb 2016 14:08:24 +0000"),
            Some(utc(2016, 2, 12, 14, 8, 24))
        );
        assert_eq!(
            parse_date("Fri, 13 Aug 2010 00:49:00 +0700"),
            Some(utc(2010, 8, 12, 17, 49, 0))
        );
        assert_eq!(
            parse_date("Fri, 13 Jul 2012 07:13:31 -0600"),
            Some(utc(2012, 7, 13, 13, 13, 31))
        );
        assert_eq!(
            parse_date("Fri, 14 Dec 2012 04:00:00 -0800"),
            Some(utc(2012, 12, 14, 12, 0, 0))
        );
        assert_eq!(
            parse_date("Fri, 14 Jun 2013 05:00:00 -0700"),
            Some(utc(2013, 6, 14, 12, 0, 0))
        );
        assert_eq!(
            parse_date("Fri, 14 Nov 2014 17:16:12 PST"),
            Some(utc(2014, 11, 15, 1, 16, 12))
        );
        assert_eq!(
            parse_date("Fri, 14 Oct 2011 04:01:47 +0000"),
            Some(utc(2011, 10, 14, 4, 1, 47))
        );
        assert_eq!(
            parse_date("Fri, 15 Apr 2016 00:00:00 +0200"),
            Some(utc(2016, 4, 14, 22, 0, 0))
        );
        assert_eq!(
            parse_date("Fri, 15 Apr 2016 23:02:22 GMT"),
            Some(utc(2016, 4, 15, 23, 2, 22))
        );
        assert_eq!(
            parse_date("Fri, 15 Mar 2013 07:27:18 +0000"),
            Some(utc(2013, 3, 15, 7, 27, 18))
        );
        assert_eq!(
            parse_date("Fri, 16 May 2014 02:13:00 PDT"),
            Some(utc(2014, 5, 16, 9, 13, 0))
        );
        assert_eq!(
            parse_date("Tue, 3 Jul 2012 23:02:36 +0400"),
            Some(utc(2012, 7, 3, 19, 2, 36))
        );
        assert_eq!(
            parse_date("Tue,  3  Jul 2012 23:02:36 +0400"),
            Some(utc(2012, 7, 3, 19, 2, 36))
        );
        assert_eq!(
            parse_date("Tue, 3 Jul 2012 23:02:36"),
            Some(utc(2012, 7, 3, 23, 2, 36))
        );
        assert_eq!(
            parse_date("Tue, 3 Jul 2012 23:02"),
            Some(utc(2012, 7, 3, 23, 2, 0))
        );
        assert_eq!(
            parse_date("Tue, 3 Jul 2012 23"),
            Some(utc(2012, 7, 3, 23, 0, 0))
        );
        assert_eq!(
            parse_date("Tue, 3 Jul 2012"),
            Some(utc(2012, 7, 3, 0, 0, 0))
        );
        assert_eq!(
            parse_date("3 Jul 2012 23:02:36"),
            Some(utc(2012, 7, 3, 23, 2, 36))
        );

        assert_eq!(parse_date("14 Apr 2016"), Some(utc(2016, 4, 14, 0, 0, 0)));
        assert_eq!(parse_date("21 Apr 2016"), Some(utc(2016, 4, 21, 0, 0, 0)));
        assert_eq!(parse_date("28 Apr 2016"), Some(utc(2016, 4, 28, 0, 0, 0)));
        assert_eq!(parse_date(" 7 Apr 2016"), Some(utc(2016, 4, 7, 0, 0, 0)));

        assert_eq!(parse_date("Apr 21 2016"), Some(utc(2016, 4, 21, 0, 0, 0)));
        assert_eq!(parse_date(" Apr  1, 2016"), Some(utc(2016, 4, 1, 0, 0, 0)));
        assert_eq!(
            parse_date("  April 01, 2016"),
            Some(utc(2016, 4, 1, 0, 0, 0))
        );

        // twitter
        assert_eq!(
            parse_date("Sun Dec 24 13:19:25 +0000 2017"),
            Some(utc(2017, 12, 24, 13, 19, 25))
        );
        assert_eq!(
            parse_date("Sun Dec 24 13:19:25 -0000 2017"),
            Some(utc(2017, 12, 24, 13, 19, 25))
        );
        assert_eq!(
            parse_date("Sun Dec 24 13:19:25 +0200 2017"),
            Some(utc(2017, 12, 24, 11, 19, 25))
        );
        assert_eq!(
            parse_date("Sun Dec 24 13:19:25 -0200 2017"),
            Some(utc(2017, 12, 24, 15, 19, 25))
        );
    }

    fn rendered(input: &str) -> Option<String> {
        parse_date(input).map(|datetime| datetime.strftime("%Y-%m-%dT%H:%M:%S%.f%:z").to_string())
    }

    /// Asserts on the rendered form, so that the wall-clock time, the fraction
    /// and the offset are all compared. (`ZonedDateTime` equality ignores the offset.)
    #[track_caller]
    fn assert_parsed(input: &str, expected: Option<&str>) {
        assert_eq!(rendered(input).as_deref(), expected, "input: {:?}", input);
    }

    // Both `+HHMM` and `+HH:MM` offsets are accepted.

    #[test]
    fn offset_with_colon_in_space_separated_datetime() {
        assert_parsed(
            "2014-01-11 01:18:21 +01:00",
            Some("2014-01-11T01:18:21+01:00"),
        );
        assert_parsed(
            "2014-01-11 01:18:21.125 +01:00",
            Some("2014-01-11T01:18:21.125+01:00"),
        );
    }

    #[test]
    fn offset_with_colon_in_twitter_format() {
        assert_parsed(
            "Sun Dec 24 13:19:25 +02:00 2017",
            Some("2017-12-24T13:19:25+02:00"),
        );
    }

    // Limits of the supported range. jiff supports instants up to
    // 9999-12-30T22:00:00Z and does not represent leap seconds.

    #[test]
    fn end_of_year_9999() {
        assert_parsed("9999-12-31T23:59:59Z", None);
    }

    #[test]
    fn year_beyond_9999() {
        assert_parsed("14 Apr 20916", None);
    }

    #[test]
    fn leap_second() {
        assert_parsed("2014-01-11T23:59:60Z", Some("2014-01-11T23:59:59+00:00"));
        assert_parsed(
            "30 Jun 2012 23:59:60 +0000",
            Some("2012-06-30T23:59:59+00:00"),
        );
    }

    // Inputs which do not match a format exactly. Some are rejected, and some
    // match a different format than intended.

    #[test]
    fn non_breaking_space_rejected() {
        assert_parsed("Apr\u{a0}21 2016", None);
    }

    #[test]
    fn malformed_offset_separator() {
        assert_parsed(
            "2014-01-11 01:18:21.125 +01 00",
            Some("2014-01-11T01:18:21+00:00"),
        );
        assert_parsed("Sun Dec 24 13:19:25 +02 00 2017", None);
    }

    #[test]
    fn zero_padded_five_digit_year_rejected() {
        assert_parsed("28 Apr 02016", None);
    }

    #[test]
    fn missing_space_before_year_in_twitter_format() {
        assert_parsed(
            "Sun Dec 24 13:19:25 +02002017",
            Some("0017-12-24T13:19:25+02:00:20"),
        );
    }

    #[test]
    fn fraction_discarded_when_longer_than_nanoseconds() {
        assert_parsed(
            "2014-01-11T01:18:21.1234567891Z",
            Some("2014-01-11T01:18:21+00:00"),
        );
    }

    // Inputs with offsets or fractions that are not strictly RFC 3339 or RFC 2822.

    #[test]
    fn offset_kept_when_not_rfc3339() {
        assert_parsed(
            "2014-01-11T01:18:21+0100",
            Some("2014-01-11T01:18:21+01:00"),
        );
        assert_parsed("2014-01-11T01:18:21+01", Some("2014-01-11T01:18:21+01:00"));
        assert_parsed("2014-01-11T01:18+02:00", Some("2014-01-11T01:18:00+02:00"));
        assert_parsed("2014-01-11T01+02:00", Some("2014-01-11T01:00:00+02:00"));
    }

    #[test]
    fn offset_kept_when_followed_by_zone_annotation() {
        assert_parsed(
            "2014-01-11T01:18:21+01:00[Europe/Paris]",
            Some("2014-01-11T01:18:21+01:00"),
        );
    }

    #[test]
    fn offset_of_a_day_or_more() {
        assert_parsed(
            "2014-01-11T01:18:21+25:00",
            Some("2014-01-11T01:18:21+25:00"),
        );
    }

    #[test]
    fn fraction_of_any_length() {
        assert_parsed("2014-01-11 01:18:21.5", Some("2014-01-11T01:18:21.5+00:00"));
        assert_parsed(
            "2014-01-11 01:18:21.600732",
            Some("2014-01-11T01:18:21.600732+00:00"),
        );
    }

    #[test]
    fn fraction_of_any_length_with_offset() {
        assert_parsed(
            "2014-01-11 01:18:21.5 +0100",
            Some("2014-01-11T01:18:21.5+01:00"),
        );
    }

    // Inputs accepted more leniently than RFC 3339 or RFC 2822 strictly require.
    // RFC 5322, section 4.3: unknown zone names should be treated as "-0000".

    #[test]
    fn unknown_zone_name_assumed_utc() {
        assert_parsed("2 Jan 2006 15:04:05 CET", Some("2006-01-02T15:04:05+00:00"));
        assert_parsed("2 Jan 2006 15:04:05 BST", Some("2006-01-02T15:04:05+00:00"));
        assert_parsed("2 Jan 2006 15:04:05 FOO", Some("2006-01-02T15:04:05+00:00"));
    }

    #[test]
    fn utc_zone_name() {
        assert_parsed("2 Jan 2006 15:04:05 UTC", Some("2006-01-02T15:04:05+00:00"));
    }

    #[test]
    fn rfc2822_offset_of_a_day_or_more() {
        assert_parsed(
            "2 Jan 2006 15:04:05 +2400",
            Some("2006-01-02T15:04:05+24:00"),
        );
    }

    #[test]
    fn rfc2822_stray_whitespace() {
        assert_parsed(
            "Fri , 14 Dec 2012 04:00:00 -0800",
            Some("2012-12-14T04:00:00-08:00"),
        );
        assert_parsed(
            "2 Jan 2006 15 : 04 : 05 +0000",
            Some("2006-01-02T15:04:05+00:00"),
        );
    }

    #[test]
    fn compact_iso8601() {
        assert_parsed("20140111T011821Z", Some("2014-01-11T01:18:21+00:00"));
    }
}
