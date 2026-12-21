use godot::prelude::*;

use super::CompiledPipeline;
use yapg_core;

#[derive(GodotClass)]
#[class(base=Resource, tool, init)]
pub struct PipelineConnection{
    #[export] pub from_node: u32,
    #[export] pub to_node: u32,
    #[export] pub from_port: u32,
    #[export] pub to_port: u32,
    
    base: Base<Resource>
}

impl PipelineConnection {
    fn into_native(&self) -> yapg_core::NodeConnection {
        yapg_core::NodeConnection{
            from_node: self.from_node,
            to_node: self.to_node,
            from_port: self.from_port,
            to_port: self.to_port
        }
    }
}

#[derive(GodotClass)]
#[class(base=Resource, init)]
pub struct NodeDescription{
    #[export] pub id: GString,
    #[export] pub position: Vector2,

    base: Base<Resource>
}

#[derive(GodotClass)]
#[class(base=Resource, tool, init)]
pub struct Pipeline{
    #[var(usage_flags = [STORAGE])] pub nodes: Array<Gd<NodeDescription>>,
    #[var(usage_flags = [STORAGE])] pub connections: Array<Gd<PipelineConnection>>,
    #[export] pub dependencies: Array<Gd<Pipeline>>,
    
    base: Base<Resource>
}

#[derive(GodotClass)]
#[class(base=RefCounted, tool, no_init)]
pub struct PipelineCompilationResult{
    #[var] pub pipeline: Option<Gd<CompiledPipeline>>,
    #[var] pub errors: Array<GString>,
    
    base: Base<RefCounted>
}

#[godot_api]
impl Pipeline{
    fn convert_to_native(&self) -> yapg_core::Pipeline{
        yapg_core::Pipeline{
            nodes: self.nodes
                .iter_shared()
                .map(|description| {
                    let bind = description.bind();
                    bind.id.clone().into()
                })
                .collect(),

            connections: self.connections
                .iter_shared()
                .map(|id| {
                    let bind = id.bind();
                    bind.into_native()
                })
                .collect() 
        }
    }

    #[func]
    fn compile(&self) -> Gd<PipelineCompilationResult>{
        let pipeline = self.convert_to_native();
        let res = pipeline.compile();

        Gd::from_init_fn(|base| {
            PipelineCompilationResult{
                base: base,
                pipeline: res.as_ref().map_or(
                    None,
                            |p| Some(
                                Gd::from_init_fn(|base|
                                    CompiledPipeline::from_native(base, &p)
                                )
                            )
                        ),
                errors: {
                    if res.is_err() {
                        let str = res.unwrap_err().to_string();
                        let gstr = GString::from(&str);
                        array![&gstr]
                    } else {
                        Array::new()
                    }
                }
            }
        })
    }
}