use super::CompiledPipeline;
use super::{Result, Error};

pub struct NodeConnection{
    pub from_node: u32,
    pub to_node: u32,
    pub from_port: u32,
    pub to_port: u32,
}

pub struct Pipeline{
    pub nodes: Vec<String>,
    pub connections: Vec<NodeConnection> 
}

impl Pipeline{
    pub fn compile(&self) -> Result<CompiledPipeline>{
        Err(Error::MissingInput("aa".to_string()))
    }
}