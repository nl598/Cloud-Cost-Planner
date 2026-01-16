use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Infrastructure {
    pub vms: Vec<Vm>,
    pub storage: Vec<Storage>,
    pub egress: NetworkEgress,
}

#[derive(Debug, Deserialize)]
pub struct Vm {
    pub name: String,
    pub size: String,
    pub hours_per_month: u32,
}

#[derive(Debug, Deserialize)]
pub struct Storage {
    pub name: String,
    pub kind: String,
    pub size_gb: u32,
}

#[derive(Debug, Deserialize)]
pub struct NetworkEgress {
    pub gb_per_month: u32,
}