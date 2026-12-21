use glam::Vec3;

trait PipelineNode{
    
}


pub struct ValueDescriptor {
    
}

pub trait FieldValue: Copy + Send + Sync + 'static {
    fn describe() -> ValueDescriptor;   // for the Godot UI and compatibility checks
}

pub enum Interp { Linear, Nearest, Custom } 



pub struct Query<'a> { pub dirs: &'a [Vec3], pub footprint: f64 }

pub struct FieldPort {
    pub name: &'static str,
    pub value: ValueDesc,       // from T::describe()
    pub type_id: TypeId,        // TypeId::of::<T>()
}

pub fn field<N: PipelineNode, T: FieldValue>(
    name: &'static str,
    _f: fn(&N, &Query, &mut [T]),   // T is inferred from this
) -> FieldPort { /* ... */ }


pub struct PortDescscriptor {
    pub id: &'static u32,
    pub name: &'static str
}

pub struct NodeDescriptor {
    pub id: &'static str, // unique id like 'core::fibonnacy'
    pub name: &'static str, // user friendly name 'fibonnacy generator'
    pub group: &'static str, // grouping categories for UI
    pub icon: &'static str, // icon id
    
    pub inputs: &'static [PortDescscriptor], // list of input
    pub outputs: &'static [PortDescscriptor], // list of outputs
    pub create: fn() -> Box<dyn PipelineNode>,
}

inventory::collect!(NodeDescriptor);