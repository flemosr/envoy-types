# Examples

## Quick Templates

Direct source code links for quick reference:

| Category | Raw Source |
|----------|------------|
| **ExtAuthz Server Basic** | [authorization_server_basic.rs](https://raw.githubusercontent.com/flemosr/envoy-types/refs/tags/v0.8.0/examples/src/ext_authz/authorization_server_basic.rs) |
| **ExtAuthz Server Full** | [authorization_server_full.rs](https://raw.githubusercontent.com/flemosr/envoy-types/refs/tags/v0.8.0/examples/src/ext_authz/authorization_server_full.rs) |
| **ExtAuthz Server PB Only** | [authorization_server_pb_only.rs](https://raw.githubusercontent.com/flemosr/envoy-types/refs/tags/v0.8.0/examples/src/ext_authz/authorization_server_pb_only.rs) |
| **ProtoJSON** | [protojson.rs](https://raw.githubusercontent.com/flemosr/envoy-types/refs/tags/v0.8.0/examples/src/reflection/protojson.rs) |
| **Dynamic `Any` decoding** | [dynamic_any_decoding.rs](https://raw.githubusercontent.com/flemosr/envoy-types/refs/tags/v0.8.0/examples/src/reflection/dynamic_any_decoding.rs) |

## Envoy's ExtAuthz gRPC Authorization Server

There are three examples showing how to implement an
[Envoy External Authorization](https://www.envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/ext_authz_filter)
gRPC Server written in Rust, with [`tonic`](https://github.com/hyperium/tonic).

A bare-bones implementation:

```bash
$ cargo run --example authorization-server-basic
```

The full example accepts `Authorization: Bearer valid-token`. On success, it tells Envoy to remove
the token, set `x-client-id` to `demo-client`, and set the `auth_source` query parameter before
forwarding upstream. Missing or invalid credentials produce an HTTP `401` with a
`WWW-Authenticate: Bearer` challenge.

```bash
$ cargo run --example authorization-server-full
```

The protobuf-only example makes the same decisions and HTTP changes as the full example, but uses
protobuf types directly instead of extension traits and builders:

```bash
$ cargo run --example authorization-server-pb-only
```

For more complete examples, including the connection to an actual `envoy` container, check the
[envoy-extauthz-rust](https://github.com/flemosr/envoy-extauthz-rust) and
[envoy-extauthz-rust-rate-limit](https://github.com/flemosr/envoy-extauthz-rust-rate-limit)
repositories.

## Protobuf Message Reflection

### Serialize a message as ProtoJSON

The `protojson` example uses `envoy_types::pb::FILE_DESCRIPTOR_SET` to serialize a generated
`BackoffStrategy` as [ProtoJSON](https://protobuf.dev/programming-guides/json/). The field
`base_interval` becomes `baseInterval`, and its protobuf `Duration` is written as a string.

```bash
$ cargo run --example protojson
```

Expected output:

```json
{"baseInterval":"5s"}
```

### Dynamic `Any` decoding

The `dynamic-any-decoding` example uses `unpack_any` with the `reflection` feature to decode an
`Any` without knowing its payload type at compile time.

```bash
$ cargo run --example dynamic-any-decoding
```

Expected output:

```text
envoy.type.v3.SemanticVersion:
major_number: 1
minor_number: 2
```
