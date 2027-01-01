//! Short sounds for what the cat does.
//!
//! Ported from `Sources/Sounds.swift`.
//!
//! Uses real bundled WAV files in Resources/Sounds/.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_avf_audio::AVAudioPlayer;
use objc2_foundation::{NSString, NSURL};

use crate::pose::Act;
use crate::style::Animal;

/// The sounds every character uses. The per-character voices are loaded
/// on first use instead, because there are dozens of them and decoding
/// all of them at launch held tens of megabytes of audio in memory.
pub const SHARED5: [&str; 5] = ["tap", "tap2", "roll", "purr", "fall"];

/// The names of every sound there is.
pub fn names() -> Vec<String> {
    let mut out: Vec<String> = SHARED5.iter().map(|s| s.to_string()).collect();
    for a in Animal::ALL {
        out.push(format!("voice-{}", a.raw_value()));
    }
    out
}

/// The sound that goes with an act, if there is one.
pub fn name(a: Act, animal: Animal) -> Option<String> {
    match a {
        Act::LeftPaw | Act::BothPaws | Act::Dig => Some("tap".to_string()),
        Act::RightPaw => Some("tap2".to_string()),
        Act::Roll | Act::ScrollStretch => Some("roll".to_string()),
        Act::Purr | Act::ShakeGently => Some("purr".to_string()),
        Act::Fall | Act::ShakeHard => Some("fall".to_string()),
        Act::Meow => Some(format!("voice-{}", animal.raw_value())),
        _ => None,
    }
}

/// The sounds for what the cat does.
///
/// The players are held behind a lock, so that a sound can be started from
/// any thread. AVFoundation's players may be created and played from any
/// thread, so the set is shared between them.
pub struct Sounds {
    players: Mutex<HashMap<String, Vec<Retained<AVAudioPlayer>>>>,
}

// SAFETY: the players are only ever touched behind the lock, and
// AVFoundation allows a player to be created and played from any thread.
unsafe impl Send for Sounds {}
unsafe impl Sync for Sounds {}

impl Sounds {
    /// The one set of players there is.
    pub fn shared() -> &'static Sounds {
        static SHARED: OnceLock<Sounds> = OnceLock::new();
        SHARED.get_or_init(|| Sounds {
            players: Mutex::new(HashMap::new()),
        })
    }

    /// Loads the sounds before they are needed.
    ///
    /// The first time a sound plays, the file has to be read from the bundle
    /// and decoded, and that takes long enough to be heard as a delay on
    /// the very first click. So the sounds the pet starts with are loaded on
    /// a background queue, and by the time the pet reacts the player is
    /// ready.
    ///
    /// A sound that cannot be loaded is simply left out: the pet still
    /// works, it just makes no noise.
    pub fn preload(voice: Option<Animal>) {
        let mut wanted: Vec<String> = SHARED5.iter().map(|s| s.to_string()).collect();
        if let Some(v) = voice {
            wanted.push(format!("voice-{}", v.raw_value()));
        }
        let sounds = Sounds::shared();
        std::thread::spawn(move || {
            for n in wanted {
                sounds.start(&n, 0.0);
            }
        });
    }
    /// Plays the sound that goes with an act.
    pub fn play(&self, a: Act, animal: Animal, volume: f64) {
        let clamped = volume.max(0.0).min(1.0);
        if clamped <= 0.001 {
            return;
        }
        let n = match Self::name(a, animal) {
            Some(n) => n,
            None => return,
        };
        let volume = clamped as f32;
        Sounds::shared().start(&n, volume);
    }

    /// For the tests: loads and plays every sound silently, and returns the
    /// ones that failed.
    pub fn broken(&self) -> Vec<String> {
        let mut out = Vec::new();
        for n in names() {
            if !self.start(&n, 0.0) {
                out.push(n);
            }
        }
        out
    }

    /// The name of the sound for an act.
    pub fn name(a: Act, animal: Animal) -> Option<String> {
        name(a, animal)
    }

    /// The names of every sound there is.
    pub fn names() -> Vec<String> {
        names()
    }

    /// Starts a sound, and says whether it could.
    fn start(&self, n: &str, volume: f32) -> bool {
        {
            let players = self.players.lock().unwrap();
            if players.get(n).is_none() {
                drop(players);
                let url = match Self::url(n) {
                    Some(u) => u,
                    None => return false,
                };
                let count = if n.starts_with("tap") { 4 } else { 1 };
                let mut list: Vec<Retained<AVAudioPlayer>> = Vec::with_capacity(count);
                for _ in 0..count {
                    if let Some(p) = Self::makePlayer(&url) {
                        list.push(p);
                    }
                }
                let mut players = self.players.lock().unwrap();
                players.insert(n.to_string(), list);
            }
        }

        let mut players = self.players.lock().unwrap();
        let list = match players.get(n) {
            Some(l) => l,
            None => return false,
        };
        if list.is_empty() {
            return false;
        }
        // Take a free player if there is one. When every player is busy the
        // sound is dropped rather than cutting off one that is still going:
        // a repeated tap should not click or restart mid-sound. A sound with
        // a single player (the voices) restarts only once it has been
        // playing long enough that it reads as a new action.
        if let Some(p) = list.iter().find(|p| !unsafe { p.isPlaying() }) {
            unsafe { p.setVolume(volume) };
            return unsafe { p.play() };
        }
        if list.len() == 1 {
            let p = &list[0];
            if unsafe { p.currentTime() } < 0.45 {
                return true;
            }
            unsafe { p.setCurrentTime(0.0) };
            unsafe { p.setVolume(volume) };
            return unsafe { p.play() };
        }
        true
    }

    /// Makes a player for a sound file.
    fn makePlayer(url: &Retained<NSURL>) -> Option<Retained<AVAudioPlayer>> {
        unsafe {
            let allocated = AVAudioPlayer::alloc();
            AVAudioPlayer::initWithContentsOfURL_error(allocated, url).ok()
        }
    }

    /// Bundled apps keep sounds in Resources/Sounds. A raw binary run during
    /// development can still point at the project's Sounds folder, but only
    /// when `CATCURSOR_DEV_SOUNDS` is set: falling back silently could hide
    /// a sound that was left out of the bundle.
    fn url(n: &str) -> Option<Retained<NSURL>> {
        use objc2_foundation::NSBundle;
        let bundle = NSBundle::mainBundle();
        if let Some(u) = bundle.URLForResource_withExtension_subdirectory(
            Some(&NSString::from_str(n)),
            Some(&NSString::from_str("wav")),
            Some(&NSString::from_str("Sounds")),
        ) {
            return Some(u);
        }
        if std::env::var_os("CATCURSOR_DEV_SOUNDS").is_none() {
            return None;
        }
        let name = format!("{}.wav", n);
        let exe = std::env::args().next().unwrap_or_default();
        let exe_dir = PathBuf::from(&exe)
            .canonicalize()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from(&exe));
        let candidates = [
            exe_dir.join("Sounds").join(&name),
            exe_dir
                .parent()
                .map(|d| d.join("Sounds").join(&name))
                .unwrap_or_else(|| exe_dir.join("Sounds").join(&name)),
            PathBuf::from(std::env::current_dir().unwrap_or_default()).join("Sounds").join(&name),
        ];
        for c in candidates {
            if c.exists() {
                let path = c.to_string_lossy().to_string();
                return Some(NSURL::fileURLWithPath(&NSString::from_str(&path)));
            }
        }
        None
    }
}
