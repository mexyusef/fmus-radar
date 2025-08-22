use serde::{Deserialize, Serialize};
use std::fmt;

/// Types of radar systems based on their design and operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RadarType {
    /// Active Electronically Scanned Array
    /// Uses electronic steering to direct the radar beam without moving parts
    AESA,
    
    /// Passive Electronically Scanned Array
    /// Uses a single transmitter and electronic phase shifters
    PESA,
    
    /// Mechanically Scanned Array
    /// Uses physical movement of the antenna to direct the radar beam
    MechanicallyScanned,
    
    /// Passive Receiver radar system
    /// Only receives signals, does not transmit
    PassiveReceiver,
    
    /// Over-The-Horizon radar
    /// Can detect targets beyond the horizon using ionospheric reflection
    OverTheHorizon,
    
    /// Bistatic radar
    /// Transmitter and receiver are separated by a significant distance
    Bistatic,
    
    /// Multistatic radar
    /// Multiple receivers/transmitters working together
    Multistatic,
    
    /// Synthetic Aperture Radar
    /// Uses relative motion to create high-resolution images
    Synthetic,
    
    /// Quantum radar
    /// Uses quantum entanglement for detection
    Quantum,
    
    /// Hybrid radar system
    /// Combines multiple radar types
    Hybrid,
}

impl RadarType {
    /// Get the primary advantages of this radar type
    pub fn advantages(&self) -> Vec<&'static str> {
        match self {
            RadarType::AESA => vec![
                "Rapid beam steering",
                "Multiple target tracking",
                "Low probability of intercept",
                "High reliability (graceful degradation)",
                "Resistance to jamming",
            ],
            RadarType::PESA => vec![
                "Lower cost than AESA",
                "Electronic beam steering",
                "Good reliability",
                "Can handle multiple targets",
            ],
            RadarType::MechanicallyScanned => vec![
                "Simple design",
                "Low cost",
                "Well-established technology",
                "High power output possible",
            ],
            RadarType::PassiveReceiver => vec![
                "Completely covert operation",
                "Lower power requirements",
                "Cannot be detected by radar warning receivers",
            ],
            RadarType::OverTheHorizon => vec![
                "Very long detection ranges",
                "Can see beyond the horizon",
                "Wide area coverage",
            ],
            RadarType::Bistatic => vec![
                "Improved stealth target detection",
                "Receiver difficult to detect",
                "Higher survivability",
            ],
            RadarType::Multistatic => vec![
                "Enhanced target tracking",
                "Better resistance to jamming",
                "Improved detection of stealth targets",
                "Increased coverage area",
            ],
            RadarType::Synthetic => vec![
                "Very high resolution imaging",
                "All-weather capability",
                "Day/night operation",
                "Ground penetration possible",
            ],
            RadarType::Quantum => vec![
                "Potential for unprecedented sensitivity",
                "May defeat stealth technology",
                "Low power requirements",
            ],
            RadarType::Hybrid => vec![
                "Combines advantages of multiple systems",
                "Adaptable to various missions",
                "Redundancy and resilience",
            ],
        }
    }

    /// Get the primary limitations of this radar type
    pub fn limitations(&self) -> Vec<&'static str> {
        match self {
            RadarType::AESA => vec![
                "High cost",
                "Complex technology",
                "High power consumption",
                "Heat management challenges",
            ],
            RadarType::PESA => vec![
                "Single point of failure (transmitter)",
                "Less flexible than AESA",
                "Limited in simultaneous operations",
            ],
            RadarType::MechanicallyScanned => vec![
                "Slow scanning speed",
                "Limited tracking capabilities",
                "Moving parts reduce reliability",
                "Larger and heavier",
            ],
            RadarType::PassiveReceiver => vec![
                "Depends on external emissions",
                "Reduced range precision",
                "Requires complex signal processing",
            ],
            RadarType::OverTheHorizon => vec![
                "Lower resolution",
                "Affected by ionospheric conditions",
                "Large size requirements",
                "Complex signal processing needed",
            ],
            RadarType::Bistatic => vec![
                "Complex synchronization",
                "Difficult deployment",
                "Challenging data fusion",
            ],
            RadarType::Multistatic => vec![
                "Very complex coordination",
                "Expensive deployment",
                "Complex data fusion requirements",
            ],
            RadarType::Synthetic => vec![
                "Complex processing requirements",
                "Limited real-time capability",
                "Motion compensation challenges",
            ],
            RadarType::Quantum => vec![
                "Experimental technology",
                "Requires extreme cooling",
                "Currently limited range",
            ],
            RadarType::Hybrid => vec![
                "Extremely complex",
                "High cost",
                "Integration challenges",
                "Increased weight and power requirements",
            ],
        }
    }

    /// Get the typical applications for this radar type
    pub fn typical_applications(&self) -> Vec<&'static str> {
        match self {
            RadarType::AESA => vec![
                "Modern fighter aircraft",
                "Advanced surface warships",
                "High-end air defense systems",
                "Advanced surveillance platforms",
            ],
            RadarType::PESA => vec![
                "Older generation fighter aircraft",
                "Surface-to-air missile systems",
                "Naval radar systems",
                "Ground-based air defense",
            ],
            RadarType::MechanicallyScanned => vec![
                "Airport surveillance",
                "Weather monitoring",
                "Older military platforms",
                "Naval navigation",
            ],
            RadarType::PassiveReceiver => vec![
                "Electronic intelligence (ELINT)",
                "Covert surveillance",
                "Anti-radiation missiles",
                "Stealth platforms",
            ],
            RadarType::OverTheHorizon => vec![
                "Early warning systems",
                "Maritime surveillance",
                "Strategic air defense",
            ],
            RadarType::Bistatic => vec![
                "Counter-stealth operations",
                "Covert surveillance",
                "Research applications",
            ],
            RadarType::Multistatic => vec![
                "Advanced air defense networks",
                "Counter-stealth operations",
                "Wide area surveillance",
            ],
            RadarType::Synthetic => vec![
                "Reconnaissance satellites",
                "Terrain mapping",
                "Geological surveys",
                "Naval ice navigation",
            ],
            RadarType::Quantum => vec![
                "Research applications",
                "Future stealth detection",
                "Medical imaging research",
            ],
            RadarType::Hybrid => vec![
                "Advanced military platforms",
                "Multi-mission systems",
                "High-performance requirements",
            ],
        }
    }

    /// Get the decade when this radar technology first became operational
    pub fn first_operational_decade(&self) -> &'static str {
        match self {
            RadarType::MechanicallyScanned => "1930s",
            RadarType::OverTheHorizon => "1950s",
            RadarType::PassiveReceiver => "1960s",
            RadarType::PESA => "1970s",
            RadarType::Bistatic => "1970s",
            RadarType::Multistatic => "1980s",
            RadarType::Synthetic => "1980s",
            RadarType::AESA => "1990s",
            RadarType::Hybrid => "2000s",
            RadarType::Quantum => "2010s (experimental)",
        }
    }

    /// Get a technological maturity rating from 1 (experimental) to 5 (mature)
    pub fn technology_maturity(&self) -> u8 {
        match self {
            RadarType::MechanicallyScanned => 5,
            RadarType::PESA => 5,
            RadarType::PassiveReceiver => 5,
            RadarType::OverTheHorizon => 4,
            RadarType::AESA => 4,
            RadarType::Bistatic => 4,
            RadarType::Synthetic => 4,
            RadarType::Multistatic => 3,
            RadarType::Hybrid => 3,
            RadarType::Quantum => 1,
        }
    }

    /// Get a relative cost rating from 1 (least expensive) to 5 (most expensive)
    pub fn relative_cost(&self) -> u8 {
        match self {
            RadarType::MechanicallyScanned => 1,
            RadarType::PassiveReceiver => 2,
            RadarType::PESA => 3,
            RadarType::OverTheHorizon => 3,
            RadarType::Synthetic => 3,
            RadarType::Bistatic => 3,
            RadarType::AESA => 4,
            RadarType::Multistatic => 4,
            RadarType::Hybrid => 5,
            RadarType::Quantum => 5,
        }
    }
}

impl fmt::Display for RadarType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RadarType::AESA => write!(f, "AESA"),
            RadarType::PESA => write!(f, "PESA"),
            RadarType::MechanicallyScanned => write!(f, "Mechanically Scanned"),
            RadarType::PassiveReceiver => write!(f, "Passive Receiver"),
            RadarType::OverTheHorizon => write!(f, "Over-The-Horizon"),
            RadarType::Bistatic => write!(f, "Bistatic"),
            RadarType::Multistatic => write!(f, "Multistatic"),
            RadarType::Synthetic => write!(f, "Synthetic Aperture"),
            RadarType::Quantum => write!(f, "Quantum"),
            RadarType::Hybrid => write!(f, "Hybrid"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_advantages() {
        assert!(RadarType::AESA.advantages().contains(&"Rapid beam steering"));
        assert!(RadarType::PESA.advantages().contains(&"Lower cost than AESA"));
    }

    #[test]
    fn test_limitations() {
        assert!(RadarType::AESA.limitations().contains(&"High cost"));
        assert!(RadarType::MechanicallyScanned.limitations().contains(&"Slow scanning speed"));
    }

    #[test]
    fn test_applications() {
        assert!(RadarType::AESA.typical_applications().contains(&"Modern fighter aircraft"));
        assert!(RadarType::OverTheHorizon.typical_applications().contains(&"Early warning systems"));
    }

    #[test]
    fn test_maturity() {
        assert_eq!(RadarType::MechanicallyScanned.technology_maturity(), 5);
        assert_eq!(RadarType::Quantum.technology_maturity(), 1);
    }

    #[test]
    fn test_relative_cost() {
        assert!(RadarType::AESA.relative_cost() > RadarType::MechanicallyScanned.relative_cost());
        assert_eq!(RadarType::Quantum.relative_cost(), 5);
    }
} 