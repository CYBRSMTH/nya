/*
Plans are a map (JSON object) that connect a command to an ordered list of events called "steps".
The event names that are connected to Actions in your Service are the names that are listed in the "steps" array.
This will allow the Nya Runtime to step through the list and fire actions sequentially. 
*/

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::context::NyaContext;
use anyhow::{Result, bail};

type NyaPlanSteps = Vec<String>;
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct NyaPlan {
    pub steps: NyaPlanSteps,
}

type NyaPlans = HashMap<String, NyaPlan>;

impl NyaPlan {
    pub fn new(cmd: &str, ctx: NyaContext) -> Result<Self> {
       let plan = get_plan(cmd, ctx)?;
        Ok(Self {
            steps: plan,
          }
        )
    }
}

fn get_plan(cmd: &str, ctx: NyaContext) -> Result<NyaPlanSteps> {
  let ctx_plans_json = ctx.context.get("plans");
  let plans = match ctx_plans_json {
    Some(json) => serde_json::from_value::<NyaPlans>(json.clone())?,
    None => {
      bail!("No plans were found. Please verify plans were added to your config".to_string());
    }
  };
  if let Some(plan) = plans.get(cmd).clone() {
      return Ok(plan.clone().steps);
  }
  bail!("Get plan(): wasn't able to successfully retrieve plan".to_string());
}

#[cfg(test)]
mod plan_tests {
  use std::fs::read_to_string;
  use std::path::PathBuf;
  use crate::context::NyaContext;
  use crate::plan::NyaPlan;
  use anyhow::{Context, Result};
  use serde_json::Value;
  use crate::payload::Payload;

  #[test]
    fn can_get_plan() -> Result<()> {
    let path = PathBuf::from("./tests/nya_test_config.json");
    let content = read_to_string(&path)
        .context(format!("Failed to read context file '{}'", path.display()))?;

    let json: Value = serde_json::from_str(&content)
        .context(format!("Failed to parse {}", path.display()))?;
      let nya_context = NyaContext::new(vec![json], Payload::empty())?;

      let found = NyaPlan::new("test_cmd", nya_context)?;
      let steps_len: usize = 2;
      assert_eq!(found.steps.len(), steps_len);
      Ok(())
    }
  
    #[test]
    fn returns_error_for_nonexistent_plan() -> Result<()> {
      let path = PathBuf::from("./tests/nya_test_config.json");
      let content = read_to_string(&path)
          .context(format!("Failed to read context file '{}'", path.display()))?;

      let json: Value = serde_json::from_str(&content)
          .context(format!("Failed to parse {}", path.display()))?;
      let nya_context = NyaContext::new(vec![json], Payload::empty())?;
      let result = NyaPlan::new("nonexistent", nya_context);

      assert!(result.is_err());
      Ok(())
    }
}