use std::fs;
use std::path::PathBuf;
use colored::*;
use crate::config::resolve_base_config_path;

pub fn run(user_input: Option<PathBuf>) {
  let input_path = resolve_base_config_path(user_input);
  if input_path.exists() {
    println!("{}", "Cannot initialize Base Config, file already exists!".red());
    println!("Location: {}", input_path.display());
    println!("You can input a different path by running {}", "nya init -o your_path_here".purple());
    println!("Otherwise, remove the existing file first.");
    return;
  }

  if let Some(parent) = input_path.parent() {
    if let Err(e) = fs::create_dir_all(parent) {
      println!("Failed to create directory at {}: {}", parent.display(), e);
      return;
    }
  }

  if let Err(e) = fs::write(&input_path, include_str!("../ops/init/initial_config.json")) {
    println!("Failed to create config file at {}: {}", input_path.display(), e);
    return;
  }
  
  println!("{}", "Created Nya base config template".green());
  println!("Location: {}", input_path.display());
  println!();
  println!("{}", "Next steps:".cyan());
  println!("1. Edit the config file and fill in your infrastructure details");
  println!("2. Run: {}", "nya base build".bright_purple());
}
