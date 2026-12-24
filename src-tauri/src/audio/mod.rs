pub mod worker;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VuLevel {
    pub rms_db: f32,
    pub peak_db: f32,
    pub clipping: bool,
}

#[derive(Debug)]
pub struct VuAtomic {
    rms_db_bits: AtomicU32,
    peak_db_bits: AtomicU32,
    clipping: AtomicBool,
    pub stream_alive: AtomicBool,
}

impl Default for VuAtomic {
    fn default() -> Self {
        Self {
            rms_db_bits: AtomicU32::new((-60.0_f32).to_bits()),
            peak_db_bits: AtomicU32::new((-60.0_f32).to_bits()),
            clipping: AtomicBool::new(false),
            stream_alive: AtomicBool::new(false),
        }
    }
}

impl VuAtomic {
    pub fn store(&self, rms_db: f32, peak_db: f32, clipping: bool) {
        self.rms_db_bits.store(rms_db.to_bits(), Ordering::Relaxed);
        self.peak_db_bits
            .store(peak_db.to_bits(), Ordering::Relaxed);
        self.clipping.store(clipping, Ordering::Relaxed);
    }

    pub fn load(&self) -> VuLevel {
        VuLevel {
            rms_db: f32::from_bits(self.rms_db_bits.load(Ordering::Relaxed)),
            peak_db: f32::from_bits(self.peak_db_bits.load(Ordering::Relaxed)),
            clipping: self.clipping.load(Ordering::Relaxed),
        }
    }

    pub fn reset(&self) {
        self.store(-60.0, -60.0, false);
    }
}

#[derive(Debug)]
pub enum AudioCommand {
    StartMeter { device_name: Option<String> },
    StopMeter,
    StartRecord { max_seconds: u8 },
    StopTest,
    Shutdown,
}

pub struct AudioHandle {
    pub tx: Sender<AudioCommand>,
    pub vu: Arc<VuAtomic>,
}

impl AudioHandle {
    pub fn spawn() -> Self {
        let vu = Arc::new(VuAtomic::default());
        let tx = worker::spawn_audio_worker(Arc::clone(&vu));
        Self { tx, vu }
    }

    pub fn start_meter(&self, device_name: Option<String>) {
        let _ = self.tx.send(AudioCommand::StartMeter { device_name });
    }

    pub fn stop_meter(&self) {
        let _ = self.tx.send(AudioCommand::StopMeter);
    }

    pub fn start_record(&self, max_seconds: u8) {
        let _ = self.tx.send(AudioCommand::StartRecord { max_seconds });
    }

    pub fn stop_test(&self) {
        let _ = self.tx.send(AudioCommand::StopTest);
    }

    pub fn shutdown(&self) {
        let _ = self.tx.send(AudioCommand::Shutdown);
    }
}
