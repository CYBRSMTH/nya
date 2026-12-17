use std::fs;
use std::path::PathBuf;
use colored::*;
use inquire::{Select, Text};
use serde::Serialize;
use serde_json::json;
use tera::{Context, Tera};
use crate::config::{Capsule, NyaCloudConfig};
use anyhow::{bail, Result};

#[derive(Serialize, Debug)]
pub struct Pack {
  name: String,
  pack_type: String,
  location: String,
  created_at: String,
  updated_at: String,
  port: Option<u16>,
}

pub fn new(capsule: Capsule, capsule_path: PathBuf) -> Result<()> {
  let mut capsule_val = capsule.to_value()?;
  let current_packs: Vec<String> = capsule_val["capsule"]["packs"]
        .as_array()
        .unwrap_or(&vec![])
        .iter()
        .filter_map(|p| p["name"].as_str())
        .map(String::from)
        .collect();

  let name_result = Text::new("What do you want to name this pack?").prompt();
  if name_result.is_err() {
    bail!(name_result.unwrap_err());
  }
  let name = name_result?.to_lowercase().trim_end().replace(" ", "-");

  if current_packs.contains(&name) {
      println!("{}", format!("Pack '{}' already exists!", name).red());
      return Ok(());
  }

  let pack_type_result = Select::new(
      "What type of pack?",
      vec!["frontend", "backend"]
  ).prompt();
  if pack_type_result.is_err() {
    bail!(pack_type_result.unwrap_err());
  }
  let pack_type = pack_type_result?;

  let mut port: u16 = 0;
  if pack_type != "frontend" {
    let port_result = Text::new("What port do you want for your backend?")
    .with_default("80")
    .prompt();
    if port_result.is_err() {
      bail!(port_result.unwrap_err());
    }
    port = port_result?.parse::<u16>().unwrap_or(80);
  };

  let pack_values_content = match pack_type {
    "frontend" => include_str!("../ops/pack/values.frontend.yaml"),
    "backend" => include_str!("../ops/pack/values.backend.yaml"),
    _ => { 
      print!("There was an issue with getting the values for your pack. Please try again.");
      return Ok(());
    },
  };

  let mut pack_path_buf = capsule_path.clone();
  pack_path_buf.pop();
  pack_path_buf.pop();
  pack_path_buf.push(&name);
  
  let pack: Pack = Pack {
    name: name.clone(),
    created_at: chrono::Utc::now().to_rfc3339(),
    updated_at: chrono::Utc::now().to_rfc3339(),
    pack_type: String::from(pack_type),
    port: if pack_type == "frontend" { None } else {  Some(port) },
    location: name.clone()  // Just the name, relative to capsule root
  };
  
  let pack_value = serde_json::to_value(&pack)?;
  let pack_context = Context::from_serialize(&pack)?;
  let hydrated_pack_values_content = Tera::one_off(pack_values_content, &pack_context, true);
  
  capsule_val["capsule"]["packs"].as_array_mut().unwrap().push(pack_value);
  capsule_val["capsule"]["updated_at"] = json!(chrono::Utc::now().to_rfc3339());

  if let Err(e) = fs::write(&capsule_path, serde_json::to_string_pretty(&capsule)?) {
    bail!("{}", format!("Failed to save capsule: {}", e).red());
  }

  let dockerfile_path = pack_path_buf.clone().join("Dockerfile");
  let values_path = pack_path_buf.clone().join("values.yaml");

  if let Err(e) = fs::create_dir_all(&pack_path_buf) {
    bail!("Failed to create directories: {} \n {}", pack_path_buf.display(), e);
  }

  if let Err(e) = fs::write(dockerfile_path, include_str!("../ops/pack/Dockerfile")) {
      bail!("Failed to create config file at {}: {}", &pack_path_buf.display(), e);
  }

  if let Err(e) = fs::write(values_path, hydrated_pack_values_content?) {
      bail!("Failed to create config file at {}: {}", &pack_path_buf.display(), e);
  }

  println!("{}", format!("✓ Created pack: {}", name).green());
  println!("Location: {}", &pack_path_buf.display());
  Ok(())
  //TODO: single pack deployments
  //println!("Edit your Dockerfile, then run: {}", "nya pack deploy".purple());
}