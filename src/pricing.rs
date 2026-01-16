pub fn vm_hourly_price(size: &str) -> f64 {
    match size {
        "D2s_v5" => 0.131,
        "D4s_v5" => 0.262,
        _ => 0.0,
    }
}

pub fn storage_price_per_gb(kind: &str) -> f64 {
    match kind {
        "ssd" => 0.10,
        "hdd" => 0.04,
        _ => 0.0,
    }
}

pub fn egress_cost(gb: u32) -> f64 {
    if gb <= 100 {
        0.0
    } else {
        (gb - 100) as f64 * 0.087
    }
}