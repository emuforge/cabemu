//! Runs a netlist by itself: `circuit FILE SECONDS OUT.wav GAIN [TIME:INPUT=VALUE]...`, for working on
//! the circuits without their games. `NET?` in place of a change prints that net at each tenth.

use std::time::Instant;

use cab_vector::circuit::{Circuit, RATE};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, seconds, out, gain, changes @ ..] = &args[..] else {
        eprintln!("circuit FILE SECONDS OUT.wav GAIN [TIME:INPUT=VALUE]...");
        return;
    };
    let mut text = std::fs::read_to_string(file).expect("the netlist");
    let watched: Vec<&str> = changes.iter().filter_map(|c| c.strip_suffix('?')).collect();
    for w in &watched {
        text += &format!("\nprobe {w}");
    }
    let mut circuit = Circuit::new(&text, RATE, &[]).expect("a circuit");
    let seconds: f64 = seconds.parse().expect("seconds");
    let gain: f64 = gain.parse().expect("a gain");
    let mut due: Vec<(u64, String, f64)> = changes
        .iter()
        .filter_map(|c| {
            let (time, rest) = c.split_once(':')?;
            let (name, value) = rest.split_once('=')?;
            let at = (time.parse::<f64>().ok()? * f64::from(RATE)) as u64;
            Some((at, name.to_string(), value.parse().ok()?))
        })
        .collect();
    due.sort_by_key(|d| d.0);
    let total = (seconds * f64::from(RATE)) as u64;
    let mut samples = Vec::new();
    let start = Instant::now();
    for i in 0..total {
        while due.first().is_some_and(|d| d.0 <= i) {
            let (_, name, value) = due.remove(0);
            if let Some(n) = circuit.input(&name) {
                circuit.set(n, value > 0.5);
            } else if let Some(n) = circuit.voltage(&name) {
                circuit.set_volts(n, value);
            } else {
                eprintln!("no input {name}");
            }
        }
        samples.push(circuit.step() * gain);
        if !watched.is_empty() && i % 4800 == 0 {
            let v: Vec<String> = watched
                .iter()
                .map(|w| format!("{w}={:.3}", circuit.look(w).unwrap_or(f64::NAN)))
                .collect();
            eprintln!("{:.1} {}", i as f64 / f64::from(RATE), v.join(" "));
        }
    }
    let took = start.elapsed().as_secs_f64();
    for (n, tenth) in samples.chunks(RATE as usize / 4).enumerate() {
        let mean = tenth.iter().sum::<f64>() / tenth.len() as f64;
        let rms =
            (tenth.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / tenth.len() as f64).sqrt();
        println!("{:5.2} mean {mean:8.4} rms {rms:8.5}", n as f64 * 0.25);
    }
    println!("{:.3} us a sample", took * 1e6 / total as f64);
    let data: Vec<u8> = samples
        .iter()
        .flat_map(|v| ((v * 32767.0).clamp(-32768.0, 32767.0) as i16).to_le_bytes())
        .collect();
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + data.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(1u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((data.len() as u32).to_le_bytes());
    wav.extend(data);
    std::fs::write(out, wav).expect("the sound");
}
