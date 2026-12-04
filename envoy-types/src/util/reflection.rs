use std::{error::Error, fmt, sync::LazyLock};

use prost::DecodeError;
use prost_reflect::{DescriptorPool, DynamicMessage};

use crate::pb::{google::protobuf::Any, FILE_DESCRIPTOR_SET};

/// An error unpacking the payload of an [`Any`].
#[derive(Debug)]
#[non_exhaustive]
pub enum UnpackAnyError {
    /// The type URL is missing a `/` or does not end in a canonical message name.
    InvalidTypeUrl,
    /// The pool has no message descriptor for this fully qualified name.
    UnknownMessage(String),
    /// The payload could not be decoded with the selected descriptor.
    InvalidPayload(DecodeError),
}

impl fmt::Display for UnpackAnyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTypeUrl => {
                f.write_str("expected an Any type URL ending in /<full message name>")
            }
            Self::UnknownMessage(name) => write!(f, "unknown Any message type: {name}"),
            Self::InvalidPayload(_) => f.write_str("invalid Any payload"),
        }
    }
}

impl Error for UnpackAnyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPayload(err) => Some(err),
            _ => None,
        }
    }
}

/// Unpacks an [`Any`] into a [`DynamicMessage`] using the schemas shipped with this crate.
///
/// The descriptor pool is built from [`FILE_DESCRIPTOR_SET`] on first use and reused
/// on subsequent calls. For application-specific types, use [`unpack_any_with_pool`].
/// Requires the `reflection` feature.
///
/// # Errors
///
/// Returns the same errors as [`unpack_any_with_pool`].
///
/// # Panics
///
/// Panics if the crate's embedded descriptor set is invalid.
///
/// # Examples
///
/// ```
/// use envoy_types::pb::envoy::r#type::v3::SemanticVersion;
/// use envoy_types::util::{pack_any, unpack_any};
///
/// let mut version = SemanticVersion::default();
/// version.major_number = 1;
/// let message = unpack_any(&pack_any(version))?;
/// assert_eq!(message.get_field_by_name("major_number").unwrap().as_u32(), Some(1));
/// # Ok::<(), envoy_types::util::UnpackAnyError>(())
/// ```
pub fn unpack_any(any: &Any) -> Result<DynamicMessage, UnpackAnyError> {
    static POOL: LazyLock<DescriptorPool> = LazyLock::new(|| {
        DescriptorPool::decode(FILE_DESCRIPTOR_SET)
            .expect("invalid embedded protobuf descriptor set")
    });
    unpack_any_with_pool(any, &POOL)
}

/// Unpacks an [`Any`] into a [`DynamicMessage`] using only the supplied descriptor pool.
///
/// The name after the last `/` in `type_url` selects the message descriptor. The
/// prefix is ignored, not fetched. There is no fallback to the crate's schemas;
/// to handle both shipped and custom types, load both sets of descriptors into `pool`.
/// Requires the `reflection` feature.
///
/// # Errors
///
/// Returns an [`UnpackAnyError`] if the type URL lacks a canonical name after a
/// slash, the message type is absent from `pool`, or its payload fails to decode.
pub fn unpack_any_with_pool(
    any: &Any,
    pool: &DescriptorPool,
) -> Result<DynamicMessage, UnpackAnyError> {
    fn is_proto_identifier(segment: &str) -> bool {
        let mut bytes = segment.bytes();
        matches!(bytes.next(), Some(b'a'..=b'z' | b'A'..=b'Z' | b'_'))
            && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_')
    }

    let (_, name) = any
        .type_url
        .rsplit_once('/')
        .ok_or(UnpackAnyError::InvalidTypeUrl)?;
    if !name.split('.').all(is_proto_identifier) {
        return Err(UnpackAnyError::InvalidTypeUrl);
    }
    let descriptor = pool
        .get_message_by_name(name)
        .ok_or_else(|| UnpackAnyError::UnknownMessage(name.to_owned()))?;
    DynamicMessage::decode(descriptor, any.value.as_slice()).map_err(UnpackAnyError::InvalidPayload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pb::envoy::r#type::v3::SemanticVersion, util::pack_any};
    use prost_reflect::prost_types::{
        field_descriptor_proto::Type, DescriptorProto, FieldDescriptorProto, FileDescriptorProto,
    };

    #[test]
    fn caller_pool_resolves_its_own_schema_without_fallback() {
        let mut pool = DescriptorPool::new();
        pool.add_file_descriptor_proto(FileDescriptorProto {
            name: Some("app.proto".into()),
            package: Some("app".into()),
            syntax: Some("proto3".into()),
            message_type: vec![DescriptorProto {
                name: Some("Risk".into()),
                field: vec![FieldDescriptorProto {
                    name: Some("score".into()),
                    number: Some(1),
                    r#type: Some(Type::Uint32 as i32),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        })
        .unwrap();

        let any = Any {
            type_url: "schemas.example/v1/app.Risk".into(),
            value: vec![0x08, 7], // score = 7
        };
        let risk = unpack_any_with_pool(&any, &pool).unwrap();
        assert_eq!(risk.get_field_by_name("score").unwrap().as_u32(), Some(7));
        assert!(
            matches!(unpack_any(&any), Err(UnpackAnyError::UnknownMessage(name)) if name == "app.Risk")
        );

        let shipped = pack_any(SemanticVersion::default());
        assert!(matches!(
            unpack_any_with_pool(&shipped, &pool),
            Err(UnpackAnyError::UnknownMessage(_))
        ));
    }

    #[test]
    fn rejects_noncanonical_type_names_and_missing_slash() {
        for url in [
            "google.protobuf.Any",
            "types/",
            "types/.google.protobuf.Any",
            "types/foo..Bar",
            "types/foo.2Bar",
            "types/foo.Bad-Name",
        ] {
            let any = Any {
                type_url: url.into(),
                ..Default::default()
            };
            assert!(
                matches!(unpack_any(&any), Err(UnpackAnyError::InvalidTypeUrl)),
                "accepted or misclassified {url}"
            );
        }
    }

    #[test]
    fn reports_corrupt_payload_for_a_known_type() {
        let mut any = pack_any(SemanticVersion::default());
        any.value.push(0x08); // Field 1 (varint), missing its value.
        assert!(matches!(
            unpack_any(&any),
            Err(UnpackAnyError::InvalidPayload(_))
        ));
    }
}
