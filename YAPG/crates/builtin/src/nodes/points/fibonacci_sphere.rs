use std::sync::Arc;
use glam::Vec3;
use inventory::submit;

use yapg_core::*;

pub struct FibonacciSphere {
    count: u32,
}

impl Node for FibonacciSphere {
    fn run(&self, _inputs: &Values, ctx: &mut Ctx) -> NodeResult<Values> {
        let n = self.count as usize;
        let golden_angle = std::f32::consts::PI * (3.0 - 5.0_f32.sqrt());

        let mut points = Vec::with_capacity(n);
        for i in 0..n {
            // Check for cancellation every few thousand points
            if i % 4096 == 0 && ctx.is_cancelled() {
                return Err(NodeError::Cancelled);
            }

            let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
            let radius = (1.0 - y * y).sqrt();
            let theta = golden_angle * i as f32;
            points.push(Vec3::new(radius * theta.cos(), y, radius * theta.sin()));
        }

        Ok(Values::new().with::<Array<Vec3>>("points", Arc::new(points)))
    }
}

submit! {
    NodeDescriptor {
        id: "builtin:points.fibonacci_sphere",
        name: "Fibonacci Sphere",
        group: "Points",
        version: 1,
        inputs: || vec![],
        outputs: || vec![<Array<Vec3> as PortType>::describe("points")],
        params: || vec![ParamDesc::int("count", 100_000, Some((4, 50_000_000)))],
        create: |p| Ok(Box::new(FibonacciSphere { count: p.get_int("count")? as u32 })),
    }
}
