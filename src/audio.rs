use sasa::backend::cpal::{CpalBackend, CpalSettings};
use std::sync::atomic::{AtomicU32, Ordering};

use sasa::{AudioClip, AudioManager, PlaySfxParams};

use crate::{msg, Result};

pub use sasa::MusicParams;

static MASTER_VOLUME: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

pub fn set_master_volume(volume: f32) {
    MASTER_VOLUME.store(volume.clamp(0.0, 4.0).to_bits(), Ordering::Relaxed);
}

pub fn master_volume() -> f32 {
    f32::from_bits(MASTER_VOLUME.load(Ordering::Relaxed))
}

pub struct Audio {
    manager: AudioManager,
}

impl Audio {
    pub fn new() -> Result<Self> {
        let backend = CpalBackend::new(CpalSettings::default());
        let manager = AudioManager::new(backend)
            .map_err(|err| msg(format!("failed to initialize audio: {err:#}")))?;
        Ok(Self { manager })
    }

    pub fn load_sound(&mut self, data: Vec<u8>) -> Result<Sound> {
        let clip = decode(data)?;
        let length = clip.length();
        let sfx = self
            .manager
            .create_sfx(clip, None)
            .map_err(|err| msg(format!("failed to create sound: {err:#}")))?;
        Ok(Sound { inner: sfx, length })
    }

    pub fn load_music(&mut self, data: Vec<u8>, params: MusicParams) -> Result<Music> {
        let clip = decode(data)?;
        let length = clip.length();
        let music = self
            .manager
            .create_music(clip, params)
            .map_err(|err| msg(format!("failed to create music: {err:#}")))?;
        Ok(Music {
            inner: music,
            length,
            volume: 1.0,
        })
    }

    pub fn latency(&self) -> f32 {
        self.manager.estimate_latency()
    }

    pub fn recover_if_needed(&mut self) -> Result<()> {
        self.manager
            .recover_if_needed()
            .map_err(|err| msg(format!("failed to recover audio: {err:#}")))
    }

    pub fn consume_broken(&self) -> bool {
        self.manager.consume_broken()
    }
}

fn decode(data: Vec<u8>) -> Result<AudioClip> {
    AudioClip::new(data).map_err(|err| msg(format!("failed to decode audio: {err:#}")))
}

pub struct Sound {
    inner: sasa::Sfx,
    length: f32,
}

impl Sound {
    pub fn length(&self) -> f32 {
        self.length
    }

    pub fn play(&mut self) -> Result<()> {
        self.play_volume(1.0)
    }

    pub fn play_volume(&mut self, volume: f32) -> Result<()> {
        self.inner
            .play(PlaySfxParams {
                amplifier: volume * master_volume(),
            })
            .map_err(|err| msg(format!("failed to play sound: {err:#}")))
    }
}

pub struct Music {
    inner: sasa::Music,
    length: f32,
    volume: f32,
}

impl Music {
    pub fn length(&self) -> f32 {
        self.length
    }

    pub fn play(&mut self) -> Result<()> {
        self.inner
            .set_amplifier(self.volume * master_volume())
            .map_err(|err| msg(format!("failed to set music volume: {err:#}")))?;
        self.inner
            .play()
            .map_err(|err| msg(format!("failed to play music: {err:#}")))
    }

    pub fn pause(&mut self) -> Result<()> {
        self.inner
            .pause()
            .map_err(|err| msg(format!("failed to pause music: {err:#}")))
    }

    pub fn is_paused(&mut self) -> bool {
        self.inner.paused()
    }

    pub fn set_volume(&mut self, volume: f32) -> Result<()> {
        self.volume = volume.clamp(0.0, 4.0);
        self.inner
            .set_amplifier(self.volume * master_volume())
            .map_err(|err| msg(format!("failed to set music volume: {err:#}")))
    }

    pub fn seek(&mut self, seconds: f32) -> Result<()> {
        self.inner
            .seek_to(seconds)
            .map_err(|err| msg(format!("failed to seek music: {err:#}")))
    }

    pub fn position(&self) -> f32 {
        self.inner.position()
    }

    pub fn set_low_pass(&mut self, low_pass: f32) -> Result<()> {
        self.inner
            .set_low_pass(low_pass)
            .map_err(|err| msg(format!("failed to set low pass: {err:#}")))
    }

    pub fn fade_in(&mut self, seconds: f32) -> Result<()> {
        self.inner
            .fade_in(seconds)
            .map_err(|err| msg(format!("failed to fade in music: {err:#}")))
    }

    pub fn fade_out(&mut self, seconds: f32) -> Result<()> {
        self.inner
            .fade_out(seconds)
            .map_err(|err| msg(format!("failed to fade out music: {err:#}")))
    }
}
