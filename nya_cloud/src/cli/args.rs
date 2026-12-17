use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "nya")]
#[command(version = "preview-1")]
#[command(about = "Nya is framework that lets you build your own platform, anywhere you want.", long_about = None)]
pub struct Cli {
  #[command(subcommand)]
  pub command: Commands
}

#[derive(Subcommand, Debug)]
pub enum Commands {
  Init {
    #[arg(short, long)]
    output: Option<PathBuf>,
  },

  Base {
    #[command(subcommand)]
    command: BaseCommands,

    #[arg(short, long)]
    config: Option<PathBuf>,
  },

  Capsule {
    #[command(subcommand)]
    command: CapsuleCommands,

    #[arg(short, long)]
    config: Option<PathBuf>,
  },

  Pack {
    #[command(subcommand)]
    command: PackCommands,

    #[arg(short, long)]
    config: Option<PathBuf>,
  },
  
  Ship {
    #[arg(short, long)]
    base_config: Option<PathBuf>,

    #[arg(short, long)]
    capsule_config: Option<PathBuf>,
  },
}

#[derive(Subcommand, Debug)]
pub enum BaseCommands {
  Build,
  Destroy
}

#[derive(Subcommand, Debug)]
pub enum CapsuleCommands {
  New 
}

#[derive(Subcommand, Debug)]
pub enum PackCommands {
  New
}