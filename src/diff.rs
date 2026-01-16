use crate::model::Infrastructure;

pub fn print_report(
    current: &Infrastructure,
    desired: &Infrastructure,
    current_cost: f64,
    desired_cost: f64,
) {
    println!("=== Cloud Cost Impact Report ===\n");

    println!("[CURRENT]");
    println!("Total: ${:.2}\n", current_cost);

    println!("[PROPOSED]");
    println!("Total: ${:.2}\n", desired_cost);

    println!("[DELTA]");
    println!("{:+.2} / month\n", desired_cost - current_cost);

    println!("===============================");
}