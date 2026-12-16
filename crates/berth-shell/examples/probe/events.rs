//! Default mode: the monitors, then every shell event for 20 seconds.

pub fn run() -> std::io::Result<()> {
    use std::time::{Duration, Instant};

    for monitor in berth_shell::monitors() {
        println!("{monitor:?}");
    }
    let start = Instant::now();
    let _listener = berth_shell::EventListener::spawn(
        move |event| {
            println!("{:>6} ms  {event:?}", start.elapsed().as_millis());
        },
        |_| None,
    )?;
    std::thread::sleep(Duration::from_secs(20));
    Ok(())
}
