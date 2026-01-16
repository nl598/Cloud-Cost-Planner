use crate::{model::Infrastructure, pricing};

pub fn estimate_total(infra: &Infrastructure) -> f64 {
    let compute: f64 = infra
        .vms
        .iter()
        .map(|vm| pricing::vm_hourly_price(&vm.size) * vm.hours_per_month as f64)
        .sum();

    let storage: f64 = infra
        .storage
        .iter()
        .map(|s| pricing::storage_price_per_gb(&s.kind) * s.size_gb as f64)
        .sum();

    let network = pricing::egress_cost(infra.egress.gb_per_month);

    compute + storage + network
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Infrastructure, Vm, Storage, NetworkEgress};

    #[test]
    fn estimate_basic_infrastructure_cost() {
        let infra = Infrastructure {
            vms: vec![
                Vm {
                    name: "test-vm".into(),
                    size: "D2s_v5".into(),
                    hours_per_month: 730,
                },
            ],
            storage: vec![
                Storage {
                    name: "disk".into(),
                    kind: "ssd".into(),
                    size_gb: 100,
                },
            ],
            egress: NetworkEgress {
                gb_per_month: 200,
            },
        };

        let cost = estimate_total(&infra);
        assert!(cost > 0.0);
    }
}