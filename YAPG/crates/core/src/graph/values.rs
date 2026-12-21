use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

use super::error::{Error, Result};
use super::port::PortType;

/// One piece of data of unknown type, plus a record of which port type it is.
#[derive(Clone)]
struct AnyValue {
    port_type: TypeId,
    data: Arc<dyn Any + Send + Sync>,
}

/// A bag of named values. Used for both the inputs and the outputs of a node.
#[derive(Clone, Default)]
pub struct Values {
    map: HashMap<String, AnyValue>,
}

impl Values {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a value. `P` says which port type it belongs to.
    /// Usage: Values::new().with::<Array<DVec3>>("points", Arc::new(vec))
    pub fn with<P: PortType>(mut self, name: &str, handle: P::Handle) -> Self {
        self.insert_typed::<P>(name, handle);
        self
    }

    pub fn insert_typed<P: PortType>(&mut self, name: &str, handle: P::Handle) {
        let value = AnyValue {
            port_type: TypeId::of::<P>(),
            data: Arc::new(handle),
        };
        self.map.insert(name.to_string(), value);
    }

    /// Read a value back. Fails with a clear error if missing or the wrong type.
    pub fn get<P: PortType>(&self, name: &str) -> Result<&P::Handle> {
        let value = self
            .map
            .get(name)
            .ok_or_else(|| Error::MissingInput(name.to_string()))?;

        let wrong_type = || Error::WrongType {
            name: name.to_string(),
            expected: std::any::type_name::<P>(),
        };

        if value.port_type != TypeId::of::<P>() {
            return Err(wrong_type());
        }
        value.data.downcast_ref::<P::Handle>().ok_or_else(wrong_type)
    }

    /// Move a value out of this bag (used to feed one node's output into another's input).
    pub fn take_raw(&mut self, name: &str) -> Option<RawValue> {
        self.map.remove(name).map(RawValue)
    }

    pub fn insert_raw(&mut self, name: &str, value: RawValue) {
        self.map.insert(name.to_string(), value.0);
    }
}

pub struct RawValue(AnyValue);