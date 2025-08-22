use thiserror::Error;
use std::path::PathBuf;

/// Custom error types for the fmus-radar library
#[derive(Error, Debug)]
pub enum RadarError {
    /// Error when a radar system with the specified ID is not found in the database
    #[error("Radar system not found with ID: {0}")]
    RadarNotFound(String),

    /// Error when validation fails for a radar system
    #[error("Radar validation failed: {0}")]
    ValidationError(String),

    /// Error when parsing radar data from a string
    #[error("Error parsing radar data: {0}")]
    ParseError(String),

    /// Error when loading radar data from a file
    #[error("Error loading radar data from file {path}: {source}")]
    LoadError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// Error when saving radar data to a file
    #[error("Error saving radar data to file {path}: {source}")]
    SaveError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// Error when serializing radar data to JSON
    #[error("Error serializing radar data to JSON: {0}")]
    SerializationError(#[from] serde_json::Error),

    /// Error when a simulation operation fails
    #[error("Simulation error: {0}")]
    SimulationError(String),

    /// Error when a required feature is not enabled
    #[error("Feature not enabled: {0}")]
    FeatureNotEnabled(String),

    /// Error when integration with another module fails
    #[error("Integration error with {module}: {message}")]
    IntegrationError {
        module: String,
        message: String,
    },
}

/// Type alias for Results that use RadarError
pub type Result<T> = std::result::Result<T, RadarError>; 