use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=RefCounted, tool, no_init)]
pub struct CompiledPipeline{
    
    base: Base<RefCounted>
}

#[godot_api]
impl CompiledPipeline{
    pub fn from_native(base: Base<RefCounted>, p: &yapg_core::CompiledPipeline) -> Self {
        Self {
            base
        }
    }
}