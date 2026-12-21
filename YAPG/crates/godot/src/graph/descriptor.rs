use godot::prelude::*;
use yapg_core;

use crate::graph::PortDescriptor;

#[derive(GodotConvert, Var, Export, Clone, Default)]
#[godot(via = GString)]
pub enum ParamType {
    #[default]
    Int,
    Float,
    Bool,
    Text,
}

impl ParamType{
    pub fn from_native(value: &yapg_core::ParamValue) -> Self{
        match value{
            yapg_core::ParamValue::Int(_) => ParamType::Int,
            yapg_core::ParamValue::Float(_) => ParamType::Float,
            yapg_core::ParamValue::Bool(_) => ParamType::Bool,
            yapg_core::ParamValue::Text(_) => ParamType::Text
        }
    }
}

#[derive(GodotClass)]
#[class(base=RefCounted, tool, init)]
pub struct ParameterDescriptor{
    #[var] pub name: GString,
    #[var] pub t: ParamType,
    // #[var] pub default: 

    base: Base<RefCounted>
}

impl ParameterDescriptor{
    pub fn from_desriptor(base: Base<RefCounted>, descriptor: &yapg_core::ParamDesc) -> Self{
        Self {
            base: base,
            name: descriptor.name.to_gstring(),
            t: ParamType::from_native(&descriptor.default)
        }
    }

    pub fn from_array(parameters: Vec<yapg_core::ParamDesc>) -> Array<Gd<Self>>{
        parameters
            .iter()
            .map(|descr| {
                Gd::from_init_fn(|base| {
                    Self::from_desriptor(base, &descr)
                })
            }).collect()
    }
}


#[derive(GodotClass)]
#[class(base=RefCounted, tool, init)]
pub struct NodeDescriptor{
    #[var] pub id: GString,
    #[var] pub name: GString,
    #[var] pub group: GString,
    #[var] pub version: u32,
    #[var] pub inputs: Array<Gd<PortDescriptor>>,
    #[var] pub outputs: Array<Gd<PortDescriptor>>,
    #[var] pub parameters: Array<Gd<ParameterDescriptor>>,
    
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
            parameters: ParameterDescriptor::from_array((descriptor.params)()),
            base
        }
    }
}