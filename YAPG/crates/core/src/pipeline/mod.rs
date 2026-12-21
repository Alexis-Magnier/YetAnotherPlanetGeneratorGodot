mod pipeline;
mod compiled_pipeline;
mod pipeline_instance;
mod error;

pub use error::*;
pub use pipeline::{Pipeline, NodeConnection};
pub use compiled_pipeline::CompiledPipeline;