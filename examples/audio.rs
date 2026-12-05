use cici::*;

struct State {
    sound: Option<Sound>,
    music: Option<Music>,
    loaded: bool,
    status: String,
}

fn wav_from_samples(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        wav.extend_from_slice(&sample.to_le_bytes());
    }
    wav
}

fn beep_wav() -> Vec<u8> {
    let sample_rate = 44_100;
    let seconds = 0.22;
    let total = (sample_rate as f32 * seconds) as usize;
    let mut samples = Vec::with_capacity(total);
    for i in 0..total {
        let t = i as f32 / sample_rate as f32;
        let attack = (t / 0.01).min(1.0);
        let release = ((seconds - t) / 0.08).clamp(0.0, 1.0);
        let wave = (std::f32::consts::TAU * 880.0 * t).sin();
        samples.push((wave * attack * release * 0.35 * 32767.0) as i16);
    }
    wav_from_samples(&samples, sample_rate)
}

fn music_wav() -> Vec<u8> {
    let sample_rate = 44_100;
    let notes = [
        261.63, 329.63, 392.00, 523.25, 392.00, 329.63, 293.66, 349.23,
    ];
    let note_time = 0.42;
    let total = (notes.len() as f32 * note_time * sample_rate as f32) as usize;
    let mut samples = Vec::with_capacity(total);
    for i in 0..total {
        let t = i as f32 / sample_rate as f32;
        let index = ((t / note_time) as usize).min(notes.len() - 1);
        let local = t - index as f32 * note_time;
        let envelope = (local / 0.02).min(1.0) * ((note_time - local) / 0.12).clamp(0.0, 1.0);
        let freq = notes[index];
        let wave = (std::f32::consts::TAU * freq * t).sin() * 0.22
            + (std::f32::consts::TAU * freq * 2.0 * t).sin() * 0.06;
        samples.push((wave * envelope * 32767.0) as i16);
    }
    wav_from_samples(&samples, sample_rate)
}

fn main() {
    let beep = beep_wav();
    let music = music_wav();

    let state = State {
        sound: None,
        music: None,
        loaded: false,
        status: String::new(),
    };

    let config = Config::default()
        .with_title("cici :: audio")
        .with_size(900, 620);

    cici::run_state(config, state, move |state, g| {
        if !state.loaded {
            state.loaded = true;
            match g.load_sound_from_bytes(&beep) {
                Ok(sound) => state.sound = Some(sound),
                Err(err) => state.status = format!("sound: {err}"),
            }
            let params = MusicParams {
                loop_mix_time: 0.1,
                ..Default::default()
            };
            match g.load_music_from_bytes_with(&music, params) {
                Ok(track) => state.music = Some(track),
                Err(err) => state.status = format!("music: {err}"),
            }
        }

        if g.is_key_pressed(Key::Space) {
            if let Some(sound) = &mut state.sound {
                let _ = sound.play_volume(0.7);
            }
        }
        if g.is_key_pressed(Key::M) {
            if let Some(track) = &mut state.music {
                let _ = if track.is_paused() {
                    track.play()
                } else {
                    track.pause()
                };
            }
        }

        let latency = g.audio().map(|audio| audio.latency()).unwrap_or(-1.0);
        let music_state = match &mut state.music {
            Some(track) => Some((track.position(), track.is_paused(), track.length())),
            None => None,
        };

        let width = g.screen_width();
        let height = g.screen_height();
        let pulse = 0.5 + 0.5 * (g.elapsed() * 3.0).sin();

        g.clear(Color::from_hex(0x0a0f18));
        g.draw_rectangle(0.0, 0.0, width, 130.0, Color::from_hex(0x111a29));
        g.draw_text("cici :: audio (sasa)", 28.0, 22.0, 40.0, Color::WHITE);
        g.draw_text(
            "Space: beep        M: play / pause music",
            30.0,
            82.0,
            20.0,
            Color::LIGHTGRAY,
        );

        g.draw_circle(
            width * 0.5,
            300.0,
            70.0 + pulse * 14.0,
            Color::VIOLET.with_alpha(0.25),
        );
        g.draw_circle(width * 0.5, 300.0, 60.0, Color::from_hex(0x1b2540));
        g.draw_circle_lines(
            width * 0.5,
            300.0,
            60.0,
            2.0,
            Color::SKYBLUE.with_alpha(0.6),
        );

        let sound_label = if state.sound.is_some() {
            "sound loaded"
        } else {
            "sound unavailable"
        };
        let music_label = match music_state {
            Some((position, paused, length)) => format!(
                "music {}  {:.2}s / {:.2}s",
                if paused { "paused" } else { "playing" },
                position,
                length
            ),
            None => "music unavailable".to_string(),
        };
        let latency_label = if latency >= 0.0 {
            format!("audio latency ~{:.1} ms", latency * 1000.0)
        } else {
            "audio latency unknown".to_string()
        };

        g.draw_text(sound_label, 30.0, 170.0, 24.0, Color::PINK);
        g.draw_text(&music_label, 30.0, 206.0, 24.0, Color::LIME);
        g.draw_text(&latency_label, 30.0, 242.0, 20.0, Color::SKYBLUE);
        if !state.status.is_empty() {
            g.draw_text(&state.status, 30.0, 276.0, 18.0, Color::RED);
        }

        g.draw_text(
            "WAV / MP3 / AAC / FLAC / OGG decoded by sasa + symphonia",
            30.0,
            height - 40.0,
            18.0,
            Color::GRAY,
        );
    });
}
