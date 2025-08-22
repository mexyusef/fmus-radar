use serde::{Deserialize, Serialize};
use std::fmt;

/// Operational modes for radar systems
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RadarMode {
    /// General search mode for detecting targets
    Search,
    
    /// Track specific targets with high precision
    Track,
    
    /// Track While Scan capability - track targets while continuing to search
    TrackWhileScan,
    
    /// Fire control mode for weapons guidance
    FireControl,
    
    /// Weather detection mode
    Weather,
    
    /// Ground mapping mode for terrain visualization
    GroundMapping,
    
    /// Synthetic Aperture Radar imaging
    SyntheticAperture,
    
    /// Moving Target Indicator - highlights moving targets
    MTI,
    
    /// Ground Moving Target Indicator - specific for ground targets
    GMTI,
    
    /// Airborne Moving Target Indicator
    AMTI,
    
    /// Terrain Following - assists low-altitude navigation
    TerrainFollowing,
    
    /// Terrain Avoidance - helps avoid obstacles
    TerrainAvoidance,
    
    /// Air-to-Air mode for detecting airborne targets
    AirToAir,
    
    /// Air-to-Ground mode for detecting ground targets
    AirToGround,
    
    /// Air-to-Surface mode for detecting sea targets
    AirToSurface,
    
    /// Passive mode - receive only, no emissions
    Passive,
}

impl RadarMode {
    /// Get a description of the radar mode
    pub fn description(&self) -> &'static str {
        match self {
            RadarMode::Search => "General target search and detection",
            RadarMode::Track => "Precision tracking of specific targets",
            RadarMode::TrackWhileScan => "Simultaneous tracking and scanning",
            RadarMode::FireControl => "Weapons guidance and targeting",
            RadarMode::Weather => "Precipitation and weather condition detection",
            RadarMode::GroundMapping => "Terrain visualization and mapping",
            RadarMode::SyntheticAperture => "High-resolution ground imaging",
            RadarMode::MTI => "Moving target indication and detection",
            RadarMode::GMTI => "Detection of moving ground targets",
            RadarMode::AMTI => "Detection of moving airborne targets",
            RadarMode::TerrainFollowing => "Low-altitude navigation assistance",
            RadarMode::TerrainAvoidance => "Obstacle detection and avoidance",
            RadarMode::AirToAir => "Detection of airborne targets",
            RadarMode::AirToGround => "Detection of ground targets",
            RadarMode::AirToSurface => "Detection of naval targets",
            RadarMode::Passive => "Receive-only mode without transmitting",
        }
    }

    /// Get the typical power output relative to maximum (0.0 - 1.0)
    pub fn relative_power(&self) -> f32 {
        match self {
            RadarMode::Search => 1.0,
            RadarMode::Track => 0.7,
            RadarMode::TrackWhileScan => 0.9,
            RadarMode::FireControl => 0.8,
            RadarMode::Weather => 0.6,
            RadarMode::GroundMapping => 0.5,
            RadarMode::SyntheticAperture => 0.7,
            RadarMode::MTI => 0.8,
            RadarMode::GMTI => 0.7,
            RadarMode::AMTI => 0.7,
            RadarMode::TerrainFollowing => 0.5,
            RadarMode::TerrainAvoidance => 0.6,
            RadarMode::AirToAir => 0.9,
            RadarMode::AirToGround => 0.8,
            RadarMode::AirToSurface => 0.8,
            RadarMode::Passive => 0.0,
        }
    }

    /// Get typical scan rates as scans per minute (where applicable)
    pub fn typical_scan_rate(&self) -> Option<f32> {
        match self {
            RadarMode::Search => Some(60.0),
            RadarMode::TrackWhileScan => Some(30.0),
            RadarMode::Weather => Some(20.0),
            RadarMode::GroundMapping => Some(10.0),
            RadarMode::MTI => Some(40.0),
            RadarMode::GMTI => Some(30.0),
            RadarMode::AMTI => Some(30.0),
            RadarMode::AirToAir => Some(60.0),
            RadarMode::AirToGround => Some(20.0),
            RadarMode::AirToSurface => Some(20.0),
            // These modes don't have typical scan rates
            RadarMode::Track | 
            RadarMode::FireControl | 
            RadarMode::SyntheticAperture |
            RadarMode::TerrainFollowing | 
            RadarMode::TerrainAvoidance |
            RadarMode::Passive => None,
        }
    }
    
    /// Get the typical detection range factor relative to optimal conditions (0.0 - 1.0)
    pub fn range_factor(&self) -> f32 {
        match self {
            RadarMode::Search => 1.0,
            RadarMode::Track => 0.7,
            RadarMode::TrackWhileScan => 0.8,
            RadarMode::FireControl => 0.7,
            RadarMode::Weather => 0.5,
            RadarMode::GroundMapping => 0.5,
            RadarMode::SyntheticAperture => 0.4,
            RadarMode::MTI => 0.8,
            RadarMode::GMTI => 0.7,
            RadarMode::AMTI => 0.7,
            RadarMode::TerrainFollowing => 0.4,
            RadarMode::TerrainAvoidance => 0.5,
            RadarMode::AirToAir => 0.9,
            RadarMode::AirToGround => 0.7,
            RadarMode::AirToSurface => 0.7,
            RadarMode::Passive => 0.3,
        }
    }

    /// Check if the mode emits radar signals (as opposed to passive)
    pub fn is_active(&self) -> bool {
        *self != RadarMode::Passive
    }

    /// Check if the mode is primarily for targeting
    pub fn is_targeting_mode(&self) -> bool {
        matches!(self, 
            RadarMode::Track | 
            RadarMode::FireControl |
            RadarMode::AirToAir | 
            RadarMode::AirToGround | 
            RadarMode::AirToSurface
        )
    }

    /// Check if the mode is primarily for surveillance
    pub fn is_surveillance_mode(&self) -> bool {
        matches!(self, 
            RadarMode::Search | 
            RadarMode::TrackWhileScan |
            RadarMode::Weather | 
            RadarMode::MTI | 
            RadarMode::GMTI | 
            RadarMode::AMTI
        )
    }

    /// Check if the mode is primarily for navigation
    pub fn is_navigation_mode(&self) -> bool {
        matches!(self, 
            RadarMode::TerrainFollowing | 
            RadarMode::TerrainAvoidance |
            RadarMode::GroundMapping
        )
    }

    /// Check if the mode is for imaging
    pub fn is_imaging_mode(&self) -> bool {
        matches!(self, 
            RadarMode::SyntheticAperture | 
            RadarMode::GroundMapping
        )
    }
}

impl fmt::Display for RadarMode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RadarMode::Search => write!(f, "Search"),
            RadarMode::Track => write!(f, "Track"),
            RadarMode::TrackWhileScan => write!(f, "Track While Scan"),
            RadarMode::FireControl => write!(f, "Fire Control"),
            RadarMode::Weather => write!(f, "Weather"),
            RadarMode::GroundMapping => write!(f, "Ground Mapping"),
            RadarMode::SyntheticAperture => write!(f, "SAR"),
            RadarMode::MTI => write!(f, "MTI"),
            RadarMode::GMTI => write!(f, "GMTI"),
            RadarMode::AMTI => write!(f, "AMTI"),
            RadarMode::TerrainFollowing => write!(f, "Terrain Following"),
            RadarMode::TerrainAvoidance => write!(f, "Terrain Avoidance"),
            RadarMode::AirToAir => write!(f, "Air-to-Air"),
            RadarMode::AirToGround => write!(f, "Air-to-Ground"),
            RadarMode::AirToSurface => write!(f, "Air-to-Surface"),
            RadarMode::Passive => write!(f, "Passive"),
        }
    }
}

/// Scan rate for radar systems
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScanRate {
    /// Numerical value
    pub value: f32,
    /// Unit for the scan rate
    pub unit: ScanRateUnit,
}

/// Units for scan rates
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScanRateUnit {
    /// Degrees per second
    DegreesPerSecond,
    /// Revolutions per minute
    RevolutionsPerMinute,
    /// Hertz (cycles per second)
    Hertz,
}

impl ScanRate {
    /// Create a new scan rate in degrees per second
    pub fn degrees_per_second(value: f32) -> Self {
        Self {
            value,
            unit: ScanRateUnit::DegreesPerSecond,
        }
    }

    /// Create a new scan rate in RPM
    pub fn rpm(value: f32) -> Self {
        Self {
            value,
            unit: ScanRateUnit::RevolutionsPerMinute,
        }
    }

    /// Create a new scan rate in Hz
    pub fn hz(value: f32) -> Self {
        Self {
            value,
            unit: ScanRateUnit::Hertz,
        }
    }

    /// Convert to degrees per second
    pub fn to_degrees_per_second(&self) -> f32 {
        match self.unit {
            ScanRateUnit::DegreesPerSecond => self.value,
            ScanRateUnit::RevolutionsPerMinute => self.value * 6.0, // 360° per rev / 60 seconds
            ScanRateUnit::Hertz => self.value * 360.0,              // 360° per rev * Hz
        }
    }

    /// Convert to RPM
    pub fn to_rpm(&self) -> f32 {
        match self.unit {
            ScanRateUnit::DegreesPerSecond => self.value / 6.0, // dps / (360° / 60 seconds)
            ScanRateUnit::RevolutionsPerMinute => self.value,
            ScanRateUnit::Hertz => self.value * 60.0,           // Hz * 60 seconds
        }
    }

    /// Convert to Hz
    pub fn to_hz(&self) -> f32 {
        match self.unit {
            ScanRateUnit::DegreesPerSecond => self.value / 360.0, // dps / 360° per rev
            ScanRateUnit::RevolutionsPerMinute => self.value / 60.0, // rpm / 60 seconds
            ScanRateUnit::Hertz => self.value,
        }
    }
}

impl fmt::Display for ScanRate {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self.unit {
            ScanRateUnit::DegreesPerSecond => write!(f, "{:.1} °/s", self.value),
            ScanRateUnit::RevolutionsPerMinute => write!(f, "{:.1} RPM", self.value),
            ScanRateUnit::Hertz => write!(f, "{:.1} Hz", self.value),
        }
    }
}

impl fmt::Display for ScanRateUnit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ScanRateUnit::DegreesPerSecond => write!(f, "°/s"),
            ScanRateUnit::RevolutionsPerMinute => write!(f, "RPM"),
            ScanRateUnit::Hertz => write!(f, "Hz"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_radar_mode_properties() {
        assert_eq!(RadarMode::Search.description(), "General target search and detection");
        assert_eq!(RadarMode::Search.relative_power(), 1.0);
        assert_eq!(RadarMode::Search.typical_scan_rate(), Some(60.0));
    }

    #[test]
    fn test_radar_mode_is_functions() {
        assert!(RadarMode::Search.is_active());
        assert!(!RadarMode::Passive.is_active());
        
        assert!(RadarMode::FireControl.is_targeting_mode());
        assert!(!RadarMode::Search.is_targeting_mode());
        
        assert!(RadarMode::Search.is_surveillance_mode());
        assert!(!RadarMode::Track.is_surveillance_mode());
        
        assert!(RadarMode::TerrainFollowing.is_navigation_mode());
        assert!(!RadarMode::MTI.is_navigation_mode());
        
        assert!(RadarMode::SyntheticAperture.is_imaging_mode());
        assert!(!RadarMode::AirToAir.is_imaging_mode());
    }

    #[test]
    fn test_scan_rate_conversion() {
        let dps = ScanRate::degrees_per_second(180.0);
        let rpm = ScanRate::rpm(30.0);
        let hz = ScanRate::hz(0.5);
        
        assert_relative_eq!(dps.to_degrees_per_second(), 180.0);
        assert_relative_eq!(dps.to_rpm(), 30.0);
        assert_relative_eq!(dps.to_hz(), 0.5);
        
        assert_relative_eq!(rpm.to_degrees_per_second(), 180.0);
        assert_relative_eq!(rpm.to_rpm(), 30.0);
        assert_relative_eq!(rpm.to_hz(), 0.5);
        
        assert_relative_eq!(hz.to_degrees_per_second(), 180.0);
        assert_relative_eq!(hz.to_rpm(), 30.0);
        assert_relative_eq!(hz.to_hz(), 0.5);
    }
} 