fn main() {
    match probe_app::plan(&probe_app::demo_packet()) {
        Ok(result) => println!(
            "{}",
            serde_json::to_string_pretty(&result).expect("serialize plan")
        ),
        Err(error) => {
            eprintln!("FlightMint failed: {error}");
            std::process::exit(2)
        }
    }
}
