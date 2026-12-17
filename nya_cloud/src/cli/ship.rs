use crate::config::{Base, Capsule, NyaCloudConfig};
use crate::runner::run_nya_command;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct ShipCommandPayload {
  base_config_path: String,
  capsule_path: String,
}

pub async fn run(base: Base,  capsule: Capsule) -> Result<()> {
  run_nya_command("capsule:ship", vec![base.to_value()?, capsule.to_value()?], None).await?;
  Ok(())
}