#![doc = include_str!("../README.md")]
#![warn(missing_debug_implementations, rust_2018_idioms)]
#![allow(missing_docs, rustdoc::invalid_html_tags, rustdoc::bare_urls)]

#[rustfmt::skip]
#[allow(clippy::all)]
mod generated;

/// Compiled protobuf types.
///
/// # Examples
///
/// Generated messages are non-exhaustive. Start with `Default::default()` and
/// set the fields you need. Use `..` when destructuring a message:
///
/// ```
/// use envoy_types::pb::envoy::config::cluster::v3::circuit_breakers::thresholds::RetryBudget;
/// use envoy_types::pb::google::protobuf::Duration;
///
/// let mut interval = Duration::default();
/// interval.seconds = 1;
/// let mut budget = RetryBudget::default();
/// budget.budget_interval = Some(interval);
///
/// let RetryBudget { budget_interval, .. } = budget;
/// assert_eq!(budget_interval.unwrap().seconds, 1);
/// ```
///
/// Include a wildcard arm when matching a generated enum, even if you handle
/// all current variants:
///
/// ```
/// use envoy_types::pb::envoy::config::core::v3::RoutingPriority;
///
/// fn priority_name(priority: RoutingPriority) -> &'static str {
///     match priority {
///         RoutingPriority::Default => "default",
///         RoutingPriority::High => "high",
///         _ => "unsupported priority",
///     }
/// }
///
/// assert_eq!(priority_name(RoutingPriority::High), "high");
/// ```
///
/// The same rule applies to enums generated for protobuf oneofs:
///
/// ```
/// use envoy_types::pb::envoy::service::auth::v3::{check_response::HttpResponse, OkHttpResponse};
///
/// fn response_kind(response: HttpResponse) -> &'static str {
///     match response {
///         HttpResponse::DeniedResponse(_) => "denied",
///         HttpResponse::OkResponse(_) => "ok",
///         HttpResponse::ErrorResponse(_) => "error",
///         _ => "unsupported response",
///     }
/// }
///
/// let response = HttpResponse::OkResponse(OkHttpResponse::default());
/// assert_eq!(response_kind(response), "ok");
/// ```
pub mod pb {
    pub use crate::generated::*;
}

/// Convenience mod for `ext_authz` server implementation
pub mod ext_authz;
pub mod util;

mod sealed {
    pub trait Sealed {}
}
