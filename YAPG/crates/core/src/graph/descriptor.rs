use super::error::Result;
use super::node::Node;
use super::param::{ParamDesc, ParamValues};
use super::port::PortDesc;

pub struct NodeDescriptor {
    pub id: &'static str,        // stable, namespaced: "builtin:fibonacci"
    pub name: &'static str,      // display name
    pub group: &'static str,     // category
    pub version: u32,            // bump when the algorithm changes (invalidates caches)
    pub inputs: fn() -> Vec<PortDesc>,
    pub outputs: fn() -> Vec<PortDesc>,
    pub params: fn() -> Vec<ParamDesc>,
    pub create: fn(&ParamValues) -> Result<Box<dyn Node>>,
}

impl NodeDescriptor {
    pub fn instantiate(&self, given: ParamValues) -> Result<Box<dyn Node>> {
        let resolved = ParamValues::resolve(&(self.params)(), given);
        (self.create)(&resolved)
    }
}

inventory::collect!(NodeDescriptor);

pub fn all_nodes() -> Vec<&'static NodeDescriptor> {
    let mut list: Vec<_> = inventory::iter::<NodeDescriptor>().collect();
    list.sort_by_key(|d| (d.group, d.name));
    list
}

pub fn find_node(id: &str) -> Option<&'static NodeDescriptor> {
    inventory::iter::<NodeDescriptor>().find(|d| d.id == id)
}