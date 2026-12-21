use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::error::Result;
use super::values::Values;

#[derive(Default)]
pub struct Ctx {
    cancelled: Arc<AtomicBool>,
}

impl Ctx {
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    pub fn cancel_handle(&self) -> Arc<AtomicBool> {
        self.cancelled.clone()
    }
}

pub trait Node: Send + Sync {
    fn run(&self, inputs: &Values, ctx: &mut Ctx) -> Result<Values>;
}