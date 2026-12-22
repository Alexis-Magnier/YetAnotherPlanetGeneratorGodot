use godot::prelude::*;
use super::Pipeline;

#[derive(GodotClass)]
#[class(base=Node, tool, init)]
pub struct PipelineInstance{
    #[export]
    pub pipeline: Option<Gd<Pipeline>>,

    #[var(usage_flags = [STORAGE])]
    pub parameters: VarDictionary,

    #[var(usage_flags = [STORAGE])]
    pub imports: VarDictionary,

    base: Base<Node>
}