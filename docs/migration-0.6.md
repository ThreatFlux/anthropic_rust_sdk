# Migrating to the 0.6 API

Version 0.6 replaces chrono with [Jiff](https://docs.rs/jiff) in public file,
batch, admin, model, message, skill and Managed Agents timestamp fields, and in
the parameters of the usage reports. The crate re-exports both types, so you need
no dependency of your own:

```rust
use threatflux_anthropic_sdk::{Date, Timestamp};
```

- Get an instant from `Timestamp::now()`, by parsing an RFC 3339 string, or from
  the fallible `Timestamp::from_second`.
- Calendar-only usage reports take a `Date`. `Date::new(year, month, day)` returns
  a `Result`.

## Values

- JSON instants remain RFC 3339 strings. Offsets and nanoseconds are read as
  instants and written in UTC. Trailing zeros of a fraction can differ from what
  chrono wrote.
- Calendar dates remain `YYYY-MM-DD`.
- A leap second (`:60`) is read as `:59` and keeps its fraction. Invalid dates and
  missing offsets are errors.
- `as_second()` truncates negative fractional instants toward zero, while chrono's
  `timestamp()` floors them. Code that relies on flooring must do it itself.

## Rate-limit headers

A reset time that cannot be represented is ignored instead of being replaced by
the current time. `RateLimitInfo::recommended_delay` still caps a delay that it
derives from a reset time at one minute. A numeric `retry-after` has priority and
is not capped.
