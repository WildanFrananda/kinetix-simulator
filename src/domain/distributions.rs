use rand::Rng;
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, Exp, Gamma, LogNormal, Normal};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionState {
    Visit,
    Browse,
    Search,
    ViewProduct,
    AddToCart,
    Checkout,
    Paid,
    Abandoned,
}

impl SessionState {
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Visit => "visit",
            Self::Browse => "browse",
            Self::Search => "search",
            Self::ViewProduct => "view_product",
            Self::AddToCart => "add_to_cart",
            Self::Checkout => "checkout",
            Self::Paid => "paid",
            Self::Abandoned => "abandoned",
        };
    }
}

#[derive(Debug, Clone)]
pub struct SessionTrace {
    pub states: Vec<SessionState>,
    pub converted: bool,
    pub duration_seconds: u32,
}

pub fn sample_nhpp_day_minutes(
    rng: &mut ChaCha8Rng,
    daily_expected_total: f64,
    hourly_weights: &[f64; 24],
) -> Vec<u32> {
    let weight_sum: f64 = hourly_weights.iter().sum();
    if weight_sum <= 0.0 || daily_expected_total <= 0.0 {
        return Vec::new();
    }
    let lambda_per_hour: [f64; 24] = std::array::from_fn(|hour| {
        return daily_expected_total * (hourly_weights[hour] / weight_sum);
    });
    let max_lambda = lambda_per_hour
        .iter()
        .copied()
        .fold(0.0_f64, |acc, val| return acc.max(val));
    if max_lambda <= 0.0 {
        return Vec::new();
    }

    let exp_dist = match Exp::new(max_lambda) {
        Ok(dist) => dist,
        Err(_) => return Vec::new(),
    };

    let mut t_hours = 0.0;
    let mut minutes: Vec<u32> = Vec::new();
    while t_hours < 24.0 {
        let delta = exp_dist.sample(rng);
        t_hours += delta;
        if t_hours >= 24.0 {
            break;
        }
        let hour_idx = (t_hours.floor() as usize).min(23);
        let acceptance = (lambda_per_hour[hour_idx] / max_lambda).clamp(0.0, 1.0);
        if rng.gen::<f64>() <= acceptance {
            let minute = ((t_hours * 60.0).floor() as u32).min(1439);
            minutes.push(minute);
        }
    }
    return minutes;
}

pub fn sample_hawkes_burst_offsets_minutes(
    rng: &mut ChaCha8Rng,
    base_rate_per_hour: f64,
    branching_ratio: f64,
    decay_per_hour: f64,
    horizon_hours: f64,
) -> Vec<u32> {
    if base_rate_per_hour <= 0.0 || horizon_hours <= 0.0 {
        return Vec::new();
    }
    let alpha = branching_ratio * decay_per_hour;
    let mut t = 0.0;
    let mut intensity_excess = 0.0;
    let mut offsets: Vec<u32> = Vec::new();

    while t < horizon_hours && offsets.len() < 400 {
        let upper_bound = (base_rate_per_hour + intensity_excess).max(1e-6);
        let exp_dist = match Exp::new(upper_bound) {
            Ok(dist) => dist,
            Err(_) => break,
        };
        let dt = exp_dist.sample(rng);
        t += dt;
        if t >= horizon_hours {
            break;
        }
        intensity_excess *= (-decay_per_hour * dt).exp();
        let current_intensity = base_rate_per_hour + intensity_excess;
        if rng.gen::<f64>() <= (current_intensity / upper_bound).clamp(0.0, 1.0) {
            offsets.push(((t * 60.0).floor() as u32).min((horizon_hours * 60.0) as u32));
            intensity_excess += alpha;
        }
    }
    return offsets;
}

pub fn build_zipf_cdf(count: usize, exponent: f64) -> Vec<f64> {
    if count == 0 {
        return Vec::new();
    }
    let mut weights: Vec<f64> = Vec::with_capacity(count);
    let mut total = 0.0;
    for rank in 1..=count {
        let w = 1.0 / (rank as f64).powf(exponent);
        total += w;
        weights.push(w);
    }
    let mut cdf: Vec<f64> = Vec::with_capacity(count);
    let mut cumulative = 0.0;
    for w in weights {
        cumulative += w / total;
        cdf.push(cumulative);
    }
    if let Some(last) = cdf.last_mut() {
        *last = 1.0;
    }
    return cdf;
}

pub fn sample_from_cdf(rng: &mut ChaCha8Rng, cdf: &[f64]) -> usize {
    if cdf.is_empty() {
        return 0;
    }
    let u = rng.gen::<f64>();
    let idx = cdf.partition_point(|val| return *val < u);
    return idx.min(cdf.len() - 1);
}

pub fn sample_dirichlet(rng: &mut ChaCha8Rng, k: usize, alpha: f64) -> Vec<f64> {
    if k == 0 {
        return Vec::new();
    }
    let gamma = match Gamma::new(alpha.max(0.05), 1.0) {
        Ok(dist) => dist,
        Err(_) => return vec![1.0 / (k as f64); k],
    };
    let mut draws: Vec<f64> = Vec::with_capacity(k);
    let mut sum = 0.0;
    for _ in 0..k {
        let val = gamma.sample(rng).max(1e-9);
        sum += val;
        draws.push(val);
    }
    return draws.into_iter().map(|val| return val / sum).collect();
}

pub fn sample_lognormal_basket_idr(rng: &mut ChaCha8Rng, mu: f64, sigma: f64) -> i64 {
    let dist = match LogNormal::new(mu, sigma.max(0.05)) {
        Ok(d) => d,
        Err(_) => return 150_000,
    };
    let raw = dist.sample(rng).clamp(15_000.0, 25_000_000.0);
    let rounded = ((raw / 500.0).round() as i64) * 500;
    return rounded.max(15_000);
}

pub fn logit_purchase_probability(
    base_prob: f64,
    price_ratio: f64,
    price_elasticity_beta: f64,
    is_flash_sale: bool,
    persona_affinity: f64,
) -> f64 {
    let clipped = base_prob.clamp(0.01, 0.95);
    let base_logit = (clipped / (1.0 - clipped)).ln();
    let promo_boost = if is_flash_sale { 0.72 } else { 0.0 };
    let affinity_term = (persona_affinity.clamp(0.02, 1.0) * 12.0).ln() * 0.45;
    let linear =
        base_logit + price_elasticity_beta * (price_ratio - 1.0) + promo_boost + affinity_term;
    let prob = 1.0 / (1.0 + (-linear).exp());
    return prob.clamp(0.01, 0.96);
}

pub fn sample_markov_session(
    rng: &mut ChaCha8Rng,
    conversion_boost: f64,
    force_convert: bool,
) -> SessionTrace {
    let mut states = vec![SessionState::Visit];
    let mut current = SessionState::Visit;
    let mut steps = 0_u32;

    while steps < 18 {
        steps += 1;
        let u = rng.gen::<f64>();
        let next = match current {
            SessionState::Visit => {
                if u < 0.48 {
                    SessionState::Browse
                } else if u < 0.88 {
                    SessionState::Search
                } else {
                    SessionState::Abandoned
                }
            }
            SessionState::Browse => {
                if u < 0.56 {
                    SessionState::ViewProduct
                } else if u < 0.76 {
                    SessionState::Search
                } else {
                    SessionState::Abandoned
                }
            }
            SessionState::Search => {
                if u < 0.68 {
                    SessionState::ViewProduct
                } else if u < 0.82 {
                    SessionState::Browse
                } else {
                    SessionState::Abandoned
                }
            }
            SessionState::ViewProduct => {
                let add_threshold = (0.34 + conversion_boost * 0.28).clamp(0.15, 0.85);
                if force_convert || u < add_threshold {
                    SessionState::AddToCart
                } else if u < 0.76 {
                    SessionState::Browse
                } else {
                    SessionState::Abandoned
                }
            }
            SessionState::AddToCart => {
                let checkout_threshold = (0.58 + conversion_boost * 0.25).clamp(0.25, 0.92);
                if force_convert || u < checkout_threshold {
                    SessionState::Checkout
                } else if u < 0.82 {
                    SessionState::ViewProduct
                } else {
                    SessionState::Abandoned
                }
            }
            SessionState::Checkout => {
                let pay_threshold = (0.74 + conversion_boost * 0.18).clamp(0.35, 0.96);
                if force_convert || u < pay_threshold {
                    SessionState::Paid
                } else {
                    SessionState::Abandoned
                }
            }
            SessionState::Paid | SessionState::Abandoned => break,
        };
        states.push(next);
        current = next;
        if matches!(current, SessionState::Paid | SessionState::Abandoned) {
            break;
        }
    }

    if force_convert && current != SessionState::Paid {
        states.push(SessionState::AddToCart);
        states.push(SessionState::Checkout);
        states.push(SessionState::Paid);
        current = SessionState::Paid;
    }

    let duration_seconds = (steps * rng.gen_range(18..=72)).max(12);
    return SessionTrace {
        states,
        converted: current == SessionState::Paid,
        duration_seconds,
    };
}

pub fn sample_courier_gps_point(
    rng: &mut ChaCha8Rng,
    origin_lat: f64,
    origin_lon: f64,
    dest_lat: f64,
    dest_lon: f64,
    progress: f64,
    noise_meters: f64,
) -> (f64, f64) {
    let p = progress.clamp(0.0, 1.0);
    let mean_lat = origin_lat + (dest_lat - origin_lat) * p;
    let mean_lon = origin_lon + (dest_lon - origin_lon) * p;
    let deg_lat_sigma = noise_meters / 111_320.0;
    let cos_lat = mean_lat.to_radians().cos().abs().max(0.2);
    let deg_lon_sigma = noise_meters / (111_320.0 * cos_lat);
    let lat_noise = Normal::new(0.0, deg_lat_sigma)
        .map(|dist| return dist.sample(rng))
        .unwrap_or(0.0);
    let lon_noise = Normal::new(0.0, deg_lon_sigma)
        .map(|dist| return dist.sample(rng))
        .unwrap_or(0.0);
    return (mean_lat + lat_noise, mean_lon + lon_noise);
}

pub fn sample_ordinal_logit_rating(
    rng: &mut ChaCha8Rng,
    base_intercept: f64,
    delay_penalty: f64,
    delay_hours: f64,
    discount_ratio: f64,
) -> u8 {
    let eta = base_intercept - delay_penalty * (delay_hours / 12.0) + 0.65 * discount_ratio;
    let cutpoints: [f64; 4] = [-1.45, -0.45, 0.55, 1.55];
    let cdf: [f64; 4] = std::array::from_fn(|idx| {
        return 1.0 / (1.0 + (-(cutpoints[idx] - eta)).exp());
    });
    let u = rng.gen::<f64>();
    if u < cdf[0] {
        return 1;
    }
    if u < cdf[1] {
        return 2;
    }
    if u < cdf[2] {
        return 3;
    }
    if u < cdf[3] {
        return 4;
    }
    return 5;
}
