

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
pub struct SaveGeometryComponent{
    pub parameters: RwLock<Parameters>,
}

unsafe impl Sync for SaveGeometryComponent {}
unsafe impl Send for SaveGeometryComponent {}


impl SaveGeometryComponent{
    pub fn default() -> Self{
        Self {
            parameters: RwLock::new(Parameters::default()),
        }
    }

    #[tracing::instrument]
    fn save(&self, geometry: &GeometryProperty) -> anyhow::Result<()> {
        let parameters = self.parameters.read().unwrap().clone();

        geometry.save_to_file(parameters.filepath.as_str())
            .map_err(|e| anyhow::anyhow!("{}", e))?;

        Ok(())
    }

}

impl ComponentImpl for SaveGeometryComponent{
    fn name(&self) -> &'static str {
        return "Geometry Loader"
    }
    
    #[tracing::instrument]
    fn generate(&self, storage: &mut PlanetPropertyRegistry) -> Result<(), ComponentError> {

        godot_print!("test save !!!");

        let data = storage.get::<GeometryProperty>()
            .ok_or_else(|| ComponentError::missing_property::<GeometryProperty>())?;

        self.save(&*data)
            .map_err(|err| ComponentError::failed_generation(err.to_string()))?;

        Ok(())
    }
}
