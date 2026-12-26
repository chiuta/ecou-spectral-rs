use ecou_spectral_rs::{update, NoiseGate, SpectralPlugin};
use std::process::ExitCode;

fn main() -> ExitCode {
    let command = std::env::args_os().nth(1);
    if matches!(
        command.as_ref().and_then(|c| c.to_str()),
        Some("check-update" | "update")
    ) {
        return check_update();
    }
    // TODO (good first issue): load a WAV file, compute the STFT, apply plugins.
    let mut frames = vec![vec![0.1_f32, 0.9, 0.2]];
    NoiseGate { threshold: 0.5 }.process(&mut frames);
    println!("{:?}", frames);
    ExitCode::SUCCESS
}

/// The only thing here that uses the network, and only because it was asked for.
fn check_update() -> ExitCode {
    println!("{}", update::NOTICE);
    match update::check(env!("CARGO_PKG_VERSION"), update::curl) {
        Ok(outcome) => {
            println!("{outcome}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
