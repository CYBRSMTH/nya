//! Services are conceptually a collection of functions that are linked to an event name. They're the main part of Nya that has to be initialized
//! from outside and passed into the system. The base unit in a Service is an Action. The purpose of an Action is
//! to run some code asynchronously.

use std::sync::Arc;
use futures::{future::BoxFuture, FutureExt};
use crate::{payload::Payload, runtime::Nya};

/// An Action is any async function that must receive two arguments: a clone of Nya and a Payload.
pub type Action = Arc<dyn Fn(Nya, Payload) -> BoxFuture<'static, ()> + Send + Sync>;

/// Bundling the Actions with their event name in a tuple, and setting that in a Vec is the ServiceActions.
/// The Nya Runtime needs to know about this collection in order to register and fire the Actions properly.
pub type ServiceActions = Vec<(String, Action)>;

/// Converts any async fn(Nya, Payload) into an Action by wrapping it in an Arc and boxing its Future
pub fn handle_action<F, Fut>(f: F) -> Action
where
    F: Fn(Nya, Payload) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ()> + Send + 'static, {
    Arc::new(move |nya: Nya, payload: Payload| f(nya, payload).boxed())
}

pub trait Service: Send + Sync + 'static {
    fn name(&self) -> String;
    fn actions(&self) -> ServiceActions;
}

#[cfg(test)]
pub mod service_tests{
  use crate::{payload::Payload, service::{handle_action, Service, Action}};
  use anyhow::Result;
  use crate::test_utils::{get_test_nya, test_fn, NyaTestConfigs, TestService};

  #[tokio::test]
  async fn can_create_service() {
    let svc = Box::new(TestService);
    let new_svc = &svc.actions();
    let new_svc_name = &svc.name();
    let value: usize = 2;
    assert_eq!(*new_svc_name, "Test Service".to_string());
    assert_eq!(value, new_svc.len());
  }
  #[tokio::test]
  async fn can_run_action() -> Result<()> {
    let test_nya = get_test_nya(vec![NyaTestConfigs::NyaConfig])?;
    let new_svc_fn: Action = handle_action(test_fn);
    new_svc_fn(test_nya.clone(), Payload::empty()).await;
    let value_json = test_nya.get("key1").await;
    let value = value_json.as_str().unwrap();
    assert_eq!(value, "value1");
    Ok(())
  }
}