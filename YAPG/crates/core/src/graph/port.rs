use std::any::TypeId;
use std::marker::PhantomData;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Singleton,
    Array,
    // Field and Attribute come later
}

/// A plain-data description of a port
#[derive(Debug, Clone)]
pub struct PortDesc {
    pub name: &'static str,
    pub kind: Kind,
    pub type_id: TypeId,
    pub type_name: &'static str,
}

impl PortDesc {
    pub fn is_compatible_with(&self, other: &PortDesc) -> bool {
        self.type_id == other.type_id
    }
}

pub trait PortType: 'static {
    type Handle: Send + Sync + 'static;

    fn describe(name: &'static str) -> PortDesc;
}

// ---------- Singleton<T> ----------

pub struct Singleton<T>(PhantomData<T>);

impl<T: Send + Sync + 'static> PortType for Singleton<T> {
    type Handle = Arc<T>;

    fn describe(name: &'static str) -> PortDesc {
        PortDesc {
            name,
            kind: Kind::Singleton,
            type_id: TypeId::of::<Self>(),
            type_name: std::any::type_name::<T>(),
        }
    }
}

// ---------- Array<T> ----------

pub struct Array<T>(PhantomData<T>);

impl<T: Send + Sync + 'static> PortType for Array<T> {
    type Handle = Arc<Vec<T>>;   // simple for now; lazy arrays can replace this later

    fn describe(name: &'static str) -> PortDesc {
        PortDesc {
            name,
            kind: Kind::Array,
            type_id: TypeId::of::<Self>(),
            type_name: std::any::type_name::<Array<T>>(),
        }
    }
}