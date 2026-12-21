use std::sync::Arc;
use glam::Vec3;
use inventory::submit;
use yapg_core::*;

pub struct PointCount;

impl Node for PointCount {
    fn run(&self, inputs: &Values, _ctx: &mut Ctx) -> NodeResult<Values> {
        let points = inputs.get::<Array<Vec3>>("points")?;
        let count = points.len() as u32;
        Ok(Values::new().with::<Singleton<u32>>("count", Arc::new(count)))
    }
}

submit! {
    NodeDescriptor {
        id: "builtin:points.count",
        name: "Point Count",
        group: "Points",
        version: 1,
        inputs: || vec![<Array<Vec3> as PortType>::describe("points")],
        outputs: || vec![<Singleton<u32> as PortType>::describe("count")],
        params: || vec![],
        create: |_| Ok(Box::new(PointCount)),
    }
}