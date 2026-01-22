use chrono::{Local, Timelike, Utc};
use std::{io::Write, time::Duration};

fn clamp01(x: f64) -> f64 {
    x.max(0.0).min(1.0)
}
fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn brightness_from_sun_altitude_deg(alt_deg: f64, min_b: u8, max_b: u8) -> u8 {
    // Tune these if you want:
    // -6° ~ civil twilight; 30° ~ "bright enough daylight"
    let night = -6.0;
    let day = 30.0;

    let t = clamp01((alt_deg - night) / (day - night));
    let t = smoothstep(t);

    let b = (min_b as f64) + t * ((max_b - min_b) as f64);
    b.round().clamp(min_b as f64, max_b as f64) as u8
}

fn sleep_until_next_minute() {
    let now = Local::now();
    let secs_to_next = 60 - now.second();
    let dur = Duration::from_secs(secs_to_next as u64)
        .saturating_sub(Duration::from_nanos(now.nanosecond() as u64));
    std::thread::sleep(dur);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // --- config ---
    const PORT: &str = "/dev/cu.usbmodem101";
    const BAUD: u32 = 115_200;

    const LAT: f64 = 34.0522;     // Los Angeles
    const LON: f64 = -118.2437;

    const MIN_B: u8 = 1;          // darkest
    const MAX_B: u8 = 12;         // brightest (0..15 allowed)

    let mut port = serialport::new(PORT, BAUD)
        .timeout(Duration::from_secs(1))
        .open()?;

    // opening often resets the Arduino
    std::thread::sleep(Duration::from_secs(2));

    loop {
        let now_local = Local::now();

        // --- send time (#MMSS) ---
        let time_cmd = format!("#{:02}{:02}", now_local.hour12().1, now_local.minute());
        port.write_all(time_cmd.as_bytes())?;
        port.flush()?;

        // --- compute sun altitude & send brightness (@n\n) ---
        let now_ms = Utc::now().timestamp_millis(); // unix ms
        let pos = sun::pos(now_ms as i64, LAT, LON); // altitude is radians  [oai_citation:1‡Docs.rs](https://docs.rs/sun)
        let alt_deg = pos.altitude.to_degrees();

        let b = brightness_from_sun_altitude_deg(alt_deg, MIN_B, MAX_B);
        let bright_cmd = format!("@{}\n", b);
        port.write_all(bright_cmd.as_bytes())?;
        port.flush()?;

        println!("Sent {time_cmd} + {bright_cmd} (sun alt {alt_deg:.1}°)");

        sleep_until_next_minute();
    }
}