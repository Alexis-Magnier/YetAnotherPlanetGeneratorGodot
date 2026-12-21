use std::sync::Arc;

use godot::prelude::*;
use enum_map::Enum;


use super::ComponentImpl;
use super::mesh_generator::mesh_component::MeshGeneratorComponent;
use super::geometry_generator::geometry_component::GeometryGeneratorComponent;
use super::erosion::erosion_component::ErosionComponent;
use super::load_geometry::load_geometry_component::LoadGeometryComponent;
use super::save_geometry::save_geometry_component::SaveGeometryComponent;

#[derive(GodotConvert, Var, Export, Default, Debug, Enum, Clone, Copy, PartialEq, PartialOrd)]
#[godot(via = GString)]
pub enum ComponentEnum {
    #[default]
    None,
    GeometryLoader,
    Geometry,
    GeometrySaver,
    Erosion,
    Mesh,
}

impl ComponentEnum{
    pub fn build(&self) -> Option<Arc<dyn ComponentImpl>>{
        match self {
            Self::None => None,
            ComponentEnum::GeometryLoader => Some(Arc::new(LoadGeometryComponent::default())),
            ComponentEnum::Geometry => Some(Arc::new(GeometryGeneratorComponent::default())),
            ComponentEnum::GeometrySaver => Some(Arc::new(SaveGeometryComponent::default())),
            ComponentEnum::Erosion => Some(Arc::new(ErosionComponent::default())),
            ComponentEnum::Mesh => Some(Arc::new(MeshGeneratorComponent::default()))
        }
    }
}

impl std::fmt::Display for ComponentEnum{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.to_string()))
    }
}