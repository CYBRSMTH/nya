use crate::cli::pack::Pack;
use colored::*;
use inquire::Text;
use serde::Serialize;
use std::{fs, path::PathBuf};

use crate::config::resolve_capsule_config_path;
use anyhow::{bail, Result};

#[derive(Serialize, Debug)]
pub struct CapsuleData {
  capsule: Capsule
}

#[derive(Serialize, Debug)]
pub struct Capsule { 
  name: String,
  created_at: String,
  updated_at: String,
  packs: Vec<Pack>,
}

pub fn new(input: Option<PathBuf>) -> Result<()> {
  let file_path = resolve_capsule_config_path(input)?;
  if file_path.exists() {
    println!("{}", "Cannot create a new Capsule, a nya_capsule.json file already exists!".red());
    println!("Location: {}", file_path.display());
    println!("You can input a different path by running {}", "nya init -o your_path_here".purple());
    println!("Otherwise, remove the existing file first.");
    return Ok(());
  }

  Ok(create_new_capsule_file(file_path)?)
}

fn create_new_capsule_file(output_path: PathBuf) -> Result<()> {
  let name_result = Text::new("What do you want to call this capsule?")
      .prompt();
  if name_result.is_err() {
        bail!("Failed to read capsule name: {}", name_result.unwrap_err());
  };

  let name = name_result?.to_lowercase().replace(" ", "-");
  let capsule: CapsuleData = CapsuleData {
    capsule: Capsule {
        name,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
        packs: Vec::new()
    }
  };

  let capsule_string_result = serde_json::to_string_pretty(&capsule);
  if capsule_string_result.is_err() {
    bail!("Failed to serialize capsule data: {}", capsule_string_result.unwrap_err())
  }

  if let Some(parent) = output_path.parent() {
      fs::create_dir_all(parent).expect("Failed to create directories");
  }

  fs::write(&output_path, capsule_string_result?).expect("Failed to write capsule file");
  println!("Created new Capsule file at: {}", output_path.display());
  Ok(())
}