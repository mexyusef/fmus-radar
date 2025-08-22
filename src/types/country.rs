use serde::{Deserialize, Serialize};
use std::fmt;

/// Country enumeration for radar system origins
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Country {
    /// United States of America
    USA,
    
    /// Russian Federation
    Russia,
    
    /// People's Republic of China
    China,
    
    /// United Kingdom
    UK,
    
    /// France
    France,
    
    /// Germany
    Germany,
    
    /// Israel
    Israel,
    
    /// Italy
    Italy,
    
    /// Japan
    Japan,
    
    /// Sweden
    Sweden,
    
    /// South Korea
    SouthKorea,
    
    /// Ukraine
    Ukraine,
    
    /// India
    India,
    
    /// Netherlands
    Netherlands,
    
    /// Australia
    Australia,
    
    /// Canada
    Canada,
    
    /// Spain
    Spain,
    
    /// Turkey
    Turkey,
    
    /// Switzerland
    Switzerland,
    
    /// Norway
    Norway,
    
    /// Multiple countries (multinational project)
    Multinational,
    
    /// Other country not explicitly listed
    Other(String),
}

impl Country {
    /// Get the full name of the country
    pub fn full_name(&self) -> String {
        match self {
            Country::USA => "United States of America".to_string(),
            Country::Russia => "Russian Federation".to_string(),
            Country::China => "People's Republic of China".to_string(),
            Country::UK => "United Kingdom".to_string(),
            Country::France => "France".to_string(),
            Country::Germany => "Germany".to_string(),
            Country::Israel => "Israel".to_string(),
            Country::Italy => "Italy".to_string(),
            Country::Japan => "Japan".to_string(),
            Country::Sweden => "Sweden".to_string(),
            Country::SouthKorea => "South Korea".to_string(),
            Country::Ukraine => "Ukraine".to_string(),
            Country::India => "India".to_string(),
            Country::Netherlands => "Netherlands".to_string(),
            Country::Australia => "Australia".to_string(),
            Country::Canada => "Canada".to_string(),
            Country::Spain => "Spain".to_string(),
            Country::Turkey => "Turkey".to_string(),
            Country::Switzerland => "Switzerland".to_string(),
            Country::Norway => "Norway".to_string(),
            Country::Multinational => "Multinational".to_string(),
            Country::Other(name) => name.clone(),
        }
    }

    /// Get the ISO 3166-1 alpha-2 country code
    pub fn alpha2_code(&self) -> Option<&'static str> {
        match self {
            Country::USA => Some("US"),
            Country::Russia => Some("RU"),
            Country::China => Some("CN"),
            Country::UK => Some("GB"),
            Country::France => Some("FR"),
            Country::Germany => Some("DE"),
            Country::Israel => Some("IL"),
            Country::Italy => Some("IT"),
            Country::Japan => Some("JP"),
            Country::Sweden => Some("SE"),
            Country::SouthKorea => Some("KR"),
            Country::Ukraine => Some("UA"),
            Country::India => Some("IN"),
            Country::Netherlands => Some("NL"),
            Country::Australia => Some("AU"),
            Country::Canada => Some("CA"),
            Country::Spain => Some("ES"),
            Country::Turkey => Some("TR"),
            Country::Switzerland => Some("CH"),
            Country::Norway => Some("NO"),
            Country::Multinational | Country::Other(_) => None,
        }
    }

    /// Get the ISO 3166-1 alpha-3 country code
    pub fn alpha3_code(&self) -> Option<&'static str> {
        match self {
            Country::USA => Some("USA"),
            Country::Russia => Some("RUS"),
            Country::China => Some("CHN"),
            Country::UK => Some("GBR"),
            Country::France => Some("FRA"),
            Country::Germany => Some("DEU"),
            Country::Israel => Some("ISR"),
            Country::Italy => Some("ITA"),
            Country::Japan => Some("JPN"),
            Country::Sweden => Some("SWE"),
            Country::SouthKorea => Some("KOR"),
            Country::Ukraine => Some("UKR"),
            Country::India => Some("IND"),
            Country::Netherlands => Some("NLD"),
            Country::Australia => Some("AUS"),
            Country::Canada => Some("CAN"),
            Country::Spain => Some("ESP"),
            Country::Turkey => Some("TUR"),
            Country::Switzerland => Some("CHE"),
            Country::Norway => Some("NOR"),
            Country::Multinational | Country::Other(_) => None,
        }
    }

    /// Get major radar vendors from this country
    pub fn major_vendors(&self) -> Vec<&'static str> {
        match self {
            Country::USA => vec![
                "Northrop Grumman",
                "Raytheon",
                "Lockheed Martin",
                "L3Harris",
                "General Dynamics",
                "Boeing",
            ],
            Country::Russia => vec![
                "Almaz-Antey",
                "KRET",
                "RTI Systems",
                "Phazotron-NIIR",
                "NPO Vega",
                "NNIIRT",
            ],
            Country::China => vec![
                "CETC",
                "AVIC",
                "CASIC",
                "CPMIEC",
                "NRIET",
            ],
            Country::UK => vec![
                "BAE Systems",
                "Thales UK",
                "Leonardo UK",
                "QinetiQ",
                "Kelvin Hughes",
            ],
            Country::France => vec![
                "Thales",
                "Safran",
                "Airbus Defence and Space",
                "MBDA",
            ],
            Country::Germany => vec![
                "Hensoldt",
                "Diehl Defence",
                "MBDA Deutschland",
                "Rohde & Schwarz",
            ],
            Country::Israel => vec![
                "Elta Systems (IAI)",
                "Rafael Advanced Defense Systems",
                "Elbit Systems",
            ],
            Country::Italy => vec![
                "Leonardo",
                "Elettronica",
                "MBDA Italia",
            ],
            Country::Japan => vec![
                "Mitsubishi Electric",
                "Toshiba",
                "Fujitsu",
                "NEC",
                "Japan Radio Company",
            ],
            Country::Sweden => vec![
                "Saab",
                "Ericsson",
            ],
            Country::SouthKorea => vec![
                "LIG Nex1",
                "Hanwha Systems",
                "Samsung Thales",
            ],
            Country::Ukraine => vec![
                "Iskra",
                "Kvant",
                "Motor Sich",
            ],
            Country::India => vec![
                "Bharat Electronics Limited",
                "Defence Research and Development Organisation",
                "Astra Microwave",
            ],
            Country::Netherlands => vec![
                "Thales Nederland",
                "Fokker",
            ],
            Country::Australia => vec![
                "CEA Technologies",
                "BAE Systems Australia",
            ],
            Country::Canada => vec![
                "Raytheon Canada",
                "MDA",
                "L3Harris Canada",
            ],
            Country::Spain => vec![
                "Indra Sistemas",
                "Navantia",
            ],
            Country::Turkey => vec![
                "Aselsan",
                "Roketsan",
                "Havelsan",
            ],
            Country::Switzerland => vec![
                "Skyguide",
                "RUAG",
            ],
            Country::Norway => vec![
                "Kongsberg Defence & Aerospace",
                "Nammo",
            ],
            Country::Multinational => vec![
                "MBDA",
                "Airbus",
                "NATO agencies",
                "Eurosam",
            ],
            Country::Other(_) => vec![],
        }
    }

    /// Get notable radar systems from this country
    pub fn notable_radar_systems(&self) -> Vec<&'static str> {
        match self {
            Country::USA => vec![
                "AN/APG-77 (F-22 Raptor)",
                "AN/APG-81 (F-35 Lightning II)",
                "AN/SPY-1 (Aegis)",
                "AN/TPY-2 (THAAD)",
                "AN/MPQ-53/65 (Patriot)",
            ],
            Country::Russia => vec![
                "Irbis-E (Su-35)",
                "N036 Byelka (Su-57)",
                "S-400 Triumf radar (91N6E)",
                "Nebo-M",
                "Podsolnukh-E (OTH)",
            ],
            Country::China => vec![
                "KLJ-7A (JF-17)",
                "Type 348 (Type 052D destroyer)",
                "JY-27A (VHF AESA anti-stealth)",
                "YLC-8B (3D surveillance)",
                "SLC-7 (anti-stealth)",
            ],
            Country::UK => vec![
                "Sampson (Type 45 destroyer)",
                "CAPTOR (Typhoon)",
                "Searchwater (Airborne Early Warning)",
                "ARTIST (Anti-ship)",
                "Giraffe AMB",
            ],
            Country::France => vec![
                "RBE2-AA (Rafale)",
                "Ground Master 400",
                "Arabel (PAAMS)",
                "SMART-L (multinational)",
                "Sea Fire 500",
            ],
            Country::Germany => vec![
                "IRIS-T SLM radar",
                "TRS-4D (Frigates)",
                "TRML-4D",
                "SPEXER 2000",
                "COBRA (counter-battery)",
            ],
            Country::Israel => vec![
                "EL/M-2084 (Iron Dome)",
                "EL/M-2248 MF-STAR (Naval AESA)",
                "EL/M-2032 (Fighter radar)",
                "EL/M-2090 Terra (OTH)",
                "Green Pine (Arrow missile defense)",
            ],
            Country::Italy => vec![
                "Kronos Grand (multi-function)",
                "EMPAR (naval)",
                "RAN-40L (air defense)",
                "AESA Grifo-E (fighter aircraft)",
                "Gabbiano (maritime patrol)",
            ],
            Country::Japan => vec![
                "J/FPS-5 (air defense)",
                "J/APG-1 (F-2 fighter)",
                "J/FPS-7 (early warning)",
                "J/TPS-102 (3D surveillance)",
                "OPS-24 (maritime)",
            ],
            Country::Sweden => vec![
                "Erieye (AEW&C)",
                "Giraffe AMB (air defense)",
                "PS-890 (coastal surveillance)",
                "ARTHUR (artillery hunting)",
                "PS-05/A (Gripen fighter)",
            ],
            Country::SouthKorea => vec![
                "AESA radar for KF-X",
                "TPS-830K (surveillance)",
                "SPY-1K (KDX-III destroyer)",
                "SPS-550K (naval)",
                "TPS-840K (surveillance)",
            ],
            Country::Ukraine => vec![
                "36D6 (ST-68)",
                "Kolchuga passive sensor",
                "Mineral-ME (anti-ship)",
                "Bukovel-AD (counter-drone)",
                "P-18 Malakhit",
            ],
            Country::India => vec![
                "Rajendra radar",
                "Uttam AESA (Tejas fighter)",
                "LRDE Arudhra (surveillance)",
                "RAWL-02 Mk III (naval)",
                "Swathi (weapon locating)",
            ],
            Country::Netherlands => vec![
                "SMART-L (long range)",
                "APAR (naval AESA)",
                "SOTAS (surveillance)",
                "SQUIRE (ground surveillance)",
                "VARIANT (naval surveillance)",
            ],
            Country::Australia => vec![
                "CEAFAR (naval AESA)",
                "JORN (Jindalee OTH)",
                "CEAMOUNT (fire control)",
                "MESA (Wedgetail AEW&C)",
                "CEAFAR2 (upgrade)",
            ],
            Country::Canada => vec![
                "AN/APG-508 (CF-18 Hornet)",
                "AN/APS-506 (maritime patrol)",
                "RADARSAT (satellite SAR)",
                "Arctic Sentinel (northern surveillance)",
                "AN/APY-9 (participation)",
            ],
            Country::Spain => vec![
                "LANZA (air surveillance)",
                "ARIES (naval fire control)",
                "PAU (air defense)",
                "SPY-1F (F-100 frigate)",
                "P-STAR (transportable)",
            ],
            Country::Turkey => vec![
                "SMART-S Mk2 (naval)",
                "TF-2000 Air Defense Radar",
                "ASELFLIR (fire control)",
                "AESA radar for Bayraktar AKINCI",
                "EIRS (early warning)",
            ],
            Country::Switzerland => vec![
                "TAFLIR (tactical)",
                "Skyguard (air defense)",
                "Super-Fledermaus (fire control)",
                "FLORES (surveillance)",
                "TRS-3D (participation)",
            ],
            Country::Norway => vec![
                "Joint Strike Fighter Radar (participation)",
                "SINDRE (air surveillance)",
                "Sea Eagle (naval)",
                "MARIA (maritime)",
                "ARTHUR (artillery hunting)",
            ],
            Country::Multinational => vec![
                "SAMPSON (UK/France/Italy)",
                "SMART-L (Netherlands/Germany/France)",
                "CAPTOR-E (UK/Germany/Italy/Spain)",
                "PAAMS (France/Italy/UK)",
                "NATO AGS (Alliance Ground Surveillance)",
            ],
            Country::Other(_) => vec![],
        }
    }

    /// Check if this country is a NATO member
    pub fn is_nato_member(&self) -> bool {
        matches!(self,
            Country::USA |
            Country::UK |
            Country::France |
            Country::Germany |
            Country::Italy |
            Country::Netherlands |
            Country::Canada |
            Country::Spain |
            Country::Turkey |
            Country::Norway
        )
    }

    /// Check if this country is a major radar producer
    pub fn is_major_producer(&self) -> bool {
        matches!(self,
            Country::USA |
            Country::Russia |
            Country::China |
            Country::UK |
            Country::France |
            Country::Israel |
            Country::Italy |
            Country::Sweden
        )
    }

    /// Check if this country is part of the European Union
    pub fn is_eu_member(&self) -> bool {
        matches!(self,
            Country::France |
            Country::Germany |
            Country::Italy |
            Country::Netherlands |
            Country::Sweden |
            Country::Spain
        )
    }

    /// Check if this country primarily uses Western radar technology
    pub fn is_western_aligned(&self) -> bool {
        matches!(self,
            Country::USA |
            Country::UK |
            Country::France |
            Country::Germany |
            Country::Italy |
            Country::Japan |
            Country::Sweden |
            Country::SouthKorea |
            Country::Netherlands |
            Country::Australia |
            Country::Canada |
            Country::Spain |
            Country::Turkey |
            Country::Switzerland |
            Country::Norway |
            Country::Israel
        )
    }

    /// Parse a country from a string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "usa" | "united states" | "united states of america" | "us" => Some(Country::USA),
            "russia" | "russian federation" | "ru" => Some(Country::Russia),
            "china" | "prc" | "people's republic of china" | "cn" => Some(Country::China),
            "uk" | "united kingdom" | "great britain" | "gb" => Some(Country::UK),
            "france" | "fr" => Some(Country::France),
            "germany" | "de" => Some(Country::Germany),
            "israel" | "il" => Some(Country::Israel),
            "italy" | "it" => Some(Country::Italy),
            "japan" | "jp" => Some(Country::Japan),
            "sweden" | "se" => Some(Country::Sweden),
            "south korea" | "korea" | "republic of korea" | "kr" => Some(Country::SouthKorea),
            "ukraine" | "ua" => Some(Country::Ukraine),
            "india" | "in" => Some(Country::India),
            "netherlands" | "holland" | "nl" => Some(Country::Netherlands),
            "australia" | "au" => Some(Country::Australia),
            "canada" | "ca" => Some(Country::Canada),
            "spain" | "es" => Some(Country::Spain),
            "turkey" | "türkiye" | "turkiye" | "tr" => Some(Country::Turkey),
            "switzerland" | "swiss" | "ch" => Some(Country::Switzerland),
            "norway" | "no" => Some(Country::Norway),
            "multinational" | "international" | "joint" => Some(Country::Multinational),
            _ => None,
        }
    }
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Country::USA => write!(f, "USA"),
            Country::Russia => write!(f, "Russia"),
            Country::China => write!(f, "China"),
            Country::UK => write!(f, "UK"),
            Country::France => write!(f, "France"),
            Country::Germany => write!(f, "Germany"),
            Country::Israel => write!(f, "Israel"),
            Country::Italy => write!(f, "Italy"),
            Country::Japan => write!(f, "Japan"),
            Country::Sweden => write!(f, "Sweden"),
            Country::SouthKorea => write!(f, "South Korea"),
            Country::Ukraine => write!(f, "Ukraine"),
            Country::India => write!(f, "India"),
            Country::Netherlands => write!(f, "Netherlands"),
            Country::Australia => write!(f, "Australia"),
            Country::Canada => write!(f, "Canada"),
            Country::Spain => write!(f, "Spain"),
            Country::Turkey => write!(f, "Turkey"),
            Country::Switzerland => write!(f, "Switzerland"),
            Country::Norway => write!(f, "Norway"),
            Country::Multinational => write!(f, "Multinational"),
            Country::Other(name) => write!(f, "{}", name),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_country_codes() {
        assert_eq!(Country::USA.alpha2_code(), Some("US"));
        assert_eq!(Country::Russia.alpha3_code(), Some("RUS"));
        assert_eq!(Country::Multinational.alpha2_code(), None);
    }

    #[test]
    fn test_country_full_name() {
        assert_eq!(Country::USA.full_name(), "United States of America");
        assert_eq!(Country::UK.full_name(), "United Kingdom");
        assert_eq!(Country::Other("Brazil".to_string()).full_name(), "Brazil");
    }

    #[test]
    fn test_from_str() {
        assert_eq!(Country::from_str("usa"), Some(Country::USA));
        assert_eq!(Country::from_str("United States"), Some(Country::USA));
        assert_eq!(Country::from_str("Russian Federation"), Some(Country::Russia));
        assert_eq!(Country::from_str("unknown"), None);
    }

    #[test]
    fn test_membership_checks() {
        assert!(Country::USA.is_nato_member());
        assert!(!Country::Russia.is_nato_member());
        
        assert!(Country::USA.is_major_producer());
        assert!(!Country::Canada.is_major_producer());
        
        assert!(Country::France.is_eu_member());
        assert!(!Country::USA.is_eu_member());
        
        assert!(Country::Japan.is_western_aligned());
        assert!(!Country::Russia.is_western_aligned());
    }

    #[test]
    fn test_vendors_and_systems() {
        assert!(!Country::USA.major_vendors().is_empty());
        assert!(!Country::Israel.notable_radar_systems().is_empty());
        assert!(Country::Other("Unknown".to_string()).major_vendors().is_empty());
    }
} 