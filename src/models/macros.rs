//! Internal helpers for wire types that must survive values this SDK predates.

/// Declare a string enum that keeps values it does not recognize.
///
/// The API can add values to any of its string enums. A closed enum would turn
/// a successful response into a deserialization error, so unknown values are
/// kept verbatim in `Unknown` and serialize back unchanged. `|` lists extra
/// spellings accepted when reading.
macro_rules! open_string_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $( $(#[$vmeta:meta])* $variant:ident = $wire:literal $(| $alias:literal)* ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        $vis enum $name {
            $( $(#[$vmeta])* $variant, )+
            /// A value this SDK does not recognize, kept exactly as received.
            Unknown(String),
        }

        impl $name {
            /// The exact wire value.
            pub fn as_str(&self) -> &str {
                match self {
                    $( Self::$variant => $wire, )+
                    Self::Unknown(value) => value,
                }
            }
        }

        impl From<&str> for $name {
            fn from(value: &str) -> Self {
                match value {
                    $( $wire $(| $alias)* => Self::$variant, )+
                    other => Self::Unknown(other.to_owned()),
                }
            }
        }

        impl From<String> for $name {
            fn from(value: String) -> Self {
                Self::from(value.as_str())
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
                serializer.serialize_str(self.as_str())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
                Ok(Self::from(String::deserialize(deserializer)?))
            }
        }
    };
}

/// Declare a type that callers build and send.
///
/// Fields come in up to three sections. `required` fields are the arguments of
/// `new`. `optional` fields are `Option<T>`, left out of the request when
/// `None`. `clearable` fields belong to update requests and are
/// [`FieldUpdate<T>`](crate::models::message::FieldUpdate), because leaving a
/// field out keeps its value while `null` clears it. Every field outside
/// `required` gets a setter of the same name.
///
/// `type "agent";` ahead of the sections makes `new` add that
/// constant `type` field. Fields that the SDK does not model go in `extra`.
macro_rules! request_struct {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(type $tag:literal;)?
            required { $( $(#[$rmeta:meta])* $r:ident : $rt:ty ),+ $(,)? }
            $(optional { $( $(#[$ometa:meta])* $o:ident : $ot:ty ),+ $(,)? })?
            $(clearable { $( $(#[$cmeta:meta])* $c:ident : $ct:ty ),+ $(,)? })?
        }
    ) => {
        request_struct!(@define
            [$(#[$meta])*] $name
            [$( $(#[$rmeta])* $r : $rt, )+]
            [$($( $(#[$ometa])* $o : $ot, )+)?]
            [$($( $(#[$cmeta])* $c : $ct, )+)?]
        );

        impl $name {
            /// Create a value from its required fields.
            #[allow(clippy::too_many_arguments)]
            pub fn new($( $r: impl Into<$rt> ),+) -> Self {
                #[allow(unused_mut)]
                let mut extra = std::collections::HashMap::new();
                $( extra.insert("type".to_owned(), $tag.into()); )?
                Self {
                    $( $r: $r.into(), )+
                    $($( $o: None, )+)?
                    $($( $c: crate::models::message::FieldUpdate::Missing, )+)?
                    extra,
                }
            }
        }
    };
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(type $tag:literal;)?
            $(optional { $( $(#[$ometa:meta])* $o:ident : $ot:ty ),+ $(,)? })?
            $(clearable { $( $(#[$cmeta:meta])* $c:ident : $ct:ty ),+ $(,)? })?
        }
    ) => {
        request_struct!(@define
            [$(#[$meta])*] $name
            []
            [$($( $(#[$ometa])* $o : $ot, )+)?]
            [$($( $(#[$cmeta])* $c : $ct, )+)?]
        );

        impl $name {
            /// Create a value with every optional field left out.
            pub fn new() -> Self {
                #[allow(unused_mut)]
                let mut extra = std::collections::HashMap::new();
                $( extra.insert("type".to_owned(), $tag.into()); )?
                Self {
                    $($( $o: None, )+)?
                    $($( $c: crate::models::message::FieldUpdate::Missing, )+)?
                    extra,
                }
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
    (@define
        [$(#[$meta:meta])*] $name:ident
        [$( $(#[$rmeta:meta])* $r:ident : $rt:ty, )*]
        [$( $(#[$ometa:meta])* $o:ident : $ot:ty, )*]
        [$( $(#[$cmeta:meta])* $c:ident : $ct:ty, )*]
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $( $(#[$rmeta])* pub $r: $rt, )*
            $(
                $(#[$ometa])*
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $o: Option<$ot>,
            )*
            $(
                $(#[$cmeta])*
                #[serde(
                    default,
                    skip_serializing_if = "crate::models::message::FieldUpdate::is_missing"
                )]
                pub $c: crate::models::message::FieldUpdate<$ct>,
            )*
            /// Fields this SDK does not model, sent as they are
            #[serde(flatten, default)]
            pub extra: std::collections::HashMap<String, serde_json::Value>,
        }

        impl $name {
            $(
                #[doc = concat!("Set `", stringify!($o), "`.")]
                pub fn $o(mut self, $o: impl Into<$ot>) -> Self {
                    self.$o = Some($o.into());
                    self
                }
            )*
            $(
                #[doc = concat!("Set `", stringify!($c), "`. Assign `FieldUpdate::Null` to clear it.")]
                pub fn $c(mut self, $c: impl Into<$ct>) -> Self {
                    self.$c = crate::models::message::FieldUpdate::Value($c.into());
                    self
                }
            )*

            /// Set a field that this SDK does not model.
            ///
            /// A name that has a setter replaces that field's value in the
            /// request, so use the setter for those.
            pub fn with_extra(
                mut self,
                name: impl Into<String>,
                value: impl Into<serde_json::Value>,
            ) -> Self {
                self.extra.insert(name.into(), value.into());
                self
            }
        }
    };
}

/// Declare a type that the API returns.
///
/// `optional` fields are `Option<T>` and read both `null` and a missing field
/// as `None`. Other fields, the constant `type` included, stay in `extra`, so
/// that writing the value back loses nothing. In tests, build one with
/// `serde_json::from_value`.
macro_rules! response_struct {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            $(required { $( $(#[$rmeta:meta])* $r:ident : $rt:ty ),+ $(,)? })?
            $(optional { $( $(#[$ometa:meta])* $o:ident : $ot:ty ),+ $(,)? })?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $($( $(#[$rmeta])* pub $r: $rt, )+)?
            $($(
                $(#[$ometa])*
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $o: Option<$ot>,
            )+)?
            /// Fields this SDK does not model, kept as received
            #[serde(flatten, default)]
            pub extra: std::collections::HashMap<String, serde_json::Value>,
        }
    };
}

pub(crate) use {open_string_enum, request_struct, response_struct};
