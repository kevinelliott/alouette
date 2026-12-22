//! The nostalgia sounds: a dial-up modem connecting and a new-mail chime.
//!
//! Alouette ships no recordings. Each sound is synthesized into a small WAV file the first
//! time it is needed and handed to the system's own player; with no player the terminal
//! bell rings instead. Sounds are off unless `nostalgia.sounds` is on. On a shared server
//! only the bell is used, since it rings on the person's own terminal and not the server's.

use std::f32::consts::TAU;
use std::path::{Path, PathBuf};

use alouette_core::event::Sound;

const RATE: u32 = 8000;

/// Play `sound` with `player` (empty finds one). False means nothing could play it, and
/// the caller should ring the terminal bell.
pub fn play(sound: Sound, player: &str) -> bool {
    if alouette_core::shared::restricted() {
        return false;
    }
    let Ok(path) = write_wav(sound) else { return false };
    let cmd = if player.trim().is_empty() { find_player() } else { Some(split(player)) };
    let Some((prog, mut args)) = cmd else { return false };
    if prog == "powershell" {
        // PowerShell takes one script, with the path quoted inside it.
        let p = path.display().to_string().replace('\'', "''");
        args.push(format!("(New-Object Media.SoundPlayer '{p}').PlaySync()"));
    } else {
        args.push(path.display().to_string());
    }
    std::process::Command::new(&prog)
        .args(&args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .is_ok()
}

fn split(cmd: &str) -> (String, Vec<String>) {
    let mut parts = cmd.split_whitespace().map(str::to_string);
    let prog = parts.next().unwrap_or_default();
    (prog, parts.collect())
}

fn on_path(prog: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else { return false };
    std::env::split_paths(&path).any(|d| {
        let p = d.join(prog);
        p.is_file() || p.with_extension("exe").is_file()
    })
}

fn find_player() -> Option<(String, Vec<String>)> {
    if cfg!(windows) {
        return Some(("powershell".into(), vec!["-NoProfile".into(), "-Command".into()]));
    }
    ["afplay", "paplay", "pw-play", "aplay"]
        .into_iter()
        .find(|p| on_path(p))
        .map(|p| (p.to_string(), if p == "aplay" { vec!["-q".into()] } else { vec![] }))
}

fn dir() -> PathBuf {
    let who = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default();
    std::env::temp_dir().join(format!("alouette-sounds-{who}"))
}

fn write_wav(sound: Sound) -> std::io::Result<PathBuf> {
    let name = match sound {
        Sound::Modem => "modem.wav",
        Sound::NewMail => "chime.wav",
    };
    let p = dir().join(name);
    if !p.is_file() {
        std::fs::create_dir_all(dir())?;
        let samples = match sound {
            Sound::Modem => modem(),
            Sound::NewMail => chime(),
        };
        save(&p, &samples)?;
    }
    Ok(p)
}

/// 8-bit mono PCM.
fn save(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let data: Vec<u8> = samples.iter().map(|s| ((s.clamp(-1.0, 1.0) * 127.0) + 128.0) as u8).collect();
    let mut w = Vec::with_capacity(44 + data.len());
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes()); // PCM
    w.extend_from_slice(&1u16.to_le_bytes()); // mono
    w.extend_from_slice(&RATE.to_le_bytes());
    w.extend_from_slice(&RATE.to_le_bytes()); // bytes a second
    w.extend_from_slice(&1u16.to_le_bytes()); // block align
    w.extend_from_slice(&8u16.to_le_bytes()); // bits
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(data.len() as u32).to_le_bytes());
    w.extend_from_slice(&data);
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, w)?;
    std::fs::rename(tmp, path)
}

fn tones(out: &mut Vec<f32>, freqs: &[f32], secs: f32, gain: f32) {
    let n = (secs * RATE as f32) as usize;
    let start = out.len();
    for i in 0..n {
        let t = (start + i) as f32 / RATE as f32;
        let v: f32 = freqs.iter().map(|f| (TAU * f * t).sin()).sum::<f32>() / freqs.len().max(1) as f32;
        out.push(v * gain);
    }
}

fn silence(out: &mut Vec<f32>, secs: f32) {
    out.extend(std::iter::repeat_n(0.0, (secs * RATE as f32) as usize));
}

/// Dial tone, touch-tone dialling, the answer tone and the training hiss, in three seconds.
pub fn modem() -> Vec<f32> {
    let mut v = Vec::new();
    tones(&mut v, &[350.0, 440.0], 0.5, 0.5);
    // DTMF pairs for a made-up number.
    let keys: [(f32, f32); 7] = [
        (852.0, 1336.0),
        (770.0, 1209.0),
        (697.0, 1477.0),
        (941.0, 1336.0),
        (852.0, 1209.0),
        (770.0, 1477.0),
        (697.0, 1336.0),
    ];
    for (lo, hi) in keys {
        tones(&mut v, &[lo, hi], 0.07, 0.5);
        silence(&mut v, 0.05);
    }
    silence(&mut v, 0.2);
    tones(&mut v, &[2100.0], 0.6, 0.4);
    // Training: two warbling carriers over noise, from a small fixed generator so the file
    // is the same every time.
    let mut seed: u32 = 0x1234_5678;
    let n = (1.1 * RATE as f32) as usize;
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let warble = (TAU * (1200.0 + 600.0 * (TAU * 7.0 * t).sin()) * t).sin();
        let carrier = (TAU * 2400.0 * t).sin();
        v.push((noise * 0.35 + warble * 0.25 + carrier * 0.15) * 0.9);
    }
    v
}

/// Two soft notes falling a third.
pub fn chime() -> Vec<f32> {
    let mut v = Vec::new();
    for (f, secs) in [(1318.5_f32, 0.18_f32), (1046.5, 0.45)] {
        let n = (secs * RATE as f32) as usize;
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let env = (-t * 6.0).exp();
            v.push(((TAU * f * t).sin() * 0.7 + (TAU * f * 2.0 * t).sin() * 0.15) * env * 0.6);
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sounds_are_short_and_in_range() {
        for s in [modem(), chime()] {
            assert!(!s.is_empty() && s.len() < (RATE * 4) as usize);
            assert!(s.iter().all(|x| x.abs() <= 1.0));
        }
    }

    #[test]
    fn writes_a_wav() {
        let p = std::env::temp_dir().join(format!("alouette-wav-{}.wav", std::process::id()));
        save(&p, &chime()).unwrap();
        let b = std::fs::read(&p).unwrap();
        assert_eq!(&b[..4], b"RIFF");
        assert_eq!(&b[8..12], b"WAVE");
        assert_eq!(b.len(), 44 + chime().len());
        let _ = std::fs::remove_file(p);
    }
}
