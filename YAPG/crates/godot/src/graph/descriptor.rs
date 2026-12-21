use godot::prelude::*;
use yapg_core;

use crate::graph::PortDescriptor;

#[derive(GodotClass)]
#[class(base=RefCounted, tool, init)]
pub struct NodeDescriptor{
    #[var] pub id: GString,
    #[var] pub name: GString,
    #[var] pub group: GString,
    #[var] pub version: u32,
    #[var] pub inputs: Array<Gd<PortDescriptor>>,
    #[var] pub outputs: Array<Gd<PortDescriptor>>,
    
    base: Base<RefCounted>
}

impl NodeDescriptor{
    pub fn from_descriptor(base: Base<RefCounted>, descriptor: &yapg_core::NodeDescriptor) -> Self{
        Self{
            id: GString::from(descriptor.id),
            name: GString::from(descriptor.name),
            group: GString::from(descriptor.group),
            version: descriptor.version,
            inputs: PortDescriptor::from_array((descriptor.inputs)()),
            outputs: PortDescriptor::from_array((descriptor.outputs)()),
            base
        }
    }
}