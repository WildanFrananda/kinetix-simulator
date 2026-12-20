#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndonesiaTimezone {
    Wib,
    Wita,
    Wit,
}

impl IndonesiaTimezone {
    pub fn utc_offset_hours(self) -> i32 {
        return match self {
            Self::Wib => 7,
            Self::Wita => 8,
            Self::Wit => 9,
        };
    }

    pub fn code(self) -> &'static str {
        return match self {
            Self::Wib => "WIB",
            Self::Wita => "WITA",
            Self::Wit => "WIT",
        };
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IndonesianCity {
    pub code: &'static str,
    pub city: &'static str,
    pub province: &'static str,
    pub timezone: IndonesiaTimezone,
    pub latitude: f64,
    pub longitude: f64,
    pub population_weight: f64,
    pub congestion_factor: f64,
    pub wet_season_delay_factor: f64,
}

const INDONESIAN_CITIES: [IndonesianCity; 16] = [
    IndonesianCity {
        code: "JKT",
        city: "Jakarta Selatan",
        province: "DKI Jakarta",
        timezone: IndonesiaTimezone::Wib,
        latitude: -6.2615,
        longitude: 106.8106,
        population_weight: 0.22,
        congestion_factor: 1.42,
        wet_season_delay_factor: 1.32,
    },
    IndonesianCity {
        code: "JKP",
        city: "Jakarta Pusat",
        province: "DKI Jakarta",
        timezone: IndonesiaTimezone::Wib,
        latitude: -6.1865,
        longitude: 106.8341,
        population_weight: 0.12,
        congestion_factor: 1.46,
        wet_season_delay_factor: 1.34,
    },
    IndonesianCity {
        code: "TGR",
        city: "Tangerang Selatan",
        province: "Banten",
        timezone: IndonesiaTimezone::Wib,
        latitude: -6.2886,
        longitude: 106.7179,
        population_weight: 0.08,
        congestion_factor: 1.28,
        wet_season_delay_factor: 1.26,
    },
    IndonesianCity {
        code: "BKS",
        city: "Bekasi",
        province: "Jawa Barat",
        timezone: IndonesiaTimezone::Wib,
        latitude: -6.2383,
        longitude: 106.9756,
        population_weight: 0.08,
        congestion_factor: 1.35,
        wet_season_delay_factor: 1.28,
    },
    IndonesianCity {
        code: "BDG",
        city: "Bandung",
        province: "Jawa Barat",
        timezone: IndonesiaTimezone::Wib,
        latitude: -6.9175,
        longitude: 107.6191,
        population_weight: 0.09,
        congestion_factor: 1.26,
        wet_season_delay_factor: 1.30,
    },
    IndonesianCity {
        code: "SMG",
        city: "Semarang",
        province: "Jawa Tengah",
        timezone: IndonesiaTimezone::Wib,
        latitude: -6.9667,
        longitude: 110.4167,
        population_weight: 0.05,
        congestion_factor: 1.14,
        wet_season_delay_factor: 1.25,
    },
    IndonesianCity {
        code: "YGY",
        city: "Yogyakarta",
        province: "DI Yogyakarta",
        timezone: IndonesiaTimezone::Wib,
        latitude: -7.7956,
        longitude: 110.3695,
        population_weight: 0.04,
        congestion_factor: 1.16,
        wet_season_delay_factor: 1.22,
    },
    IndonesianCity {
        code: "SBY",
        city: "Surabaya",
        province: "Jawa Timur",
        timezone: IndonesiaTimezone::Wib,
        latitude: -7.2575,
        longitude: 112.7521,
        population_weight: 0.09,
        congestion_factor: 1.24,
        wet_season_delay_factor: 1.20,
    },
    IndonesianCity {
        code: "MLG",
        city: "Malang",
        province: "Jawa Timur",
        timezone: IndonesiaTimezone::Wib,
        latitude: -7.9666,
        longitude: 112.6326,
        population_weight: 0.03,
        congestion_factor: 1.12,
        wet_season_delay_factor: 1.24,
    },
    IndonesianCity {
        code: "MDN",
        city: "Medan",
        province: "Sumatera Utara",
        timezone: IndonesiaTimezone::Wib,
        latitude: 3.5952,
        longitude: 98.6722,
        population_weight: 0.05,
        congestion_factor: 1.22,
        wet_season_delay_factor: 1.28,
    },
    IndonesianCity {
        code: "PLM",
        city: "Palembang",
        province: "Sumatera Selatan",
        timezone: IndonesiaTimezone::Wib,
        latitude: -2.9761,
        longitude: 104.7754,
        population_weight: 0.03,
        congestion_factor: 1.15,
        wet_season_delay_factor: 1.26,
    },
    IndonesianCity {
        code: "DPS",
        city: "Denpasar",
        province: "Bali",
        timezone: IndonesiaTimezone::Wita,
        latitude: -8.6705,
        longitude: 115.2126,
        population_weight: 0.04,
        congestion_factor: 1.25,
        wet_season_delay_factor: 1.22,
    },
    IndonesianCity {
        code: "MKS",
        city: "Makassar",
        province: "Sulawesi Selatan",
        timezone: IndonesiaTimezone::Wita,
        latitude: -5.1477,
        longitude: 119.4327,
        population_weight: 0.03,
        congestion_factor: 1.18,
        wet_season_delay_factor: 1.25,
    },
    IndonesianCity {
        code: "BPN",
        city: "Balikpapan",
        province: "Kalimantan Timur",
        timezone: IndonesiaTimezone::Wita,
        latitude: -1.2379,
        longitude: 116.8529,
        population_weight: 0.02,
        congestion_factor: 1.10,
        wet_season_delay_factor: 1.27,
    },
    IndonesianCity {
        code: "AMB",
        city: "Ambon",
        province: "Maluku",
        timezone: IndonesiaTimezone::Wit,
        latitude: -3.6954,
        longitude: 128.1814,
        population_weight: 0.015,
        congestion_factor: 1.06,
        wet_season_delay_factor: 1.29,
    },
    IndonesianCity {
        code: "DJJ",
        city: "Jayapura",
        province: "Papua",
        timezone: IndonesiaTimezone::Wit,
        latitude: -2.5916,
        longitude: 140.6690,
        population_weight: 0.015,
        congestion_factor: 1.08,
        wet_season_delay_factor: 1.31,
    },
];

pub fn indonesian_cities() -> &'static [IndonesianCity; 16] {
    return &INDONESIAN_CITIES;
}

pub fn pick_city_by_weight(unit_draw: f64) -> IndonesianCity {
    let clamped = unit_draw.clamp(0.0, 0.9999999);
    let total: f64 = INDONESIAN_CITIES
        .iter()
        .map(|city| city.population_weight)
        .sum();
    let target = clamped * total;
    let mut cumulative = 0.0;
    for city in INDONESIAN_CITIES {
        cumulative += city.population_weight;
        if target <= cumulative {
            return city;
        }
    }
    return INDONESIAN_CITIES[0];
}

pub fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let earth_radius_km = 6371.0;
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();
    let a = (d_lat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    return earth_radius_km * c;
}

pub fn delivery_delay_multiplier(city: IndonesianCity, month: u32, local_hour: u32) -> f64 {
    let is_wet_season = matches!(month, 1 | 2 | 3 | 11 | 12);
    let weather_factor = if is_wet_season {
        city.wet_season_delay_factor
    } else {
        1.0
    };
    let rush_hour_factor = if (7..=9).contains(&local_hour) || (16..=19).contains(&local_hour) {
        city.congestion_factor
    } else if (11..=14).contains(&local_hour) {
        1.0 + (city.congestion_factor - 1.0) * 0.45
    } else {
        1.0
    };
    return weather_factor * rush_hour_factor;
}
