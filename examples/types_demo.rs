use fmus_radar::{
    RadarBand, FrequencyRange, RadarType, RadarMode, PlatformType, 
    ApplicationType, Country, Vendor, VendorSpecialization, VendorRepository
};

fn main() {
    println!("FMUS Radar Library - Types Demo");
    println!("{}", "=".repeat(50));

    // RadarBand demonstrations
    println!("\n--- Radar Bands ---");
    let bands = [
        RadarBand::HF, RadarBand::VHF, RadarBand::UHF, 
        RadarBand::L, RadarBand::S, RadarBand::C, 
        RadarBand::X, RadarBand::Ku, RadarBand::Ka
    ];
    
    for band in bands {
        let range = FrequencyRange::from_band(band);
        let application = band.primary_application();
        println!("{}: {:.1}-{:.1} GHz - {}", band, range.min_ghz, range.max_ghz, application);
    }

    // Check if frequency is in a band
    let test_freq = 9.5;
    println!("\nFrequency {:.1} GHz is in band: {:?}", 
        test_freq, 
        RadarBand::from_frequency(test_freq)
    );

    // RadarType demonstrations
    println!("\n--- Radar Types ---");
    let radar_types = [
        RadarType::AESA, 
        RadarType::PESA,
        RadarType::MechanicallyScanned,
        RadarType::OverTheHorizon
    ];
    
    for radar_type in radar_types {
        println!("\n{}", radar_type);
        println!("  Advantages:");
        for advantage in radar_type.advantages() {
            println!("    - {}", advantage);
        }
        println!("  Limitations:");
        for limitation in radar_type.limitations() {
            println!("    - {}", limitation);
        }
        println!("  First operational: {}s (Maturity: {}/5, Cost: {}/5)", 
            radar_type.first_operational_decade(), 
            radar_type.technology_maturity(),
            radar_type.relative_cost()
        );
    }

    // RadarMode demonstrations
    println!("\n--- Radar Modes ---");
    let modes = [
        RadarMode::Search,
        RadarMode::Track,
        RadarMode::TrackWhileScan,
        RadarMode::SyntheticAperture,
        RadarMode::MTI
    ];
    
    for mode in modes {
        println!("\n{}: {}", mode, mode.description());
        println!("  Power level: {:.1}%, Range factor: {:.1}", 
            mode.relative_power() * 100.0,
            mode.range_factor() * 100.0
        );
        if let Some(scan_rate) = mode.typical_scan_rate() {
            println!("  Scan rate: {}", scan_rate);
        }
        println!("  Classifications: {}{}{}{}",
            if mode.is_active() { "Active " } else { "Passive " },
            if mode.is_targeting_mode() { "Targeting " } else { "" },
            if mode.is_surveillance_mode() { "Surveillance " } else { "" },
            if mode.is_imaging_mode() { "Imaging " } else { "" }
        );
    }

    // Platform demonstrations
    println!("\n--- Platform Types ---");
    let platforms = [
        PlatformType::GroundBased,
        PlatformType::Airborne,
        PlatformType::Shipborne,
        PlatformType::Spaceborne,
        PlatformType::DroneMounted
    ];
    
    for platform in platforms {
        println!("\n{}: {}", platform, platform.description());
        println!("  Power: {:?} kW, Weight: {:?} kg, Volume: {:?} m³", 
            platform.typical_power_constraints(),
            platform.typical_weight_constraints(),
            platform.typical_volume_constraints()
        );
        println!("  Altitude: {:?} m", platform.typical_altitude_range());
        println!("  Mobility: {}", platform.mobility_characteristics());
        println!("  Classification: {}{}{}{}",
            if platform.is_mobile() { "Mobile " } else { "Fixed " },
            if platform.is_aerial() { "Aerial " } else { "" },
            if platform.is_naval() { "Naval " } else { "" },
            if platform.is_ground_based() { "Ground " } else { "" }
        );
    }

    // Application types
    println!("\n--- Application Types ---");
    let applications = [
        ApplicationType::AirDefense,
        ApplicationType::MaritimeSurveillance,
        ApplicationType::WeatherObservation,
        ApplicationType::AirTrafficControl
    ];
    
    for app in applications {
        println!("\n{}: {}", app, app.description());
        let (min_range, max_range) = app.typical_range_requirements();
        let (min_acc, max_acc) = app.typical_accuracy_requirements();
        println!("  Range req: {}-{} km, Accuracy: {}-{} m", 
            min_range, max_range, min_acc, max_acc);
        println!("  Typical bands: {:?}", app.typical_frequency_bands());
        println!("  Classification: {}{}{}",
            if app.is_military() { "Military " } else { "" },
            if app.is_civilian() { "Civilian " } else { "" },
            if app.is_dual_use() { "Dual-use " } else { "" }
        );
    }

    // Country demonstrations
    println!("\n--- Countries ---");
    let countries = [
        Country::USA,
        Country::Russia,
        Country::China,
        Country::UK,
        Country::France,
        Country::Israel
    ];
    
    for country in countries {
        println!("\n{} ({})", country.full_name(), country);
        if let Some(code) = country.alpha2_code() {
            println!("  Alpha-2 code: {}", code);
        }
        println!("  Major vendors:");
        for vendor in country.major_vendors().iter().take(3) {
            println!("    - {}", vendor);
        }
        println!("  Notable systems:");
        for system in country.notable_radar_systems().iter().take(2) {
            println!("    - {}", system);
        }
        println!("  Classifications: {}{}{}",
            if country.is_nato_member() { "NATO " } else { "" },
            if country.is_eu_member() { "EU " } else { "" },
            if country.is_major_producer() { "Major-Producer " } else { "" }
        );
    }

    // Vendor demonstrations
    println!("\n--- Vendors ---");
    let vendors = [
        Vendor::northrop_grumman(),
        Vendor::raytheon(),
        Vendor::thales(),
        Vendor::almaz_antey(),
        Vendor::iai_elta()
    ];
    
    for vendor in vendors {
        println!("\n{}", vendor);
        if let Some(year) = vendor.year_established {
            println!("  Established: {} ({} years old)", 
                year, 
                vendor.age().unwrap_or(0)
            );
        }
        println!("  Country: {}", vendor.country.full_name());
        println!("  Specializations:");
        for spec in &vendor.specializations {
            println!("    - {}", spec);
        }
        println!("  Classifications: {}{}",
            if vendor.is_from_nato_country() { "NATO " } else { "" },
            if vendor.is_military_focused() { "Military " } else { "Civilian " }
        );
    }

    // VendorRepository demonstrations
    println!("\n--- Vendor Repository ---");
    let repo = VendorRepository::new();
    
    println!("\nFinding US vendors:");
    for vendor in repo.find_by_country(&Country::USA) {
        println!("  - {}", vendor.name);
    }
    
    println!("\nFinding naval radar specialists:");
    for vendor in repo.find_by_specialization(VendorSpecialization::NavalRadar) {
        println!("  - {}", vendor.name);
    }
    
    println!("\nFinding vendors by name search 'th':");
    for vendor in repo.find_by_name("th") {
        println!("  - {}", vendor.name);
    }
    
    println!("\nTotal vendors in repository: {}", repo.all().len());
} 