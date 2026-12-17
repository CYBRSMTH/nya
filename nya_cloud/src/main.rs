mod cli;
mod ops;
pub mod runner;
pub mod defaults;
pub mod config;

use crate::cli::args::{BaseCommands, CapsuleCommands, Cli, Commands, PackCommands};
use clap::Parser;
use crate::cli::{base, capsule, init, pack, ship};
use anyhow::Result;
use crate::config::{resolve_base_config_path, resolve_capsule_config_path, Base, Capsule, NyaCloudConfig};

#[tokio::main]
async fn main() -> Result<()> {
  let cli = Cli::parse();

  match cli.command {
    Commands::Init { output } => { init::run(output) },

    Commands::Base { command, config } => {
      let path = resolve_base_config_path(config);
      let config = Base::new(&path)?;
      match command {
        BaseCommands::Build => { base::build(config).await? },
        BaseCommands::Destroy => { base::destroy(config).await? }
      }
    },

    Commands::Capsule { command, config } => match command {
      CapsuleCommands::New => { capsule::new(config)? }
    },

    Commands::Pack { command, config } => {
      let path = resolve_capsule_config_path(config)?;
      let capsule = Capsule::new(&path)?;
      match command {
        PackCommands::New => { pack::new(capsule, path)? },
      }
    },
    Commands::Ship { base_config, capsule_config } => {
      let base_path = resolve_base_config_path(base_config);
      let capsule_path = resolve_capsule_config_path(capsule_config)?;
      let base = Base::new(&base_path)?;
      let capsule = Capsule::new(&capsule_path)?;
      ship::run(base, capsule).await?
    },
  }
  Ok(())
}