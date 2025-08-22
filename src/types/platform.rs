use serde::{Deserialize, Serialize};
use std::fmt;

/// Types of platforms where radar systems can be mounted
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlatformType {
    /// Fixed or mobile ground installations
    GroundBased,
    
    /// Naval vessels
    Shipborne,
    
    /// Aircraft
    Airborne,
    
    /// Satellites and space-based systems
    Spaceborne,
    
    /// Unmanned aerial vehicles/combat aerial vehicles
    DroneMounted,
    
    /// Carried by personnel
    ManPortable,
    
    /// Mounted on ground vehicles
    VehicleMounted,
    
    /// Submarine periscope radars or mast-mounted systems
    Submarine,
}

impl PlatformType {
    /// Get a description of the platform type
    pub fn description(&self) -> &'static str {
        match self {
            PlatformType::GroundBased => "Fixed or mobile ground-based radar installations",
            PlatformType::Shipborne => "Radar systems mounted on naval vessels",
            PlatformType::Airborne => "Radar systems carried by aircraft",
            PlatformType::Spaceborne => "Radar systems on satellites or space platforms",
            PlatformType::DroneMounted => "Radar systems carried by unmanned vehicles",
            PlatformType::ManPortable => "Lightweight radar systems carried by personnel",
            PlatformType::VehicleMounted => "Radar systems mounted on ground vehicles",
            PlatformType::Submarine => "Radar systems mounted on submarine masts",
        }
    }

    /// Get typical power constraints in kilowatts
    pub fn typical_power_constraints(&self) -> (f32, f32) {
        match self {
            PlatformType::GroundBased => (10.0, 1000.0),      // Fixed installations can be very powerful
            PlatformType::Shipborne => (5.0, 500.0),          // Naval vessels have good power generation
            PlatformType::Airborne => (1.0, 100.0),           // Aircraft have moderate power generation
            PlatformType::Spaceborne => (0.5, 10.0),          // Space limitations on power
            PlatformType::DroneMounted => (0.1, 5.0),         // Drones have limited power
            PlatformType::ManPortable => (0.05, 0.5),         // Very limited power
            PlatformType::VehicleMounted => (1.0, 50.0),      // Vehicles have moderate power generation
            PlatformType::Submarine => (0.5, 30.0),           // Limited power when on periscope
        }
    }

    /// Get typical weight constraints in kilograms
    pub fn typical_weight_constraints(&self) -> (f32, f32) {
        match self {
            PlatformType::GroundBased => (100.0, 100000.0),  // Fixed installations can be very heavy
            PlatformType::Shipborne => (50.0, 20000.0),      // Naval vessels can support heavy systems
            PlatformType::Airborne => (20.0, 2000.0),        // Aircraft have significant weight constraints
            PlatformType::Spaceborne => (10.0, 1000.0),      // Space systems are weight critical
            PlatformType::DroneMounted => (0.5, 100.0),      // Drones have strict weight limitations
            PlatformType::ManPortable => (0.5, 20.0),        // Must be carried by personnel
            PlatformType::VehicleMounted => (20.0, 5000.0),  // Vehicles can support moderate weight
            PlatformType::Submarine => (10.0, 1000.0),       // Limited space on submarine masts
        }
    }

    /// Get typical space/volume constraints in cubic meters
    pub fn typical_volume_constraints(&self) -> (f32, f32) {
        match self {
            PlatformType::GroundBased => (1.0, 1000.0),      // Fixed installations have few space constraints
            PlatformType::Shipborne => (0.5, 100.0),         // Naval vessels have good space
            PlatformType::Airborne => (0.1, 10.0),           // Aircraft have significant space constraints
            PlatformType::Spaceborne => (0.05, 5.0),         // Space systems are volume critical
            PlatformType::DroneMounted => (0.01, 0.5),       // Drones have strict volume limitations
            PlatformType::ManPortable => (0.001, 0.05),      // Must be carried by personnel
            PlatformType::VehicleMounted => (0.1, 10.0),     // Vehicles have moderate space
            PlatformType::Submarine => (0.05, 1.0),          // Very limited space on submarine masts
        }
    }

    /// Get typical altitude range in meters
    pub fn typical_altitude_range(&self) -> Option<(f32, f32)> {
        match self {
            PlatformType::GroundBased => Some((0.0, 100.0)),         // Ground to modest height
            PlatformType::Shipborne => Some((5.0, 50.0)),            // Sea level to modest height
            PlatformType::Airborne => Some((0.0, 20000.0)),          // Ground to high altitude
            PlatformType::Spaceborne => Some((200000.0, 800000.0)),  // Low Earth orbit range
            PlatformType::DroneMounted => Some((0.0, 10000.0)),      // Ground to medium altitude
            PlatformType::ManPortable => Some((0.0, 3.0)),           // Ground to human height
            PlatformType::VehicleMounted => Some((0.0, 5.0)),        // Ground to vehicle height
            PlatformType::Submarine => Some((5.0, 30.0)),            // Sea level to periscope depth
        }
    }

    /// Get typical mobility characteristics
    pub fn mobility_characteristics(&self) -> &'static str {
        match self {
            PlatformType::GroundBased => "Fixed or limited mobility with specialized transport",
            PlatformType::Shipborne => "Mobile with vessel at ship speeds",
            PlatformType::Airborne => "Highly mobile at aircraft speeds",
            PlatformType::Spaceborne => "Orbital mobility patterns",
            PlatformType::DroneMounted => "Highly mobile with drone capabilities",
            PlatformType::ManPortable => "Mobile with human operator",
            PlatformType::VehicleMounted => "Mobile with vehicle capabilities",
            PlatformType::Submarine => "Limited to submarine operations",
        }
    }

    /// Get typical deployment challenges
    pub fn deployment_challenges(&self) -> Vec<&'static str> {
        match self {
            PlatformType::GroundBased => vec![
                "Site preparation",
                "Power supply",
                "Physical security",
                "Logistics support",
            ],
            PlatformType::Shipborne => vec![
                "Sea state limitations",
                "Salt water corrosion",
                "Integration with ship systems",
                "Interference from ship structure",
            ],
            PlatformType::Airborne => vec![
                "Weight limitations",
                "Aerodynamic considerations",
                "Power limitations",
                "Environmental extremes",
                "G-force tolerance",
            ],
            PlatformType::Spaceborne => vec![
                "Launch costs",
                "Radiation hardening",
                "Thermal management",
                "Remote maintenance",
                "Long service life requirements",
            ],
            PlatformType::DroneMounted => vec![
                "Severe weight constraints",
                "Power limitations",
                "Datalink requirements",
                "Autonomous operation needs",
            ],
            PlatformType::ManPortable => vec![
                "Extreme weight constraints",
                "Battery life",
                "Ruggedization",
                "Operator training",
                "Heat management",
            ],
            PlatformType::VehicleMounted => vec![
                "Integration with vehicle systems",
                "Power management",
                "Vibration tolerance",
                "Environmental protection",
            ],
            PlatformType::Submarine => vec![
                "Limited exposure time",
                "Watertight integrity",
                "Pressure resistance",
                "Minimal radar cross-section",
                "Salt water protection",
            ],
        }
    }

    /// Get common examples of this platform type
    pub fn common_examples(&self) -> Vec<&'static str> {
        match self {
            PlatformType::GroundBased => vec![
                "Air defense radar installations",
                "Ballistic missile early warning radar",
                "Air traffic control centers",
                "Coastal surveillance stations",
            ],
            PlatformType::Shipborne => vec![
                "Aegis combat systems",
                "Naval air search radars",
                "Navigation radars",
                "Fire control radars",
            ],
            PlatformType::Airborne => vec![
                "AWACS surveillance aircraft",
                "Fighter aircraft radar",
                "Maritime patrol aircraft radar",
                "Weather reconnaissance aircraft",
            ],
            PlatformType::Spaceborne => vec![
                "Synthetic aperture radar satellites",
                "Weather satellites",
                "Military reconnaissance satellites",
                "Orbital surveillance systems",
            ],
            PlatformType::DroneMounted => vec![
                "Surveillance drones",
                "Tactical reconnaissance UAVs",
                "Target acquisition drones",
                "Combat UAVs",
            ],
            PlatformType::ManPortable => vec![
                "Infantry counter-battery radars",
                "Handheld ground penetrating radars",
                "Tactical air defense radar",
                "Personal motion detectors",
            ],
            PlatformType::VehicleMounted => vec![
                "Mobile air defense radar",
                "Counter-battery radar vehicles",
                "Battlefield surveillance vehicles",
                "Ground surveillance radar vehicles",
            ],
            PlatformType::Submarine => vec![
                "Periscope detection radars",
                "Navigation radars on submarine masts",
                "Surface search radars",
                "Targeting radars",
            ],
        }
    }

    /// Check if this platform is mobile
    pub fn is_mobile(&self) -> bool {
        !matches!(self, PlatformType::GroundBased)
    }

    /// Check if this platform is space-based
    pub fn is_space_based(&self) -> bool {
        matches!(self, PlatformType::Spaceborne)
    }

    /// Check if this platform is naval
    pub fn is_naval(&self) -> bool {
        matches!(self, PlatformType::Shipborne | PlatformType::Submarine)
    }

    /// Check if this platform is aerial
    pub fn is_aerial(&self) -> bool {
        matches!(self, PlatformType::Airborne | PlatformType::DroneMounted)
    }

    /// Check if this platform is ground-based
    pub fn is_ground_based(&self) -> bool {
        matches!(self, 
            PlatformType::GroundBased | 
            PlatformType::ManPortable | 
            PlatformType::VehicleMounted
        )
    }
}

impl fmt::Display for PlatformType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PlatformType::GroundBased => write!(f, "Ground-based"),
            PlatformType::Shipborne => write!(f, "Shipborne"),
            PlatformType::Airborne => write!(f, "Airborne"),
            PlatformType::Spaceborne => write!(f, "Spaceborne"),
            PlatformType::DroneMounted => write!(f, "Drone-mounted"),
            PlatformType::ManPortable => write!(f, "Man-portable"),
            PlatformType::VehicleMounted => write!(f, "Vehicle-mounted"),
            PlatformType::Submarine => write!(f, "Submarine"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_platform_constraints() {
        let (min_power, max_power) = PlatformType::Airborne.typical_power_constraints();
        assert!(min_power > 0.0);
        assert!(max_power > min_power);
        
        let (min_weight, max_weight) = PlatformType::Shipborne.typical_weight_constraints();
        assert!(min_weight > 0.0);
        assert!(max_weight > min_weight);
        
        let (min_volume, max_volume) = PlatformType::DroneMounted.typical_volume_constraints();
        assert!(min_volume > 0.0);
        assert!(max_volume > min_volume);
    }

    #[test]
    fn test_altitude_range() {
        let altitude_range = PlatformType::Airborne.typical_altitude_range();
        assert!(altitude_range.is_some());
        let (min_alt, max_alt) = altitude_range.unwrap();
        assert!(max_alt > min_alt);
    }

    #[test]
    fn test_is_functions() {
        assert!(PlatformType::Shipborne.is_mobile());
        assert!(!PlatformType::GroundBased.is_mobile());
        
        assert!(PlatformType::Spaceborne.is_space_based());
        assert!(!PlatformType::Airborne.is_space_based());
        
        assert!(PlatformType::Shipborne.is_naval());
        assert!(PlatformType::Submarine.is_naval());
        assert!(!PlatformType::Airborne.is_naval());
        
        assert!(PlatformType::Airborne.is_aerial());
        assert!(PlatformType::DroneMounted.is_aerial());
        assert!(!PlatformType::Shipborne.is_aerial());
        
        assert!(PlatformType::GroundBased.is_ground_based());
        assert!(PlatformType::VehicleMounted.is_ground_based());
        assert!(!PlatformType::Airborne.is_ground_based());
    }

    #[test]
    fn test_challenges_and_examples() {
        assert!(!PlatformType::Airborne.deployment_challenges().is_empty());
        assert!(!PlatformType::Shipborne.common_examples().is_empty());
    }
} 