use std::path::PathBuf;
use anyhow::{Result,Context};
use serde_json::{from_str, Value};

pub fn base_config_default_location() -> PathBuf {
    dirs::home_dir()
        .expect("could not determine home directory")
        .join(NYA_CLOUD_DEFAULT_HOME_DIR_NAME)
        .join(NYA_CLOUD_DEFAULT_DIR_NAME)
        .join(BASE_CONFIG_DEFAULT_FILE_NAME)
}

pub const NYA_CLOUD_DEFAULT_HOME_DIR_NAME:&str = ".nya";
pub const NYA_CLOUD_DEFAULT_DIR_NAME:&str = "nya_cloud";
pub const BASE_CONFIG_DEFAULT_FILE_NAME: &str = "nya_base_config.json";
pub const CAPSULE_DEFAULT_FILE_DIR_AND_NAME: &str = ".nya/nya_cloud/nya_capsule.json";

pub const NYA_CLOUD_PLANS: &str = include_str!("nya_cloud_plans.json");

pub fn get_cloud_plans() -> Result<Value> {
  let json = from_str(NYA_CLOUD_PLANS).context("Failed to deserialize nya cloud plans")?;
  Ok(json)
}
