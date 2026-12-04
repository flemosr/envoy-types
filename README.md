# envoy-types

Collection of protobuf types and other assets to work with the
[Envoy Proxy](https://www.envoyproxy.io) through Rust gRPC services.

Among other use cases, this crate can be used to implement an
[Envoy External Authorization](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/ext_authz_filter)
(ExtAuthz) gRPC Server written in Rust.

Required CI checks ensure that the checked-in `.proto` files and Rust bindings can be reproduced
from pinned upstream submodules. To run these checks locally, see the
[maintainer tools README](https://github.com/flemosr/envoy-types/blob/v0.8.0/tools/README.md).

[![Crates.io Badge](https://img.shields.io/crates/v/envoy-types)](https://crates.io/crates/envoy-types)
[![Documentation Badge](https://docs.rs/envoy-types/badge.svg)](https://docs.rs/envoy-types)
[![License Badge](https://img.shields.io/crates/l/envoy-types)](https://github.com/flemosr/envoy-types/blob/main/LICENSE)
![CI Badge](https://github.com/flemosr/envoy-types/actions/workflows/ci.yml/badge.svg)

[Repository](https://github.com/flemosr/envoy-types) |
[Examples](https://github.com/flemosr/envoy-types/tree/v0.8.0/examples) |
[Documentation](https://docs.rs/envoy-types/0.8.0/envoy_types)

## Getting Started

### Rust Version

This project's MSRV is `1.88`.

### Dependencies

```toml
[dependencies]
envoy-types = "<envoy-types-version>"
```

The generated Rust bindings are checked in, so the Protocol Buffer Compiler (`protoc`) is only
needed to regenerate or check them, not to build or use the crate. Different `protoc` versions can
produce different Rust bindings. CI uses the latest stable release available when the job runs and
checks that the output matches the checked-in files. See the
[`protoc` installation instructions](https://grpc.io/docs/protoc-installation/).

### Generated Protobuf Types

Generated protobuf messages, enums, and oneofs are `#[non_exhaustive]`, allowing field and variant
additions to remain source-compatible. If you're migrating from exhaustive bindings, see the
[`envoy_types::pb` examples](https://docs.rs/envoy-types/0.8.0/envoy_types/pb/index.html#examples)
for guidance on construction and matching.

#### Optional Clippy Lints

These lints help keep your codebase up to date by flagging protobuf fields and variants that your
patterns ignore. To opt in, add the following to your crate's `Cargo.toml` and run `cargo clippy`:

```toml
[lints.clippy]
rest_pattern_accessible_field = "warn" # Requires Clippy from Rust 1.99 or later.
wildcard_enum_match_arm = "warn"
```

## Examples

Complete runnable examples are available in the
[examples](https://github.com/flemosr/envoy-types/tree/v0.8.0/examples) directory.

### ExtAuthz gRPC server

The example below covers a bare-bones implementation of an Envoy ExtAuthz gRPC
`AuthorizationServer`, with [`tonic`](https://github.com/hyperium/tonic). For a more complete
implementation, including query parameters and header manipulation, see the
[full ExtAuthz server example](https://github.com/flemosr/envoy-types/blob/v0.8.0/examples/src/ext_authz/authorization_server_full.rs).

```rust,ignore
use std::env;
use tonic::{transport::Server, Request, Response, Status};

use envoy_types::ext_authz::v3::pb::{
    Authorization, AuthorizationServer, CheckRequest, CheckResponse,
};
use envoy_types::ext_authz::v3::{CheckRequestExt, CheckResponseExt};

struct DemoAuthorization;

#[tonic::async_trait]
impl Authorization for DemoAuthorization {
    async fn check(
        &self,
        request: Request<CheckRequest>,
    ) -> Result<Response<CheckResponse>, Status> {
        let headers = request
            .get_ref()
            .get_client_headers()
            .ok_or_else(|| Status::invalid_argument("missing HTTP request attributes"))?;

        let status = match headers.get("authorization").map(String::as_str) {
            Some("Bearer valid-token") => Status::ok("request is valid"),
            Some(_) => Status::unauthenticated("invalid bearer token"),
            None => Status::unauthenticated("missing authorization header"),
        };

        Ok(Response::new(CheckResponse::with_status(status)))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let server_port = env::var("SERVER_PORT").unwrap_or_else(|_| "50051".into());
    let addr = format!("0.0.0.0:{server_port}").parse()?;

    println!("AuthorizationServer listening on {addr}");

    Server::builder()
        .add_service(AuthorizationServer::new(DemoAuthorization))
        .serve(addr)
        .await?;

    Ok(())
}
```

### Dynamic `Any` decoding

With `features = ["reflection"]` on your `envoy-types` dependency, you can use
[`unpack_any`](https://docs.rs/envoy-types/0.8.0/envoy_types/util/fn.unpack_any.html) to decode an
`Any` whose payload type is in the crate's shipped descriptor set. You don't need to know that type
at compile time:

```rust,ignore
use envoy_types::pb::google::protobuf::Any;
use envoy_types::util::{unpack_any, UnpackAnyError};

fn print_payload(any: &Any) -> Result<(), UnpackAnyError> {
    let payload = unpack_any(any)?;
    println!("{payload:#}");
    Ok(())
}
```

See the runnable
[`dynamic-any-decoding` example](https://github.com/flemosr/envoy-types/blob/v0.8.0/examples/src/reflection/dynamic_any_decoding.rs).
To include payload types outside the shipped descriptor set, pass your own descriptor pool to
[`unpack_any_with_pool`](https://docs.rs/envoy-types/0.8.0/envoy_types/util/fn.unpack_any_with_pool.html).

## Compatibility

The table bellow outlines the correspondence between the versions of
[`tonic`](https://github.com/hyperium/tonic) and the compatible versions of
[`envoy-types`](https://crates.io/crates/envoy-types).

`tonic` | `envoy-types`
:-      | :-
v0.14   | [v0.8](https://crates.io/crates/envoy-types/0.8.0), [v0.7](https://crates.io/crates/envoy-types/0.7.7)
v0.13   | [v0.6](https://crates.io/crates/envoy-types/0.6.1)
v0.12   | [v0.5](https://crates.io/crates/envoy-types/0.5.6)
v0.11   | [v0.4](https://crates.io/crates/envoy-types/0.4.0)
v0.10   | [v0.3](https://crates.io/crates/envoy-types/0.3.0)
v0.9    | [v0.2](https://crates.io/crates/envoy-types/0.2.0)

## License

This project is licensed under the
[Apache License (Version 2.0)](https://github.com/flemosr/envoy-types/blob/v0.8.0/LICENSE).

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion by
you, shall be licensed as Apache-2.0, without any additional terms or conditions.
