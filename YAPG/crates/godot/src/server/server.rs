use std::sync::OnceLock;
use std::collections::HashSet;

use godot::prelude::*;
use yapg_core;

use crate::graph::NodeDescriptor;

#[derive(GodotClass)]
#[class(base=Object, tool, rename=_YAPGServer)]
pub struct Server {
    available_nodes: OnceLock<Array<Gd<NodeDescriptor>>>,
    base: Base<Object>,
}

#[godot_api]
impl IObject for Server {
    fn init(base: Base<Object>) -> Self {
        Self {
            available_nodes: OnceLock::new(),
            base,
        }
    }
}

#[godot_api]
impl Server{
    #[func]
    fn list_available_nodes(&self) -> Array<Gd<NodeDescriptor>>{
        self.available_nodes
            .get_or_init(|| {
                yapg_core::all_nodes()
                    .iter()
                    .map(|&descr| {
                        Gd::from_init_fn(|base| {
                            NodeDescriptor::from_descriptor(base, &descr)
                        })
                    })
                    .collect()
            })
            .clone()
    }

    #[func]
    fn list_available_node_groups(&self) -> Array<GString>{
        yapg_core::all_nodes()
            .iter()
            .map(|item| {item.group})
            .collect::<HashSet<_>>()
            .into_iter()
            .map(|a| GString::from(a))
            .collect()
    }

    #[func]
    fn find_node(&self, id: GString) -> Option<Gd<NodeDescriptor>>{
        self.list_available_nodes()
            .iter_shared()
            .find(|descr|{
                let bind = descr.bind();
                bind.id == id
            })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        
    }
}