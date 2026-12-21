mod graph;
mod pipeline;

pub use graph::{
    Node,
    NodeDescriptor,
    ParamDesc,
    PortDesc,
    Values,
    ParamValue,
    Singleton,
    Array,
    Ctx,
    PortType,
    Kind,
    all_nodes,
    find_node,
    Result as NodeResult,
    Error as NodeError
};

pub use pipeline::{
    Pipeline,
    NodeConnection,
    CompiledPipeline,
    Error as PipelineError
};