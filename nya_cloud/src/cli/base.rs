use crate::runner::run_nya_command;
use anyhow:: Result;
use crate::config::{Base, NyaCloudConfig};

pub async fn build(config: Base) -> Result<()> {
  run_nya_command("base:build", vec![config.to_value()?], None).await?;
  Ok(())
}

pub async fn destroy(config: Base) -> Result<()> {
  run_nya_command("base:destroy", vec![config.to_value()?], None).await?;
  Ok(())
}