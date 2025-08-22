use once_cell::sync::Lazy;
use std::sync::RwLock;

/// Global configuration for the fmus-radar library
#[derive(Debug, Clone)]
pub struct RadarConfig {
    /// Default unit for distances (km or miles)
    pub distance_unit: DistanceUnit,
    
    /// Default database path for radar systems
    pub database_path: Option<String>,
    
    /// Level of detail for simulation calculations
    pub simulation_detail: SimulationDetail,
    
    /// Whether to enable detailed debug logging
    pub debug_mode: bool,
    
    /// Default radar band to use when not specified
    pub default_band: Option<String>,
    
    /// Maximum number of radar systems to load in memory
    pub max_cached_systems: usize,
}

/// Unit for distance measurements
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistanceUnit {
    /// Kilometers (metric)
    Kilometers,
    /// Miles (imperial)
    Miles,
}

/// Level of detail for simulation calculations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimulationDetail {
    /// Fast calculations with less accuracy
    Low,
    /// Balance between speed and accuracy
    Medium,
    /// Detailed calculations with high accuracy
    High,
}

impl Default for RadarConfig {
    fn default() -> Self {
        Self {
            distance_unit: DistanceUnit::Kilometers,
            database_path: None,
            simulation_detail: SimulationDetail::Medium,
            debug_mode: false,
            default_band: None,
            max_cached_systems: 100,
        }
    }
}

/// Global configuration instance
pub static CONFIG: Lazy<RwLock<RadarConfig>> = Lazy::new(|| {
    RwLock::new(RadarConfig::default())
});

/// Configure the global settings for the library
pub fn configure<F>(config_fn: F)
where
    F: FnOnce(&mut RadarConfig),
{
    if let Ok(mut config) = CONFIG.write() {
        config_fn(&mut config);
    }
}

/// Get a copy of the current configuration
pub fn get_config() -> RadarConfig {
    CONFIG.read().unwrap().clone()
}

/// Helper function to convert distances according to the configuration
pub fn convert_distance(distance_km: f32) -> f32 {
    match CONFIG.read().unwrap().distance_unit {
        DistanceUnit::Kilometers => distance_km,
        DistanceUnit::Miles => distance_km * 0.621371,
    }
}

/// Convert a distance from the configured unit to kilometers
pub fn to_kilometers(distance: f32) -> f32 {
    match CONFIG.read().unwrap().distance_unit {
        DistanceUnit::Kilometers => distance,
        DistanceUnit::Miles => distance * 1.60934,
    }
} 