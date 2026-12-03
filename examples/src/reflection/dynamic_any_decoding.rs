use envoy_types::pb::envoy::r#type::v3::SemanticVersion;
use envoy_types::util::{pack_any, unpack_any, UnpackAnyError};
use prost_reflect::ReflectMessage;

fn main() -> Result<(), UnpackAnyError> {
    let mut version = SemanticVersion::default();
    version.major_number = 1;
    version.minor_number = 2;
    let any = pack_any(version);

    let decoded = unpack_any(&any)?;
    println!("{}:\n{decoded:#}", decoded.descriptor().full_name());
    Ok(())
}
