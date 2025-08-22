// Types module for the radar library
// Contains all the type definitions used throughout the library

mod radar_band;
mod radar_type;
mod radar_mode;
mod platform;
mod application;
mod country;
mod vendor;

// Re-export all types from their respective modules
pub use radar_band::{RadarBand, FrequencyRange};
pub use radar_type::RadarType;
pub use radar_mode::{RadarMode, ScanRate, ScanRateUnit};
pub use platform::PlatformType;
pub use application::ApplicationType;
pub use country::Country;
pub use vendor::{Vendor, VendorSpecialization, VendorRepository}; 