use std::env;
use crate::defaults;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use anyhow::{bail, Result};
use serde::de::DeserializeOwned;
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Pack {
  name: String,
  pack_type: String,
  location: String,
  created_at: String,
  updated_at: String,
  port: Option<u16>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Capsule {
  name: String,
  created_at: String,
  updated_at: String,
  packs: Vec<Pack>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NodeConfig {
  pub host: String,
  pub user: String,
  pub ssh_private_key_file: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ControlPlaneVars {
  pub k3s_token: String,
  pub domain_name: String,
  pub admin_email: String,
  pub secret_name: String,
  pub mkcert_os: String,
  pub mkcert_arch: String,
  pub mkcert_version: String,
  pub metallb_ip_range: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Registry {
  pub host: String
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Base {
  pub control_plane: NodeConfig,
  pub nodes: Vec<NodeConfig>,
  pub control_plane_vars: ControlPlaneVars,
  pub registry: Registry,
}

pub trait NyaCloudConfig: Serialize + DeserializeOwned + Sized {
  fn new (location: &PathBuf) -> Result<Self> {
    if !location.exists() {
      bail!("No config was found at {}", location.display());
    }
    let config = serde_json::from_reader(std::fs::File::open(location)?)?;
    Ok(config)
  }

  fn to_value (&self) -> Result<Value> {
    Ok(serde_json::to_value(self)?)
  }
}

impl NyaCloudConfig for Base {}
impl NyaCloudConfig for Capsule {}

pub fn resolve_base_config_path(input: Option<PathBuf>) -> PathBuf {
  let mut path_buf = input.unwrap_or_else(defaults::base_config_default_location);
  if path_buf.is_dir() {
    path_buf.push(defaults::BASE_CONFIG_DEFAULT_FILE_NAME);
  }
  path_buf
}

pub fn resolve_capsule_config_path(input: Option<PathBuf>) -> Result<PathBuf> {
  let mut path_buf: PathBuf = if let None = input {
    let current = env::current_dir();
    if let Err(e) = current {
      bail!("No path to the Capsule was provided, and the current directory could not be found: {}", e);
    } else {
      current?
    }
  } else {
    input.unwrap()
  };

  if path_buf.is_dir() {
    path_buf = path_buf.join(defaults::CAPSULE_DEFAULT_FILE_DIR_AND_NAME);
  }
  Ok(path_buf)
}
