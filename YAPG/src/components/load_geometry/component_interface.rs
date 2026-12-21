use std::sync::Arc;

use godot::prelude::*;
use crate::components::load_geometry::load_geometry_component::LoadGeometryComponent;
use crate::server::yapg_server::YAPGServer;
use crate::types::*;

#[derive(GodotClass)]
#[class(base=Object, no_init)]
struct GeometryLoaderComponentInterface{
    server: Gd<YAPGServer>,
    component: ComponentID,
    base: Base<Object>
}

#[godot_api]
impl GeometryLoaderComponentInterface {
    #[func]
    fn create_from_component_id(component: ComponentID, server: Gd<YAPGServer>) -> Gd<Self> {
        Gd::from_init_fn(|base| Self { server, base, component })
    }

    fn get_component(&self) -> Option<Arc<LoadGeometryComponent>> {
        let server_bind = self.server.bind();
        let server_impl = &server_bind.implementation;

        let component_trait = server_impl.components.get(self.component)?;

        component_trait
            .implementation
            .clone()
            .downcast_arc::<LoadGeometryComponent>()
            .ok()
    }

    #[func]
    fn set_filepath(&mut self, filepath: String){
        let Some(component) = self.get_component() else { return; };

        if let Ok(mut parameters) = component.parameters.write() {
            parameters.filepath = filepath;
        };
    }

    #[func]
    fn get_filepath(&self) -> String{
        let Some(component) = self.get_component() else { return Default::default(); };
        return component.parameters.read().unwrap().filepath.clone();
    }
}