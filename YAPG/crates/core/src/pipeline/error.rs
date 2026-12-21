use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("missing input '{0}'")]
    MissingInput(String),

    #[error("input '{name}' has the wrong type, expected {expected}")]
    WrongType { name: String, expected: &'static str },

    #[error("bad or missing parameter '{0}'")]
    BadParam(String),

    #[error("the graph is cyclic")]
    Cyclic(Vec<u32>),

    #[error("cancelled")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, Error>;