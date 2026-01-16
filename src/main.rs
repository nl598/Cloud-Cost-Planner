use clap::Parser;
use std::fs;

mod model;
mod pricing;
mod cost;
mod diff;

use model::Infrastructure;

#[derive(Parser)]
struct Args {
    // Path to the current infrastructure JSON file
    current: String,
    // Path to the desired infrastructure JSON file
    desired: String,
}

fn main() {
    let args = Args::parse();

    let current_data = fs::read_to_string(&args.current)
        .expect("Failed to read current infrastructure file");
    let desired_data = fs::read_to_string(&args.desired)
        .expect("Failed to read desired infrastructure file");

    let current: Infrastructure = 
        serde_json::from_str(&current_data).expect("Failed to parse current infrastructure JSON");
    let desired: Infrastructure = 
        serde_json::from_str(&desired_data).expect("Failed to parse desired infrastructure JSON");

    let current_cost = cost::estimate_total(&current);
    let desired_cost = cost::estimate_total(&desired);

    diff::print_report(&current, &desired, current_cost, desired_cost);
}