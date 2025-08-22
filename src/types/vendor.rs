use serde::{Deserialize, Serialize};
use std::fmt;
use chrono::Datelike;
use super::country::Country;

/// Represents a radar system vendor/manufacturer
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Vendor {
    /// Name of the vendor
    pub name: String,
    
    /// Country of origin
    pub country: Country,
    
    /// Abbreviated name or acronym if applicable
    pub acronym: Option<String>,
    
    /// Year established
    pub year_established: Option<u16>,
    
    /// Specialization areas
    pub specializations: Vec<VendorSpecialization>,
    
    /// Whether the vendor is primarily a defense contractor
    pub is_defense_primary: bool,
}

/// Areas of specialization for radar vendors
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VendorSpecialization {
    /// Aircraft radar systems
    AirborneRadar,
    
    /// Naval/maritime radar systems
    NavalRadar,
    
    /// Ground-based radar systems
    GroundRadar,
    
    /// Space-based radar systems
    SpaceRadar,
    
    /// Air defense systems
    AirDefense,
    
    /// Electronic warfare systems
    ElectronicWarfare,
    
    /// Advanced fire control systems
    FireControl,
    
    /// Integration services
    SystemIntegration,
    
    /// Weather radar systems
    WeatherRadar,
    
    /// Research and development focused
    ResearchDevelopment,
    
    /// Civilian air traffic control
    AirTrafficControl,
    
    /// Marine/navigation radar
    MarineNavigation,
}

impl Vendor {
    /// Create a new vendor
    pub fn new(
        name: impl Into<String>,
        country: Country,
        acronym: Option<String>,
        year_established: Option<u16>,
        specializations: Vec<VendorSpecialization>,
        is_defense_primary: bool,
    ) -> Self {
        Self {
            name: name.into(),
            country,
            acronym,
            year_established,
            specializations,
            is_defense_primary,
        }
    }

    /// Check if the vendor specializes in a specific area
    pub fn has_specialization(&self, specialization: VendorSpecialization) -> bool {
        self.specializations.contains(&specialization)
    }

    /// Get the vendor's age in years since establishment
    pub fn age(&self) -> Option<u16> {
        self.year_established.map(|year| {
            let current_year = chrono::Utc::now().year() as u16;
            current_year - year
        })
    }

    /// Check if the vendor is from a NATO country
    pub fn is_from_nato_country(&self) -> bool {
        self.country.is_nato_member()
    }

    /// Check if the vendor is from a major radar-producing country
    pub fn is_from_major_radar_producer(&self) -> bool {
        self.country.is_major_producer()
    }

    /// Determine if the vendor primarily serves military customers
    pub fn is_military_focused(&self) -> bool {
        self.is_defense_primary
    }

    /// Create a Northrop Grumman vendor instance
    pub fn northrop_grumman() -> Self {
        Self::new(
            "Northrop Grumman",
            Country::USA,
            Some("NG".to_string()),
            Some(1939),
            vec![
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::GroundRadar,
                VendorSpecialization::SpaceRadar,
                VendorSpecialization::FireControl,
                VendorSpecialization::ElectronicWarfare,
            ],
            true,
        )
    }

    /// Create a Raytheon vendor instance
    pub fn raytheon() -> Self {
        Self::new(
            "Raytheon",
            Country::USA,
            None,
            Some(1922),
            vec![
                VendorSpecialization::AirDefense,
                VendorSpecialization::NavalRadar,
                VendorSpecialization::FireControl,
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::ElectronicWarfare,
            ],
            true,
        )
    }

    /// Create a Thales vendor instance
    pub fn thales() -> Self {
        Self::new(
            "Thales Group",
            Country::France,
            Some("Thales".to_string()),
            Some(2000), // Formed from merger, though has much older roots
            vec![
                VendorSpecialization::NavalRadar,
                VendorSpecialization::AirTrafficControl,
                VendorSpecialization::GroundRadar,
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::SystemIntegration,
            ],
            true,
        )
    }

    /// Create an Almaz-Antey vendor instance
    pub fn almaz_antey() -> Self {
        Self::new(
            "Almaz-Antey",
            Country::Russia,
            None,
            Some(2002), // Formed from merger, though has much older roots
            vec![
                VendorSpecialization::AirDefense,
                VendorSpecialization::GroundRadar,
                VendorSpecialization::ElectronicWarfare,
                VendorSpecialization::SystemIntegration,
            ],
            true,
        )
    }

    /// Create a Leonardo vendor instance
    pub fn leonardo() -> Self {
        Self::new(
            "Leonardo S.p.A.",
            Country::Italy,
            Some("Leonardo".to_string()),
            Some(1948), // As Finmeccanica, renamed to Leonardo in 2016
            vec![
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::NavalRadar,
                VendorSpecialization::FireControl,
                VendorSpecialization::AirTrafficControl,
                VendorSpecialization::ElectronicWarfare,
            ],
            true,
        )
    }

    /// Create a Lockheed Martin vendor instance
    pub fn lockheed_martin() -> Self {
        Self::new(
            "Lockheed Martin",
            Country::USA,
            Some("LM".to_string()),
            Some(1995), // Formed from merger of Lockheed and Martin Marietta
            vec![
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::SpaceRadar,
                VendorSpecialization::FireControl,
                VendorSpecialization::SystemIntegration,
            ],
            true,
        )
    }

    /// Create a CETC vendor instance
    pub fn cetc() -> Self {
        Self::new(
            "China Electronics Technology Group Corporation",
            Country::China,
            Some("CETC".to_string()),
            Some(2002),
            vec![
                VendorSpecialization::GroundRadar,
                VendorSpecialization::AirDefense,
                VendorSpecialization::NavalRadar,
                VendorSpecialization::ElectronicWarfare,
                VendorSpecialization::ResearchDevelopment,
            ],
            true,
        )
    }

    /// Create an IAI/Elta Systems vendor instance
    pub fn iai_elta() -> Self {
        Self::new(
            "Elta Systems (Israel Aerospace Industries)",
            Country::Israel,
            Some("Elta".to_string()),
            Some(1967),
            vec![
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::GroundRadar,
                VendorSpecialization::ElectronicWarfare,
                VendorSpecialization::NavalRadar,
                VendorSpecialization::AirDefense,
            ],
            true,
        )
    }

    /// Create a Saab vendor instance
    pub fn saab() -> Self {
        Self::new(
            "Saab AB",
            Country::Sweden,
            Some("Saab".to_string()),
            Some(1937),
            vec![
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::NavalRadar,
                VendorSpecialization::GroundRadar,
                VendorSpecialization::AirTrafficControl,
                VendorSpecialization::FireControl,
            ],
            true,
        )
    }

    /// Create a Hensoldt vendor instance
    pub fn hensoldt() -> Self {
        Self::new(
            "Hensoldt",
            Country::Germany,
            None,
            Some(2017), // Spun off from Airbus Defense, but technology lineage is much older
            vec![
                VendorSpecialization::AirborneRadar,
                VendorSpecialization::NavalRadar,
                VendorSpecialization::GroundRadar,
                VendorSpecialization::ElectronicWarfare,
                VendorSpecialization::FireControl,
            ],
            true,
        )
    }
}

impl fmt::Display for Vendor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(acronym) = &self.acronym {
            write!(f, "{} ({}), {}", self.name, acronym, self.country)
        } else {
            write!(f, "{}, {}", self.name, self.country)
        }
    }
}

impl fmt::Display for VendorSpecialization {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VendorSpecialization::AirborneRadar => write!(f, "Airborne Radar"),
            VendorSpecialization::NavalRadar => write!(f, "Naval Radar"),
            VendorSpecialization::GroundRadar => write!(f, "Ground Radar"),
            VendorSpecialization::SpaceRadar => write!(f, "Space Radar"),
            VendorSpecialization::AirDefense => write!(f, "Air Defense"),
            VendorSpecialization::ElectronicWarfare => write!(f, "Electronic Warfare"),
            VendorSpecialization::FireControl => write!(f, "Fire Control"),
            VendorSpecialization::SystemIntegration => write!(f, "System Integration"),
            VendorSpecialization::WeatherRadar => write!(f, "Weather Radar"),
            VendorSpecialization::ResearchDevelopment => write!(f, "Research & Development"),
            VendorSpecialization::AirTrafficControl => write!(f, "Air Traffic Control"),
            VendorSpecialization::MarineNavigation => write!(f, "Marine Navigation"),
        }
    }
}

/// Repository for looking up radar vendors
pub struct VendorRepository {
    vendors: Vec<Vendor>,
}

impl VendorRepository {
    /// Create a new repository with common vendors
    pub fn new() -> Self {
        Self {
            vendors: vec![
                Vendor::northrop_grumman(),
                Vendor::raytheon(),
                Vendor::thales(),
                Vendor::almaz_antey(),
                Vendor::leonardo(),
                Vendor::lockheed_martin(),
                Vendor::cetc(),
                Vendor::iai_elta(),
                Vendor::saab(),
                Vendor::hensoldt(),
            ],
        }
    }

    /// Create an empty repository
    pub fn empty() -> Self {
        Self { vendors: vec![] }
    }

    /// Add a vendor to the repository
    pub fn add_vendor(&mut self, vendor: Vendor) {
        self.vendors.push(vendor);
    }

    /// Find vendors by country
    pub fn find_by_country(&self, country: &Country) -> Vec<&Vendor> {
        self.vendors
            .iter()
            .filter(|v| &v.country == country)
            .collect()
    }

    /// Find vendors by specialization
    pub fn find_by_specialization(&self, specialization: VendorSpecialization) -> Vec<&Vendor> {
        self.vendors
            .iter()
            .filter(|v| v.has_specialization(specialization))
            .collect()
    }

    /// Find vendors by name (partial match)
    pub fn find_by_name(&self, name_part: &str) -> Vec<&Vendor> {
        let name_part = name_part.to_lowercase();
        self.vendors
            .iter()
            .filter(|v| {
                v.name.to_lowercase().contains(&name_part)
                    || v.acronym
                        .as_ref()
                        .map(|a| a.to_lowercase().contains(&name_part))
                        .unwrap_or(false)
            })
            .collect()
    }

    /// Find NATO vendors
    pub fn find_nato_vendors(&self) -> Vec<&Vendor> {
        self.vendors
            .iter()
            .filter(|v| v.is_from_nato_country())
            .collect()
    }

    /// Get all vendors
    pub fn all(&self) -> &[Vendor] {
        &self.vendors
    }
}

impl Default for VendorRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vendor_creation() {
        let vendor = Vendor::new(
            "Test Radar Inc.",
            Country::USA,
            Some("TRI".to_string()),
            Some(2000),
            vec![VendorSpecialization::AirborneRadar],
            true,
        );

        assert_eq!(vendor.name, "Test Radar Inc.");
        assert_eq!(vendor.country, Country::USA);
        assert_eq!(vendor.acronym, Some("TRI".to_string()));
        assert_eq!(vendor.year_established, Some(2000));
        assert!(vendor.has_specialization(VendorSpecialization::AirborneRadar));
        assert!(!vendor.has_specialization(VendorSpecialization::NavalRadar));
        assert!(vendor.is_military_focused());
    }

    #[test]
    fn test_factory_methods() {
        let raytheon = Vendor::raytheon();
        assert_eq!(raytheon.name, "Raytheon");
        assert_eq!(raytheon.country, Country::USA);
        
        let thales = Vendor::thales();
        assert_eq!(thales.name, "Thales Group");
        assert_eq!(thales.country, Country::France);
        
        let iai = Vendor::iai_elta();
        assert_eq!(iai.country, Country::Israel);
        assert!(iai.has_specialization(VendorSpecialization::ElectronicWarfare));
    }

    #[test]
    fn test_vendor_repository() {
        let repo = VendorRepository::new();
        
        // Test finding by country
        let us_vendors = repo.find_by_country(&Country::USA);
        assert!(us_vendors.len() >= 3); // At least Northrop Grumman, Raytheon, and Lockheed Martin
        
        // Test finding by specialization
        let naval_vendors = repo.find_by_specialization(VendorSpecialization::NavalRadar);
        assert!(!naval_vendors.is_empty());
        
        // Test finding by name
        let thales_vendors = repo.find_by_name("Thales");
        assert!(!thales_vendors.is_empty());
        
        // Test finding NATO vendors
        let nato_vendors = repo.find_nato_vendors();
        assert!(!nato_vendors.is_empty());
        for vendor in nato_vendors {
            assert!(vendor.is_from_nato_country());
        }
    }
    
    #[test]
    fn test_vendor_display() {
        let vendor1 = Vendor::new(
            "Test Radar Inc.",
            Country::USA,
            Some("TRI".to_string()),
            Some(2000),
            vec![],
            true,
        );
        assert_eq!(vendor1.to_string(), "Test Radar Inc. (TRI), USA");
        
        let vendor2 = Vendor::new(
            "No Acronym Corp",
            Country::Canada,
            None,
            Some(1995),
            vec![],
            false,
        );
        assert_eq!(vendor2.to_string(), "No Acronym Corp, Canada");
    }
    
    #[test]
    fn test_vendor_age() {
        let current_year = chrono::Utc::now().year() as u16;
        
        let vendor = Vendor::new(
            "Test",
            Country::USA,
            None,
            Some(current_year - 20),
            vec![],
            false,
        );
        
        assert_eq!(vendor.age(), Some(20));
        
        let new_vendor = Vendor::new(
            "New Test",
            Country::USA,
            None,
            None, // Unknown establishment year
            vec![],
            false,
        );
        
        assert_eq!(new_vendor.age(), None);
    }
} 