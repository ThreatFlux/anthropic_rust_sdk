//! Tells the kinds of a tagged object that an enum knows from those it does not.

use serde::de::{self, value::MapDeserializer};
use std::{fmt, iter};

/// Why an enum refused an object that has nothing but its `type`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum KindError {
    /// The enum has no variant for the kind
    Unfamiliar,
    /// The enum knows the kind and missed its other fields
    Incomplete,
}

impl fmt::Display for KindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unfamiliar => "unfamiliar kind",
            Self::Incomplete => "incomplete object",
        })
    }
}

impl std::error::Error for KindError {}

impl de::Error for KindError {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self::Incomplete
    }

    fn unknown_variant(_: &str, _: &'static [&'static str]) -> Self {
        Self::Unfamiliar
    }
}

/// An object that has nothing but its `type`.
///
/// Reading an enum from it fails with [`KindError::Unfamiliar`] exactly when
/// the enum has no variant for `kind`.
pub(crate) fn kind_only(
    kind: &str,
) -> MapDeserializer<'_, iter::Once<(&'static str, &str)>, KindError> {
    MapDeserializer::new(iter::once(("type", kind)))
}

#[cfg(test)]
mod tests {
    use crate::models::macros::open_tagged_enum;
    use serde_json::{json, Value};

    open_tagged_enum! {
        /// Kinds with no field, a required one and a nested enum.
        #[derive(Debug, PartialEq)]
        #[serde(rename_all = "snake_case")]
        pub enum Shape {
            Empty,
            Circle { radius: u32 },
            #[serde(rename = "many")]
            Group { members: Vec<Level> },
        }
    }

    open_tagged_enum! {
        /// A level that can also be a bare string.
        #[derive(Debug, PartialEq)]
        pub enum Level or String {
            #[serde(rename = "high")]
            High,
        }
    }

    fn error(json: Value) -> String {
        serde_json::from_value::<Shape>(json)
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn a_known_kind_reports_the_field_at_fault() {
        let wrong = error(json!({"type": "circle", "radius": "wide"}));
        assert!(wrong.contains("invalid type: string \"wide\""), "{wrong}");
        let missing = error(json!({"type": "circle"}));
        assert!(missing.contains("missing field `radius`"), "{missing}");
        let nested = error(json!({"type": "many", "members": [{"level": "high"}]}));
        assert!(nested.contains("missing field `type`"), "{nested}");
    }

    #[test]
    fn a_value_without_a_kind_is_an_error() {
        for json in [
            json!({}),
            json!({"type": 1}),
            json!(null),
            json!("circle"),
            json!([]),
        ] {
            assert!(
                serde_json::from_value::<Shape>(json.clone()).is_err(),
                "{json}"
            );
        }
    }

    #[test]
    fn every_kind_reads_and_writes_back() {
        let shapes = [
            (json!({"type": "empty"}), Shape::Empty),
            (
                json!({"type": "circle", "radius": 2}),
                Shape::Circle { radius: 2 },
            ),
        ];
        for (json, shape) in shapes {
            assert_eq!(
                serde_json::from_value::<Shape>(json.clone()).unwrap(),
                shape
            );
            assert_eq!(serde_json::to_value(shape).unwrap(), json);
        }
    }

    #[test]
    fn unfamiliar_kinds_and_bare_strings_are_kept() {
        let future = json!({"type": "star", "points": [1, null]});
        let shape: Shape = serde_json::from_value(future.clone()).unwrap();
        assert_eq!(shape, Shape::Unknown(future.clone()));
        assert_eq!(serde_json::to_value(shape).unwrap(), future);

        let members = json!(["high", {"type": "high"}, {"type": "higher"}]);
        let group: Shape =
            serde_json::from_value(json!({"type": "many", "members": members})).unwrap();
        let unknown = |json| Level::Unknown(json);
        let read = vec![
            unknown(json!("high")),
            Level::High,
            unknown(json!({"type": "higher"})),
        ];
        assert_eq!(group, Shape::Group { members: read });
        assert_eq!(serde_json::to_value(group).unwrap()["members"], members);
    }
}
