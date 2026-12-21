use std::sync::RwLock;

use crate::components::ComponentImpl;
use crate::components::component_impl::ComponentError;
use crate::components::geometry_generator::geometry_property::GeometryProperty;
use crate::components::geometry_generator::mesh::Mesh;

#[derive(Clone, Debug)]
pub struct Parameters{
    pub droplet_lifetime: u32,
    pub inertia: f32,
    pub sediment_capacity_factor: f32,
    pub min_sediment_capacity: f32,
    pub desposit_speed: f32,
    pub erode_speed: f32,
    pub evaporate_speed: f32,
    pub gravity: f32
}

impl Parameters{
    pub fn default() -> Self {
        Self {
            droplet_lifetime: 30,
            inertia: 0.05,
            sediment_capacity_factor: 4.0,
            min_sediment_capacity: 0.01,
            desposit_speed: 0.3,
            erode_speed: 0.3,
            evaporate_speed: 0.01,
            gravity: 4.0
        }
    }
}

pub struct ErosionComponent {
    pub parameters: RwLock<Parameters>
}

impl ErosionComponent {
    pub fn default() -> Self {
        Self {
            parameters: RwLock::new(Parameters::default())
        }
    }

    fn erode(&self, heights: &mut Vec<f32>, mesh: &Mesh) -> anyhow::Result<()> {
        Ok(())
    }
}


impl ComponentImpl for ErosionComponent {
    fn name(&self) -> &'static str {
        "Erosion Component"
    }

    fn generate(&self, storage: &mut crate::storage::planet_properties_registry::PlanetPropertyRegistry) -> Result<(), ComponentError> {

        let mut geometry_component = storage.get_mut::<GeometryProperty>()
            .ok_or(ComponentError::missing_property::<GeometryProperty>())?;

        let geometry = &mut *geometry_component;

        self.erode(&mut geometry.height, &geometry.mesh)
            .map_err(|err| ComponentError::failed_generation(err.to_string()))
    }
}