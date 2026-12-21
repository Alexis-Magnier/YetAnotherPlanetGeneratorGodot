
use godot::global::godot_print;
use inventory::submit;
use yapg_core::*;

pub struct PrintUInt;

impl Node for PrintUInt {
    fn run(&self, inputs: &Values, _ctx: &mut Ctx) -> NodeResult<Values> {
        let value = inputs.get::<Singleton<u32>>("value")?;
        godot_print!("{}", value);
        Ok(Values::new())
    }
}

submit! {
    NodeDescriptor {
        id: "godot:debug.printuint",
        name: "Print UInt",
        group: "Debug",
        version: 1,
        inputs: || vec![<Singleton<u32> as PortType>::describe("value")],
        outputs: || vec![],
        params: || vec![],
        create: |_| Ok(Box::new(PrintUInt)),
    }
}