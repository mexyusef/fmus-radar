//! # FMUS Radar Library
//! 
//! A comprehensive library for working with radar systems with a focus on
//! human-oriented design and developer experience.
//! 
//! This library provides:
//! - Core types representing radar concepts
//! - Functions for radar calculations and simulations
//! - Data structures for radar system modeling
//! 
//! ## Basic Usage
//! 
//! ```rust,no_run
//! use fmus_radar::types::{RadarBand, RadarType, RadarMode, PlatformType};
//! 
//! // Get radar frequency for X-band
//! let x_band = RadarBand::XBand;
//! println!("X-band frequency range: {:?} GHz", x_band.frequency_range());
//! 
//! // Check radar type capabilities
//! let aesa = RadarType::AESA;
//! println!("AESA advantages: {:?}", aesa.advantages());
//! ```

pub mod types;

// Re-export main types for convenience
pub use types::{
    RadarBand, 
    FrequencyRange,
    RadarType,
    RadarMode, 
    ScanRate, 
    ScanRateUnit,
    PlatformType,
    ApplicationType,
    Country,
    Vendor,
    VendorSpecialization,
    VendorRepository,
}; 