use ::networking::{Config, Networking};

fn main() -> anyhow::Result<()> {
    let config = Config::default();
    let component = Networking::new(config);
    let _ = &component;
    println!("SigmaOS-networking operational");
    Ok(())
}
