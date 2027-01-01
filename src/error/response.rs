//! What an unsuccessful response says: its error object and the wait it asks for

use jiff::{civil::DateTime, tz::TimeZone, Timestamp};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// The object that says what went wrong.
#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ErrorObject {
    #[serde(rename = "type")]
    pub(crate) error_type: String,
    pub(crate) message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) details: Option<serde_json::Value>,
}

/// The documented body, `{"type": "error", "error": {…}, "request_id": …}`, or
/// the flat form that some proxies send, with the object's fields at the top.
#[derive(Deserialize)]
pub(crate) struct ErrorBody {
    error: Option<ErrorObject>,
    pub(crate) request_id: Option<String>,
    #[serde(flatten)]
    flat: Option<ErrorObject>,
}

impl ErrorBody {
    /// The error object of either form, if the body has one.
    pub(crate) fn into_object(self) -> Option<ErrorObject> {
        self.error.or(self.flat)
    }
}

/// The wait that the API asks for: `retry-after-ms`, or else `retry-after`.
pub(crate) fn parse_retry_after(headers: &http::HeaderMap) -> Option<Duration> {
    retry_after_at(headers, Timestamp::now())
}

/// Takes the first header that holds a usable wait, so that a broken one does
/// not hide the other.
fn retry_after_at(headers: &http::HeaderMap, now: Timestamp) -> Option<Duration> {
    let header = |name: &str| headers.get(name)?.to_str().ok().map(str::trim);
    let number = |name: &str, per_second: f64| wait(header(name)?.parse().ok()?, per_second);
    number("retry-after-ms", 1000.0)
        .or_else(|| number("retry-after", 1.0))
        .or_else(|| {
            let until = http_date(header("retry-after")?)?.duration_since(now);
            // A date that has passed asks for no wait.
            Some(Duration::try_from(until).unwrap_or_default())
        })
}

/// A wait too long for [`Duration`] becomes the longest one, not none at all.
fn wait(amount: f64, per_second: f64) -> Option<Duration> {
    (amount.is_finite() && amount >= 0.0)
        .then(|| Duration::try_from_secs_f64(amount / per_second).unwrap_or(Duration::MAX))
}

/// Read an HTTP date, in the current form or either of the obsolete ones that
/// RFC 9110 has recipients accept.
fn http_date(value: &str) -> Option<Timestamp> {
    [
        "%a, %d %b %Y %H:%M:%S GMT",
        "%A, %d-%b-%y %H:%M:%S GMT",
        "%a %b %e %H:%M:%S %Y",
    ]
    .iter()
    .find_map(|format| DateTime::strptime(format, value).ok())
    .and_then(|date| TimeZone::UTC.to_timestamp(date).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The wait at 08:49:37 UTC on November 6, 1994.
    fn wait_for(headers: &[(&'static str, &str)]) -> Option<Duration> {
        let headers = headers
            .iter()
            .map(|(name, value)| ((*name).parse().unwrap(), value.parse().unwrap()))
            .collect();
        retry_after_at(&headers, "1994-11-06T08:49:37Z".parse().unwrap())
    }

    #[test]
    fn a_broken_header_does_not_hide_a_usable_one() {
        let hour = Some(Duration::from_secs(3600));
        for broken in ["-1", "NaN", "inf", "soon", ""] {
            let milliseconds = ("retry-after-ms", broken);
            assert_eq!(wait_for(&[milliseconds]), None, "{broken}");
            assert_eq!(wait_for(&[("retry-after", broken)]), None, "{broken}");
            for usable in ["3600", "Sun, 06 Nov 1994 09:49:37 GMT"] {
                let wait = wait_for(&[milliseconds, ("retry-after", usable)]);
                assert_eq!(wait, hour, "{broken} and {usable}");
            }
        }
        let both = [("retry-after-ms", "1500"), ("retry-after", "3600")];
        assert_eq!(wait_for(&both), Some(Duration::from_millis(1500)));
    }

    #[test]
    fn every_http_date_form_is_read() {
        for date in [
            "Sun, 06 Nov 1994 08:59:37 GMT",
            "Sunday, 06-Nov-94 08:59:37 GMT",
            "Sun Nov  6 08:59:37 1994",
        ] {
            let wait = wait_for(&[("retry-after", date)]);
            assert_eq!(wait, Some(Duration::from_secs(600)), "{date}");
        }
        let past = wait_for(&[("retry-after", "Sun, 06 Nov 1994 08:49:36 GMT")]);
        assert_eq!(past, Some(Duration::ZERO));
        let impossible = wait_for(&[("retry-after", "Wed, 30 Feb 1994 08:49:37 GMT")]);
        assert_eq!(impossible, None);
    }

    #[test]
    fn a_wait_past_the_longest_duration_stays_long() {
        let wait = wait_for(&[("retry-after", "99999999999999999999999")]);
        assert_eq!(wait, Some(Duration::MAX));
    }
}
