use super::mesh::Mesh;
use glam::Vec3;

use serde_derive::{Serialize, Deserialize};
use std::fs::File;
use std::io::{BufReader, BufWriter};

#[derive(Debug, Serialize, Deserialize)]
pub struct GeometryProperty{
    pub points: Vec<Vec3>,
    pub height: Vec<f32>,
    pub mesh: Mesh
}

impl GeometryProperty{
    pub fn default() -> Self {
        Self {
            points: Vec::default(),
            height: Vec::default(),
            mesh: Mesh::default()
        }
    }

    pub fn save_to_file(&self, path: &str) -> Result<(), Box<dyn std::error::Error>> {

        let file = File::create(path)?;
        let writer = BufWriter::new(file);
        
        // Serialize directly into the file writer using bincode
        bincode::serialize_into(writer, self)?;

        
        Ok(())
    }

    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        
        // Deserialize directly from the file reader
        let geometry: GeometryProperty = bincode::deserialize_from(reader)?;
        Ok(geometry)
    }
}


unsafe impl Sync for GeometryProperty {}
unsafe impl Send for GeometryProperty {}