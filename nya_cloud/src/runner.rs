use crate::ops::get_cloud_services;
use anyhow::Result;
use nya_core::payload::Payload;
use nya_core::runtime::Nya;
use serde_json::Value;
use crate::defaults::get_cloud_plans;

pub async fn run_nya_command(cmd: &str, configs: Vec<Value>, payload: Option<String>) -> Result<()> {
  let cloud_services = get_cloud_services();
  let current_payload = match payload {
    Some(p) => Payload::new(p),
    None => Payload::empty(),
  };

  let plans: Value = get_cloud_plans()?;
  let mut all_configs = vec![plans];
  all_configs.extend(configs);
  Nya::run(cmd, all_configs, cloud_services, current_payload).await?;
  Ok(())
}