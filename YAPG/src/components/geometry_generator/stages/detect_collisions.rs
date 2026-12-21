use rayon::prelude::*;
use rand_distr::num_traits::Inv;
use glam::Vec3;

use super::PlanetData;

#[derive(Debug, Default, Clone)]
pub struct CollisionDetection{
    pub dt: f32,
    pub boundary_threshold: f32,
    pub weight_stress_factor: f32,
    pub self_subduction_height: f32,
    pub other_subduction_height: f32,
}

impl CollisionDetection{

    #[tracing::instrument]
    fn detect_collisions(&self, data: &mut PlanetData) -> anyhow::Result<()> {

        let cell_count = data.cells.position.len();
        let dt = self.dt;

        let results: Vec<(u32, f32, Vec3, u8)> = (0..cell_count)
            .into_par_iter()
            .map(|current_cell| {
                let mut best_compression = f32::NEG_INFINITY;
                let mut best_cell = u32::MAX;

                let current_plate = data.cells.plate_id[current_cell];
                let current_plate_vec = &data.plates.velocity[current_plate as usize];
                let current_pos = &data.cells.position[current_cell];
                let current_pos_after = current_pos + current_plate_vec * dt;

                for neighbor in data.mesh.r_circulate_r(current_cell as u32) {
                    let n_idx = neighbor as usize;
                    let n_plate = data.cells.plate_id[n_idx];

                    if current_plate == n_plate {
                        continue;
                    }

                    let n_plate_vec = &data.plates.velocity[n_plate as usize];
                    let n_pos = &data.cells.position[n_idx];
                    let n_pos_after = n_pos + n_plate_vec * dt;

                    let distance_before = (current_pos - n_pos).length();
                    let distance_after = (current_pos_after - n_pos_after).length();

                    let compression = (distance_before - distance_after).inv();

                    if compression > best_compression {
                        best_cell = neighbor;
                        best_compression = compression;
                    }
                }

                // Defaults if no valid neighbor cell found
                if best_cell == u32::MAX {
                    return (current_cell as u32, f32::NAN, Vec3::ZERO, 3); // 3 = unclassified/skipped
                }

                let best_plate = data.cells.plate_id[best_cell as usize];
                let best_plate_vec = &data.plates.velocity[best_plate as usize];
                let dir = (data.cells.position[best_cell as usize] - current_pos).normalize();

                let rel_vel = current_plate_vec - best_plate_vec;
                let convergent_stress = rel_vel.dot(dir);

                let current_weight = data.plates.density_mean[current_plate as usize]
                    * data.plates.thickness_mean[current_plate as usize];
                let best_weight = data.plates.density_mean[best_plate as usize]
                    * data.plates.thickness_mean[best_plate as usize];

                let subduction_factor =
                    (current_weight - best_weight) * self.weight_stress_factor * convergent_stress;

                let (height, category) = if convergent_stress >= self.boundary_threshold {
                    let h = if subduction_factor > 0.0 {
                        self.self_subduction_height
                    } else {
                        self.other_subduction_height
                    } * subduction_factor.abs();
                    (h, 0) // 0 = convergent
                } else if convergent_stress <= -self.boundary_threshold {
                    (f32::NAN, 1) // 1 = divergent
                } else {
                    (f32::NAN, 2) // 2 = transform
                };

                let stress = dir * convergent_stress;
                (current_cell as u32, height, stress, category)
            })
            .collect();

        // Unpack results sequentially into data structures
        let mut cell_stress = vec![Vec3::ZERO; cell_count];
        let mut cell_height = vec![f32::NAN; cell_count];
        let mut convergent_cells = Vec::new();
        let mut divergent_cells = Vec::new();
        let mut transform_cells = Vec::new();

        for (cell_id, height, stress, category) in results {
            let idx = cell_id as usize;
            cell_height[idx] = height;
            cell_stress[idx] = stress;

            match category {
                0 => convergent_cells.push(cell_id),
                1 => divergent_cells.push(cell_id),
                2 => transform_cells.push(cell_id),
                _ => {} // Skipped cells
            }
        }

        data.convergent_cells = convergent_cells;
        data.divergent_cells = divergent_cells;
        data.transform_cells = transform_cells;

        data.cells.height = cell_height;
        data.cells.stress = cell_stress;

        Ok(())
    }

    #[tracing::instrument]
    pub fn run(&self, data: &mut PlanetData) -> anyhow::Result<()> {
        self.detect_collisions(data)
    }
}