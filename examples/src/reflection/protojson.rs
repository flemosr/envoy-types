use std::error::Error;

use envoy_types::pb::{
    envoy::config::core::v3::BackoffStrategy, google::protobuf::Duration, FILE_DESCRIPTOR_SET,
};
use prost_reflect::{prost::Name, DescriptorPool, DynamicMessage};

fn main() -> Result<(), Box<dyn Error>> {
    let mut interval = Duration::default();
    interval.seconds = 5;
    let mut backoff = BackoffStrategy::default();
    backoff.base_interval = Some(interval);

    let pool = DescriptorPool::decode(FILE_DESCRIPTOR_SET)?;
    let descriptor = pool
        .get_message_by_name(&BackoffStrategy::full_name())
        .ok_or("BackoffStrategy descriptor not found")?;
    let mut dynamic = DynamicMessage::new(descriptor);
    dynamic.transcode_from(&backoff)?;

    println!("{}", serde_json::to_string(&dynamic)?);
    Ok(())
}
