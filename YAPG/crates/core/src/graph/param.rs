use std::collections::HashMap;
use super::error::{Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub enum ParamValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
}

/// Describes one parameter
#[derive(Debug, Clone)]
pub struct ParamDesc {
    pub name: &'static str,
    pub default: ParamValue,
    pub range: Option<(f64, f64)>,
}

impl ParamDesc {
    pub fn int(name: &'static str, default: i64, range: Option<(i64, i64)>) -> Self {
        Self {
            name,
            default: ParamValue::Int(default),
            range: range.map(|(min, max)| (min as f64, max as f64))
        }
    }

    pub fn float(name: &'static str, default: f64, range: Option<(f64, f64)>) -> Self {
        Self {
            name,
            default: ParamValue::Float(default),
            range,
        }
    }

    pub fn bool(name: &'static str, default: bool) -> Self {
        Self {
            name,
            default: ParamValue::Bool(default),
            range: None,
        }
    }

    pub fn text(name: &'static str, default: String) -> Self {
        Self {
            name,
            default: ParamValue::Text(default),
            range: None,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ParamValues(HashMap<String, ParamValue>);

impl ParamValues {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(mut self, name: &str, value: ParamValue) -> Self {
        self.0.insert(name.to_string(), value);
        self
    }

    pub fn get_int(&self, name: &str) -> Result<i64> {
        match self.0.get(name) {
            Some(ParamValue::Int(i)) => Ok(*i),
            _ => Err(Error::BadParam(name.to_string())),
        }
    }

    pub fn get_float(&self, name: &str) -> Result<f64> {
        match self.0.get(name) {
            Some(ParamValue::Float(f)) => Ok(*f),
            _ => Err(Error::BadParam(name.to_string())),
        }
    }

    pub fn get_bool(&self, name: &str) -> Result<bool> {
        match self.0.get(name) {
            Some(ParamValue::Bool(b)) => Ok(*b),
            _ => Err(Error::BadParam(name.to_string())),
        }
    }

    pub fn get_text(&self, name: &str) -> Result<String> {
        match self.0.get(name) {
            Some(ParamValue::Text(t)) => Ok(t.clone()),
            _ => Err(Error::BadParam(name.to_string())),
        }
    }

    pub fn resolve(descs: &[ParamDesc], mut given: ParamValues) -> ParamValues {
        let mut out = HashMap::new();
        for d in descs {
            let mut value = given.0.remove(d.name).unwrap_or_else(|| d.default.clone());
            if let (ParamValue::Int(i), Some((lo, hi))) = (&value, d.range) {
                value = ParamValue::Int((*i as f64).clamp(lo, hi) as i64);
            }
            out.insert(d.name.to_string(), value);
        }
        ParamValues(out)
    }
}