

use std::sync::{Mutex, RwLock};

use godot::prelude::*;
use godot::classes::{MeshInstance3D, ArrayMesh, BaseMaterial3D, Material, StandardMaterial3D, mesh};
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat};
use godot::obj::EngineBitfield;

use crate::components::geometry_generator::geometry_property::GeometryProperty;
use crate::components::ComponentImpl;
use crate::storage::node_property::NodeProperty;
use crate::storage::planet_properties_registry::PlanetPropertyRegistry;
use super::ComponentError;

use anyhow::bail;
use glam::Vec3;

#[derive(Clone, Debug)]
pub struct Parameters{
    pub filepath: String
}

impl Parameters{
    fn default() -> Self {
        Self {
            filepath: "/tmp/geometry.json".into()
        }
    }
}

unsafe impl Sync for Parameters {}
unsafe impl Send for Parameters {}

#[derive(Debug)]
pub struct LoadGeometryComponent{
    pub parameters: RwLock<Parameters>,
}

unsafe impl Sync for LoadGeometryComponent {}
unsafe impl Send for LoadGeometryComponent {}


impl LoadGeometryComponent{
    pub fn default() -> Self{
        Self {
            parameters: RwLock::new(Parameters::default()),
        }
    }

    #[tracing::instrument]
    fn load(&self) -> anyhow::Result<GeometryProperty> {
        let parameters = self.parameters.read().unwrap().clone();

        let geometry = GeometryProperty::load_from_file(parameters.filepath.as_str())
            .map_err(|e| anyhow::anyhow!("{}", e))?;
        
        Ok(geometry)
    }

}

impl ComponentImpl for LoadGeometryComponent{
    fn name(&self) -> &'static str {
        return "Geometry Loader"
    }
    
    #[tracing::instrument]
    fn generate(&self, storage: &mut PlanetPropertyRegistry) -> Result<(), ComponentError> {

        let data = self.load()
            .map_err(|err| ComponentError::failed_generation(err.to_string()))?;
    
        storage.insert(data);

        Ok(())
    }
}
