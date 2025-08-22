use serde::{Deserialize, Serialize};
use std::fmt;

/// Radar frequency bands used in various radar systems
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RadarBand {
    /// HF (High Frequency): 0.003 - 0.03 GHz
    /// Used for over-the-horizon and early warning radars
    HF,
    
    /// VHF (Very High Frequency): 0.03 - 0.3 GHz
    /// Long-range surveillance and counter-stealth radars
    VHF,
    
    /// UHF (Ultra High Frequency): 0.3 - 1.0 GHz
    /// Long-range surveillance and early warning
    UHF,
    
    /// L-band: 1.0 - 2.0 GHz
    /// Long-range air traffic control and surveillance
    L,
    
    /// S-band: 2.0 - 4.0 GHz
    /// Medium-range surveillance, weather radar, and ship radar
    S,
    
    /// C-band: 4.0 - 8.0 GHz
    /// Long-range tracking, weather radar
    C,
    
    /// X-band: 8.0 - 12.0 GHz
    /// Fire control, missile guidance, marine radar, airborne intercept
    X,
    
    /// Ku-band: 12.0 - 18.0 GHz
    /// High-resolution mapping, satellite altimetry
    Ku,
    
    /// K-band: 18.0 - 27.0 GHz
    /// Cloud detection, police speed measuring equipment
    K,
    
    /// Ka-band: 27.0 - 40.0 GHz
    /// Very high resolution mapping, airport surveillance
    Ka,
    
    /// V-band: 40.0 - 75.0 GHz
    /// Millimeter wave radar, experimental systems
    V,
    
    /// W-band: 75.0 - 110.0 GHz
    /// Millimeter wave radar, very high resolution
    W,
    
    /// Custom frequency range with specific min and max values in GHz
    Custom(f32, f32),
}

impl RadarBand {
    /// Get the minimum frequency of the band in GHz
    pub fn min_frequency_ghz(&self) -> f32 {
        match self {
            RadarBand::HF => 0.003,
            RadarBand::VHF => 0.03,
            RadarBand::UHF => 0.3,
            RadarBand::L => 1.0,
            RadarBand::S => 2.0,
            RadarBand::C => 4.0,
            RadarBand::X => 8.0,
            RadarBand::Ku => 12.0,
            RadarBand::K => 18.0,
            RadarBand::Ka => 27.0,
            RadarBand::V => 40.0,
            RadarBand::W => 75.0,
            RadarBand::Custom(min, _) => *min,
        }
    }

    /// Get the maximum frequency of the band in GHz
    pub fn max_frequency_ghz(&self) -> f32 {
        match self {
            RadarBand::HF => 0.03,
            RadarBand::VHF => 0.3,
            RadarBand::UHF => 1.0,
            RadarBand::L => 2.0,
            RadarBand::S => 4.0,
            RadarBand::C => 8.0,
            RadarBand::X => 12.0,
            RadarBand::Ku => 18.0,
            RadarBand::K => 27.0,
            RadarBand::Ka => 40.0,
            RadarBand::V => 75.0,
            RadarBand::W => 110.0,
            RadarBand::Custom(_, max) => *max,
        }
    }

    /// Get the center frequency of the band in GHz
    pub fn center_frequency_ghz(&self) -> f32 {
        (self.min_frequency_ghz() + self.max_frequency_ghz()) / 2.0
    }

    /// Get the bandwidth of the band in GHz
    pub fn bandwidth_ghz(&self) -> f32 {
        self.max_frequency_ghz() - self.min_frequency_ghz()
    }

    /// Create a RadarBand from a frequency in GHz
    pub fn from_frequency(freq_ghz: f32) -> Self {
        match freq_ghz {
            f if f >= 0.003 && f < 0.03 => RadarBand::HF,
            f if f >= 0.03 && f < 0.3 => RadarBand::VHF,
            f if f >= 0.3 && f < 1.0 => RadarBand::UHF,
            f if f >= 1.0 && f < 2.0 => RadarBand::L,
            f if f >= 2.0 && f < 4.0 => RadarBand::S,
            f if f >= 4.0 && f < 8.0 => RadarBand::C,
            f if f >= 8.0 && f < 12.0 => RadarBand::X,
            f if f >= 12.0 && f < 18.0 => RadarBand::Ku,
            f if f >= 18.0 && f < 27.0 => RadarBand::K,
            f if f >= 27.0 && f < 40.0 => RadarBand::Ka,
            f if f >= 40.0 && f < 75.0 => RadarBand::V,
            f if f >= 75.0 && f <= 110.0 => RadarBand::W,
            f => RadarBand::Custom(f, f),
        }
    }

    /// Check if a specific frequency is within this band
    pub fn contains_frequency(&self, freq_ghz: f32) -> bool {
        freq_ghz >= self.min_frequency_ghz() && freq_ghz <= self.max_frequency_ghz()
    }

    /// Get the primary application of this radar band
    pub fn primary_application(&self) -> &'static str {
        match self {
            RadarBand::HF => "Over-the-horizon surveillance",
            RadarBand::VHF => "Long-range surveillance, counter-stealth",
            RadarBand::UHF => "Ballistic missile detection, early warning",
            RadarBand::L => "Long-range surveillance, air traffic control",
            RadarBand::S => "Medium-range surveillance, weather detection",
            RadarBand::C => "Weather radar, medium-range tracking",
            RadarBand::X => "Fire control, missile guidance, marine radar",
            RadarBand::Ku => "High-resolution mapping, police radar",
            RadarBand::K => "Cloud detection, short-range tracking",
            RadarBand::Ka => "Airport surveillance, very high resolution mapping",
            RadarBand::V => "Millimeter wave radar, experimental systems",
            RadarBand::W => "High-resolution imaging, cloud radar",
            RadarBand::Custom(_, _) => "Custom application",
        }
    }

    /// Get the wavelength range in centimeters
    pub fn wavelength_cm(&self) -> (f32, f32) {
        // Convert frequency to wavelength using λ = c/f where c is speed of light
        // Speed of light is approximately 30 cm per nanosecond
        let min_wavelength = 30.0 / self.max_frequency_ghz();
        let max_wavelength = 30.0 / self.min_frequency_ghz();
        (min_wavelength, max_wavelength)
    }
}

impl fmt::Display for RadarBand {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RadarBand::HF => write!(f, "HF"),
            RadarBand::VHF => write!(f, "VHF"),
            RadarBand::UHF => write!(f, "UHF"),
            RadarBand::L => write!(f, "L"),
            RadarBand::S => write!(f, "S"),
            RadarBand::C => write!(f, "C"),
            RadarBand::X => write!(f, "X"),
            RadarBand::Ku => write!(f, "Ku"),
            RadarBand::K => write!(f, "K"),
            RadarBand::Ka => write!(f, "Ka"),
            RadarBand::V => write!(f, "V"),
            RadarBand::W => write!(f, "W"),
            RadarBand::Custom(min, max) => write!(f, "Custom({:.3}-{:.3} GHz)", min, max),
        }
    }
}

/// Frequency range for a radar system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyRange {
    /// Minimum frequency in GHz
    pub min_ghz: f32,
    /// Maximum frequency in GHz
    pub max_ghz: f32,
}

impl FrequencyRange {
    /// Create a new frequency range
    pub fn new(min_ghz: f32, max_ghz: f32) -> Self {
        Self { min_ghz, max_ghz }
    }

    /// Create a frequency range from a radar band
    pub fn from_band(band: RadarBand) -> Self {
        Self {
            min_ghz: band.min_frequency_ghz(),
            max_ghz: band.max_frequency_ghz(),
        }
    }

    /// Get the center frequency in GHz
    pub fn center(&self) -> f32 {
        (self.min_ghz + self.max_ghz) / 2.0
    }

    /// Get the bandwidth in GHz
    pub fn bandwidth(&self) -> f32 {
        self.max_ghz - self.min_ghz
    }

    /// Check if a specific frequency is within this range
    pub fn contains(&self, freq_ghz: f32) -> bool {
        freq_ghz >= self.min_ghz && freq_ghz <= self.max_ghz
    }

    /// Check if this frequency range overlaps with another
    pub fn overlaps_with(&self, other: &FrequencyRange) -> bool {
        self.min_ghz <= other.max_ghz && self.max_ghz >= other.min_ghz
    }

    /// Get the radar band that best fits this frequency range
    pub fn best_fit_band(&self) -> RadarBand {
        let center = self.center();
        RadarBand::from_frequency(center)
    }
}

impl fmt::Display for FrequencyRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.3}-{:.3} GHz", self.min_ghz, self.max_ghz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_band_frequency_ranges() {
        assert_eq!(RadarBand::X.min_frequency_ghz(), 8.0);
        assert_eq!(RadarBand::X.max_frequency_ghz(), 12.0);
        assert_eq!(RadarBand::X.center_frequency_ghz(), 10.0);
    }

    #[test]
    fn test_from_frequency() {
        assert_eq!(RadarBand::from_frequency(9.0), RadarBand::X);
        assert_eq!(RadarBand::from_frequency(0.01), RadarBand::HF);
        assert_eq!(RadarBand::from_frequency(2.5), RadarBand::S);
    }

    #[test]
    fn test_contains_frequency() {
        assert!(RadarBand::X.contains_frequency(10.0));
        assert!(!RadarBand::X.contains_frequency(15.0));
    }

    #[test]
    fn test_frequency_range() {
        let range = FrequencyRange::new(8.5, 10.5);
        assert_eq!(range.center(), 9.5);
        assert_eq!(range.bandwidth(), 2.0);
        assert!(range.contains(9.0));
        assert!(!range.contains(11.0));
    }

    #[test]
    fn test_frequency_range_from_band() {
        let range = FrequencyRange::from_band(RadarBand::X);
        assert_eq!(range.min_ghz, 8.0);
        assert_eq!(range.max_ghz, 12.0);
    }

    #[test]
    fn test_best_fit_band() {
        let range = FrequencyRange::new(8.5, 11.5);
        assert_eq!(range.best_fit_band(), RadarBand::X);
    }
} 