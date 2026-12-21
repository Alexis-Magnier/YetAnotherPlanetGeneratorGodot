use godot::prelude::*;
use super::Pipeline;

#[derive(GodotClass)]
#[class(base=Node, tool, init)]
pub struct PipelineInstance{
    #[export]
    pub pipeline: Option<Gd<Pipeline>>,

    base: Base<Node>
}