use prost::{Message, Name};

use crate::pb::google::protobuf::Any;

#[cfg(feature = "reflection")]
mod reflection;
#[cfg(feature = "reflection")]
pub use reflection::{unpack_any, unpack_any_with_pool, UnpackAnyError};

/// Packs a protobuf message into a protobuf [`Any`].
///
/// # Examples
///
/// ```
/// use prost::Message;
/// use envoy_types::pb::envoy::extensions::transport_sockets::tls::v3::UpstreamTlsContext;
/// use envoy_types::util::pack_any;
///
/// let mut tls_context = UpstreamTlsContext::default();
/// tls_context.sni = "www.envoyproxy.io".to_string();
/// let encoded = tls_context.encode_to_vec();
///
/// let packed = pack_any(tls_context);
///
/// assert_eq!(
///     packed.type_url,
///     "type.googleapis.com/envoy.extensions.transport_sockets.tls.v3.UpstreamTlsContext",
/// );
/// assert_eq!(packed.value, encoded);
/// ```
///
pub fn pack_any<T: Name + Message>(value: T) -> Any {
    Any {
        type_url: T::type_url(),
        value: value.encode_to_vec(),
    }
}
