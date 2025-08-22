use serde::{Deserialize, Serialize};
use std::fmt;

/// Application types for radar systems
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ApplicationType {
    /// Air defense radar systems
    AirDefense,
    
    /// Missile guidance radars
    MissileGuidance,
    
    /// Long-range surveillance and early warning
    Surveillance,
    
    /// Target acquisition for weapons systems
    TargetAcquisition,
    
    /// Airborne Early Warning & Control
    AewC,
    
    /// Ballistic Missile Defense
    BMD,
    
    /// Surface search (naval)
    SurfaceSearch,
    
    /// Weapons control and fire direction
    FireControl,
    
    /// Naval surveillance and ship detection
    MaritimeSurveillance,
    
    /// Space object tracking and identification
    SpaceTracking,
    
    /// Battlefield surveillance and reconnaissance
    BattlefieldSurveillance,
    
    /// Weather observation and prediction
    WeatherObservation,
    
    /// Navigation assistance and guidance
    NavigationAid,
    
    /// Air traffic control and management
    AirTrafficControl,
    
    /// Coastal surveillance and monitoring
    CoastalSurveillance,
    
    /// Security and perimeter monitoring
    PerimeterSecurity,
}

impl ApplicationType {
    /// Get a description of the application type
    pub fn description(&self) -> &'static str {
        match self {
            ApplicationType::AirDefense => "Radar systems used to detect and track aerial threats for air defense",
            ApplicationType::MissileGuidance => "Radar systems that guide missiles to their targets",
            ApplicationType::Surveillance => "Long-range radar systems for general surveillance and early warning",
            ApplicationType::TargetAcquisition => "Radar systems that identify and track targets for weapons engagement",
            ApplicationType::AewC => "Airborne radar systems that provide surveillance from aircraft",
            ApplicationType::BMD => "Radar systems specifically designed for ballistic missile detection and tracking",
            ApplicationType::SurfaceSearch => "Naval radars for detecting surface vessels",
            ApplicationType::FireControl => "Radars that provide target data for weapons systems",
            ApplicationType::MaritimeSurveillance => "Radar systems for monitoring maritime areas and shipping",
            ApplicationType::SpaceTracking => "Radar systems that track satellites and space debris",
            ApplicationType::BattlefieldSurveillance => "Tactical radars for monitoring battlefield activity",
            ApplicationType::WeatherObservation => "Radar systems for meteorological monitoring",
            ApplicationType::NavigationAid => "Radar systems that assist with navigation and positioning",
            ApplicationType::AirTrafficControl => "Radar systems for monitoring and directing air traffic",
            ApplicationType::CoastalSurveillance => "Radar systems monitoring coastal areas and approaches",
            ApplicationType::PerimeterSecurity => "Security radars for monitoring facility perimeters",
        }
    }

    /// Get the typical detection range requirements in kilometers
    pub fn typical_range_requirements(&self) -> (f32, f32) {
        match self {
            ApplicationType::AirDefense => (50.0, 400.0),
            ApplicationType::MissileGuidance => (5.0, 150.0),
            ApplicationType::Surveillance => (200.0, 5000.0),
            ApplicationType::TargetAcquisition => (20.0, 300.0),
            ApplicationType::AewC => (200.0, 500.0),
            ApplicationType::BMD => (1000.0, 5000.0),
            ApplicationType::SurfaceSearch => (20.0, 100.0),
            ApplicationType::FireControl => (5.0, 100.0),
            ApplicationType::MaritimeSurveillance => (50.0, 400.0),
            ApplicationType::SpaceTracking => (500.0, 5000.0),
            ApplicationType::BattlefieldSurveillance => (10.0, 100.0),
            ApplicationType::WeatherObservation => (50.0, 400.0),
            ApplicationType::NavigationAid => (5.0, 100.0),
            ApplicationType::AirTrafficControl => (50.0, 300.0),
            ApplicationType::CoastalSurveillance => (20.0, 200.0),
            ApplicationType::PerimeterSecurity => (0.1, 50.0),
        }
    }

    /// Get the typical accuracy requirements in meters
    pub fn typical_accuracy_requirements(&self) -> (f32, f32) {
        match self {
            ApplicationType::AirDefense => (10.0, 100.0),
            ApplicationType::MissileGuidance => (1.0, 10.0),
            ApplicationType::Surveillance => (100.0, 1000.0),
            ApplicationType::TargetAcquisition => (5.0, 50.0),
            ApplicationType::AewC => (50.0, 500.0),
            ApplicationType::BMD => (10.0, 100.0),
            ApplicationType::SurfaceSearch => (10.0, 100.0),
            ApplicationType::FireControl => (1.0, 10.0),
            ApplicationType::MaritimeSurveillance => (10.0, 100.0),
            ApplicationType::SpaceTracking => (10.0, 100.0),
            ApplicationType::BattlefieldSurveillance => (5.0, 50.0),
            ApplicationType::WeatherObservation => (100.0, 1000.0),
            ApplicationType::NavigationAid => (5.0, 50.0),
            ApplicationType::AirTrafficControl => (10.0, 100.0),
            ApplicationType::CoastalSurveillance => (10.0, 100.0),
            ApplicationType::PerimeterSecurity => (1.0, 10.0),
        }
    }

    /// Get the typical update rate requirements in seconds
    pub fn typical_update_rate_requirements(&self) -> (f32, f32) {
        match self {
            ApplicationType::AirDefense => (1.0, 10.0),
            ApplicationType::MissileGuidance => (0.1, 1.0),
            ApplicationType::Surveillance => (5.0, 60.0),
            ApplicationType::TargetAcquisition => (1.0, 5.0),
            ApplicationType::AewC => (1.0, 10.0),
            ApplicationType::BMD => (0.5, 5.0),
            ApplicationType::SurfaceSearch => (2.0, 20.0),
            ApplicationType::FireControl => (0.1, 1.0),
            ApplicationType::MaritimeSurveillance => (5.0, 60.0),
            ApplicationType::SpaceTracking => (10.0, 300.0),
            ApplicationType::BattlefieldSurveillance => (2.0, 20.0),
            ApplicationType::WeatherObservation => (60.0, 600.0),
            ApplicationType::NavigationAid => (1.0, 10.0),
            ApplicationType::AirTrafficControl => (1.0, 10.0),
            ApplicationType::CoastalSurveillance => (5.0, 60.0),
            ApplicationType::PerimeterSecurity => (1.0, 10.0),
        }
    }

    /// Get the typical frequency bands used for this application
    pub fn typical_frequency_bands(&self) -> Vec<&'static str> {
        match self {
            ApplicationType::AirDefense => vec!["L", "S", "C", "X"],
            ApplicationType::MissileGuidance => vec!["X", "Ku", "Ka"],
            ApplicationType::Surveillance => vec!["VHF", "UHF", "L", "S"],
            ApplicationType::TargetAcquisition => vec!["S", "C", "X"],
            ApplicationType::AewC => vec!["L", "S"],
            ApplicationType::BMD => vec!["UHF", "L", "S"],
            ApplicationType::SurfaceSearch => vec!["S", "X"],
            ApplicationType::FireControl => vec!["X", "Ku", "Ka"],
            ApplicationType::MaritimeSurveillance => vec!["S", "X"],
            ApplicationType::SpaceTracking => vec!["UHF", "L", "S"],
            ApplicationType::BattlefieldSurveillance => vec!["X", "Ku"],
            ApplicationType::WeatherObservation => vec!["S", "C"],
            ApplicationType::NavigationAid => vec!["X"],
            ApplicationType::AirTrafficControl => vec!["L", "S"],
            ApplicationType::CoastalSurveillance => vec!["S", "X"],
            ApplicationType::PerimeterSecurity => vec!["X", "Ku", "K"],
        }
    }

    /// Get typical examples of radar systems for this application
    pub fn typical_examples(&self) -> Vec<&'static str> {
        match self {
            ApplicationType::AirDefense => vec![
                "Patriot radar (AN/MPQ-53/65)",
                "S-400 Triumf radar (91N6E)",
                "NASAMS radar (AN/MPQ-64 Sentinel)",
            ],
            ApplicationType::MissileGuidance => vec![
                "AN/SPG-62 (for Standard missiles)",
                "9S32 (for S-300 missiles)",
                "Guidance radar in AIM-120 AMRAAM",
            ],
            ApplicationType::Surveillance => vec![
                "BMEWS (Ballistic Missile Early Warning System)",
                "JORN (Jindalee Operational Radar Network)",
                "AN/FPS-117 long-range surveillance radar",
            ],
            ApplicationType::TargetAcquisition => vec![
                "AN/APG-77 (F-22 Raptor)",
                "AN/APG-81 (F-35 Lightning II)",
                "Irbis-E (Su-35)",
            ],
            ApplicationType::AewC => vec![
                "AN/APY-1/2 (E-3 Sentry AWACS)",
                "Erieye (Saab 340 AEW&C)",
                "AN/APY-9 (E-2D Advanced Hawkeye)",
            ],
            ApplicationType::BMD => vec![
                "AN/TPY-2 (THAAD)",
                "Sea-Based X-Band Radar",
                "Voronezh radar system",
            ],
            ApplicationType::SurfaceSearch => vec![
                "AN/SPS-67 (Naval surface search)",
                "Furuno marine radar",
                "Terma SCANTER",
            ],
            ApplicationType::FireControl => vec![
                "AN/SPQ-9B (naval gunfire control)",
                "Goalkeeper CIWS radar",
                "Flycatcher radar (anti-aircraft)",
            ],
            ApplicationType::MaritimeSurveillance => vec![
                "AN/APS-149 Littoral Surveillance Radar System",
                "Coastwatcher coastal surveillance radar",
                "AMASCOS maritime patrol system",
            ],
            ApplicationType::SpaceTracking => vec![
                "Space Fence",
                "GRAVES space surveillance system",
                "AN/FPS-85 Phased Array Radar",
            ],
            ApplicationType::BattlefieldSurveillance => vec![
                "AN/TPQ-36/37 Firefinder",
                "ARTHUR artillery hunting radar",
                "Sentinel battlefield surveillance radar",
            ],
            ApplicationType::WeatherObservation => vec![
                "WSR-88D (NEXRAD)",
                "C-band weather radar",
                "Terminal Doppler Weather Radar",
            ],
            ApplicationType::NavigationAid => vec![
                "Airport Surface Detection Equipment",
                "Marine navigation radar",
                "Precision Approach Radar",
            ],
            ApplicationType::AirTrafficControl => vec![
                "ASR-9 (Airport Surveillance Radar)",
                "ARSR-4 (Air Route Surveillance Radar)",
                "STAR 2000 air traffic control radar",
            ],
            ApplicationType::CoastalSurveillance => vec![
                "Sea Giraffe coastal surveillance radar",
                "Kelvin Hughes SharpEye coastal radar",
                "INDRA coastal surveillance radar",
            ],
            ApplicationType::PerimeterSecurity => vec![
                "Ground surveillance radar",
                "Blighter perimeter security radar",
                "FLIR Ranger R2 surveillance radar",
            ],
        }
    }

    /// Get typical performance metrics that are important for this application
    pub fn key_performance_metrics(&self) -> Vec<&'static str> {
        match self {
            ApplicationType::AirDefense => vec![
                "Detection range",
                "Target discrimination",
                "Resistance to jamming",
                "Track accuracy",
                "Multi-target tracking capacity",
            ],
            ApplicationType::MissileGuidance => vec![
                "Precision",
                "Update rate",
                "Resistance to countermeasures",
                "All-weather capability",
                "Tracking accuracy",
            ],
            ApplicationType::Surveillance => vec![
                "Coverage area",
                "Detection range",
                "Target classification",
                "Low probability of intercept",
                "Continuous operation capability",
            ],
            ApplicationType::TargetAcquisition => vec![
                "Target resolution",
                "Identification capability",
                "Track initiation time",
                "Tracking precision",
                "Multiple target handling",
            ],
            ApplicationType::AewC => vec![
                "Coverage volume",
                "Range",
                "Track capacity",
                "Low-altitude detection",
                "Operational altitude",
            ],
            ApplicationType::BMD => vec![
                "Early detection capability",
                "Target discrimination",
                "Trajectory prediction accuracy",
                "Reaction time",
                "Resistance to countermeasures",
            ],
            ApplicationType::SurfaceSearch => vec![
                "Detection range",
                "Resolution",
                "Sea state tolerance",
                "Target classification",
                "Small target detection",
            ],
            ApplicationType::FireControl => vec![
                "Accuracy",
                "Update rate",
                "Resistance to jamming",
                "Target designation speed",
                "Operational in adverse weather",
            ],
            ApplicationType::MaritimeSurveillance => vec![
                "Sea coverage",
                "Ship classification",
                "Small target detection",
                "Persistent monitoring",
                "Integration with AIS",
            ],
            ApplicationType::SpaceTracking => vec![
                "Tracking precision",
                "Debris detection capability",
                "Coverage of orbital paths",
                "Target characterization",
                "Predictive capability",
            ],
            ApplicationType::BattlefieldSurveillance => vec![
                "Moving target detection",
                "Coverage area",
                "Target classification",
                "Mobility",
                "Survivability",
            ],
            ApplicationType::WeatherObservation => vec![
                "Precipitation detection",
                "Wind measurement",
                "Resolution",
                "Update rate",
                "Range",
            ],
            ApplicationType::NavigationAid => vec![
                "Precision",
                "Reliability",
                "Update rate",
                "Integration with navigation systems",
                "Environmental operation",
            ],
            ApplicationType::AirTrafficControl => vec![
                "Detection range",
                "Update rate",
                "Target separation",
                "Altitude measurement",
                "Weather penetration",
            ],
            ApplicationType::CoastalSurveillance => vec![
                "Coverage",
                "Small vessel detection",
                "Continuous operation",
                "Integration with coastal systems",
                "Adverse weather performance",
            ],
            ApplicationType::PerimeterSecurity => vec![
                "Detection reliability",
                "False alarm rate",
                "Coverage uniformity",
                "Classification capability",
                "Environmental tolerance",
            ],
        }
    }

    /// Check if this application type is primarily military
    pub fn is_military(&self) -> bool {
        matches!(self,
            ApplicationType::AirDefense |
            ApplicationType::MissileGuidance |
            ApplicationType::TargetAcquisition |
            ApplicationType::AewC |
            ApplicationType::BMD |
            ApplicationType::FireControl |
            ApplicationType::BattlefieldSurveillance
        )
    }

    /// Check if this application type is primarily civilian
    pub fn is_civilian(&self) -> bool {
        matches!(self,
            ApplicationType::WeatherObservation |
            ApplicationType::NavigationAid |
            ApplicationType::AirTrafficControl
        )
    }

    /// Check if this application type is dual-use (military and civilian)
    pub fn is_dual_use(&self) -> bool {
        !self.is_military() && !self.is_civilian()
    }

    /// Check if this application requires high precision
    pub fn requires_high_precision(&self) -> bool {
        matches!(self,
            ApplicationType::MissileGuidance |
            ApplicationType::FireControl |
            ApplicationType::TargetAcquisition
        )
    }

    /// Check if this application type focuses on long-range detection
    pub fn is_long_range(&self) -> bool {
        matches!(self,
            ApplicationType::Surveillance |
            ApplicationType::BMD |
            ApplicationType::AewC |
            ApplicationType::SpaceTracking
        )
    }
}

impl fmt::Display for ApplicationType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ApplicationType::AirDefense => write!(f, "Air Defense"),
            ApplicationType::MissileGuidance => write!(f, "Missile Guidance"),
            ApplicationType::Surveillance => write!(f, "Surveillance"),
            ApplicationType::TargetAcquisition => write!(f, "Target Acquisition"),
            ApplicationType::AewC => write!(f, "Airborne Early Warning & Control"),
            ApplicationType::BMD => write!(f, "Ballistic Missile Defense"),
            ApplicationType::SurfaceSearch => write!(f, "Surface Search"),
            ApplicationType::FireControl => write!(f, "Fire Control"),
            ApplicationType::MaritimeSurveillance => write!(f, "Maritime Surveillance"),
            ApplicationType::SpaceTracking => write!(f, "Space Tracking"),
            ApplicationType::BattlefieldSurveillance => write!(f, "Battlefield Surveillance"),
            ApplicationType::WeatherObservation => write!(f, "Weather Observation"),
            ApplicationType::NavigationAid => write!(f, "Navigation Aid"),
            ApplicationType::AirTrafficControl => write!(f, "Air Traffic Control"),
            ApplicationType::CoastalSurveillance => write!(f, "Coastal Surveillance"),
            ApplicationType::PerimeterSecurity => write!(f, "Perimeter Security"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_application_type_properties() {
        let app = ApplicationType::AirDefense;
        assert!(!app.description().is_empty());
        
        let (min_range, max_range) = app.typical_range_requirements();
        assert!(min_range > 0.0);
        assert!(max_range > min_range);
        
        let (min_accuracy, max_accuracy) = app.typical_accuracy_requirements();
        assert!(min_accuracy > 0.0);
        assert!(max_accuracy > min_accuracy);
        
        let (min_update, max_update) = app.typical_update_rate_requirements();
        assert!(min_update > 0.0);
        assert!(max_update > min_update);
    }

    #[test]
    fn test_bands_and_examples() {
        let app = ApplicationType::MissileGuidance;
        assert!(!app.typical_frequency_bands().is_empty());
        assert!(!app.typical_examples().is_empty());
        assert!(!app.key_performance_metrics().is_empty());
    }

    #[test]
    fn test_application_categorization() {
        assert!(ApplicationType::AirDefense.is_military());
        assert!(!ApplicationType::AirDefense.is_civilian());
        
        assert!(ApplicationType::WeatherObservation.is_civilian());
        assert!(!ApplicationType::WeatherObservation.is_military());
        
        assert!(ApplicationType::MaritimeSurveillance.is_dual_use());
        
        assert!(ApplicationType::MissileGuidance.requires_high_precision());
        assert!(!ApplicationType::Surveillance.requires_high_precision());
        
        assert!(ApplicationType::BMD.is_long_range());
        assert!(!ApplicationType::FireControl.is_long_range());
    }
} 