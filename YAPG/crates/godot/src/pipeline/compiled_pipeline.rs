use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=RefCounted, tool, init)]
pub struct CompiledPipeline{
    
    base: Base<RefCounted>
}