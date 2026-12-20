use chrono::{Datelike, NaiveDate, Weekday};

use crate::config::CalendarSection;
use crate::domain::geography::IndonesiaTimezone;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarRegime {
    Normal,
    Weekend,
    Payday,
    TwinDate,
    Harbolnas,
    Ramadan,
    Lebaran,
}

impl CalendarRegime {
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Normal => "normal",
            Self::Weekend => "weekend",
            Self::Payday => "payday",
            Self::TwinDate => "twin_date",
            Self::Harbolnas => "harbolnas",
            Self::Ramadan => "ramadan",
            Self::Lebaran => "lebaran",
        };
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CalendarSignals {
    pub regime: CalendarRegime,
    pub is_payday: bool,
    pub is_twin_date: bool,
    pub is_harbolnas: bool,
    pub is_ramadan: bool,
    pub is_lebaran: bool,
    pub is_weekend: bool,
    pub demand_multiplier: f64,
}

pub fn evaluate_day(date: NaiveDate, cfg: &CalendarSection) -> CalendarSignals {
    let day = date.day();
    let month = date.month();

    let is_payday = if cfg.payday_start_day <= cfg.payday_end_day {
        day >= cfg.payday_start_day && day <= cfg.payday_end_day
    } else {
        day >= cfg.payday_start_day || day <= cfg.payday_end_day
    };

    let is_harbolnas = (month == 11 && day == 11) || (month == 12 && day == 12);
    let is_twin_date = !is_harbolnas && month == day && (2..=10).contains(&month);
    let is_ramadan = date >= cfg.ramadan_start_date && date <= cfg.ramadan_end_date;
    let is_lebaran = date >= cfg.lebaran_start_date && date <= cfg.lebaran_end_date;
    let is_weekend = matches!(date.weekday(), Weekday::Sat | Weekday::Sun);

    let mut multiplier = 1.0;
    if is_weekend {
        multiplier *= cfg.weekend_multiplier;
    }
    if is_payday {
        multiplier *= cfg.payday_multiplier;
    }
    if is_ramadan {
        let elapsed_days = (date - cfg.ramadan_start_date).num_days().max(0) as f64;
        let total_days = (cfg.ramadan_end_date - cfg.ramadan_start_date)
            .num_days()
            .max(1) as f64;
        let progress = (elapsed_days / total_days).clamp(0.0, 1.0);
        let ramadan_ramp = 1.0 + (cfg.ramadan_multiplier - 1.0) * (0.55 + 0.45 * progress);
        multiplier *= ramadan_ramp;
    }
    if is_lebaran {
        multiplier *= cfg.lebaran_drop_multiplier;
    }
    if is_twin_date {
        multiplier *= cfg.twin_date_multiplier;
    }
    if month == 11 && day == 11 {
        multiplier *= cfg.harbolnas_11_11_multiplier;
    } else if month == 12 && day == 12 {
        multiplier *= cfg.harbolnas_12_12_multiplier;
    }

    let regime = if is_harbolnas {
        CalendarRegime::Harbolnas
    } else if is_lebaran {
        CalendarRegime::Lebaran
    } else if is_twin_date {
        CalendarRegime::TwinDate
    } else if is_ramadan {
        CalendarRegime::Ramadan
    } else if is_payday {
        CalendarRegime::Payday
    } else if is_weekend {
        CalendarRegime::Weekend
    } else {
        CalendarRegime::Normal
    };

    return CalendarSignals {
        regime,
        is_payday,
        is_twin_date,
        is_harbolnas,
        is_ramadan,
        is_lebaran,
        is_weekend,
        demand_multiplier: multiplier,
    };
}

pub fn diurnal_hour_weight(local_hour: u32, is_ramadan: bool) -> f64 {
    let base_curve: [f64; 24] = [
        0.35, 0.22, 0.16, 0.14, 0.18, 0.30, 0.52, 0.78, 0.96, 1.12, 1.24, 1.32, 1.48, 1.36, 1.22,
        1.15, 1.18, 1.26, 1.44, 1.72, 1.88, 1.65, 1.12, 0.62,
    ];
    let idx = (local_hour % 24) as usize;
    let base = base_curve[idx];
    if is_ramadan && (3..=5).contains(&local_hour) {
        return base * 2.65;
    }
    if is_ramadan && (17..=19).contains(&local_hour) {
        return base * 1.22;
    }
    return base;
}

pub fn utc_hour_to_local_hour(utc_hour: u32, timezone: IndonesiaTimezone) -> u32 {
    let shifted = (utc_hour as i32 + timezone.utc_offset_hours()).rem_euclid(24);
    return shifted as u32;
}
