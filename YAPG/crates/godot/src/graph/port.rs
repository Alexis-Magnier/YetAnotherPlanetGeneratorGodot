use godot::prelude::*;
use yapg_core;

#[derive(GodotConvert, Var, Export, Default, Clone)]
#[godot(via = GString)]
pub enum Kind {
    #[default] // Rust standard attribute, not godot-rust.
    Singleton,
    Array
}

impl Kind{
    pub fn from_core(kind: yapg_core::Kind) -> Kind{
        match kind {
            yapg_core::Kind::Singleton => Kind::Singleton,
            yapg_core::Kind::Array => Kind::Array,
        }
    }
}

#[derive(GodotClass)]
#[class(base=RefCounted, tool, init)]
pub struct PortDescriptor{
    #[var] pub name: GString,
    #[var] pub type_name: GString,
    #[var] pub kind: Kind,

    base: Base<RefCounted>
}

impl PortDescriptor{
    pub fn from_descriptor(base: Base<RefCounted>, descriptor: &yapg_core::PortDesc) -> Self{
        Self{
            name: GString::from(descriptor.name),
            type_name: GString::from(descriptor.type_name),
            kind: Kind::from_core(descriptor.kind),
            base
        }
    }

    pub fn from_array(descriptors: Vec<yapg_core::PortDesc>) -> Array<Gd<Self>>{
        descriptors
            .iter()
            .map(|descr| {
                Gd::from_init_fn(|base| {
                    Self::from_descriptor(base, &descr)
                })
            }).collect()
    }
}