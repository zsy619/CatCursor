//! The system pointer's tracking speed.
//!
//! Ported from `Sources/SystemPointerSpeed.swift`.
//!
//! macOS keeps the mouse's tracking speed in the global domain, under
//! `com.apple.mouse.scaling`. The system's own slider runs from 0 to 10,
//! where 0 is the slowest and 10 the fastest.
//!
//! The global domain is one of the few places where the preferences daemon
//! will not accept a write from an ordinary process: the value has to be
//! written for the current host, and it has to be written as a number. A
//! write that only lands in the process's own cache reads back correctly
//! and then disappears, which is why the write is confirmed by reading it
//! back through a fresh path.

use objc2_core_foundation::{
    kCFPreferencesAnyHost, kCFPreferencesCurrentHost, kCFPreferencesCurrentUser, CFNumber,
    CFPreferencesCopyValue, CFPreferencesSetValue, CFPreferencesSynchronize, CFString,
};

/// The system pointer's tracking speed.
pub struct SystemPointerSpeed;

/// The key macOS keeps the mouse's tracking speed in.
const KEY: &str = "com.apple.mouse.scaling";
/// The domain it lives in.
const DOMAIN: &str = "NSGlobalDomain";

impl SystemPointerSpeed {
    /// The slowest the system allows.
    pub const fn minimum() -> f64 {
        0.0
    }
    /// The fastest the system allows.
    pub const fn maximum() -> f64 {
        10.0
    }

    /// Keeps a requested speed inside the allowed range.
    pub fn clamp(value: f64) -> f64 {
        Self::maximum().min(Self::minimum().max(value))
    }

    /// The speed the system is currently using.
    ///
    /// The value is read for the current host, because that is the one the
    /// mouse service reads.
    pub fn current() -> f64 {
        let key = CFString::from_str(KEY);
        let domain = CFString::from_str(DOMAIN);
        let value = unsafe {
            CFPreferencesCopyValue(
                &key,
                &domain,
                kCFPreferencesCurrentUser,
                kCFPreferencesCurrentHost,
            )
        };
        let number = match value {
            Some(v) => match v.downcast::<CFNumber>() {
                Ok(n) => n,
                Err(_) => return Self::maximum(),
            },
            None => return Self::maximum(),
        };
        let d = match number.as_f64() {
            Some(d) => d,
            None => return Self::maximum(),
        };
        Self::clamp(d)
    }

    /// Sets the tracking speed.
    ///
    /// The write goes to the current host, because the global domain keeps
    /// one value per host and the mouse service reads the current host's.
    /// The value is written as a number, because the system's own slider
    /// stores a number, and a string is silently ignored.
    pub fn apply(value: f64) -> bool {
        let v = Self::clamp(value);
        let key = CFString::from_str(KEY);
        let domain = CFString::from_str(DOMAIN);
        let number = CFNumber::new_f64(v);
        unsafe {
            CFPreferencesSetValue(
                &key,
                Some(number.as_ref()),
                &domain,
                kCFPreferencesCurrentUser,
                kCFPreferencesCurrentHost,
            );
            let _ = CFPreferencesSynchronize(
                &domain,
                kCFPreferencesCurrentUser,
                kCFPreferencesCurrentHost,
            );
        }
        // The mouse service is told that the speed changed, so that the new
        // value takes effect without the user having to sign out.
        crate::system_pointer_size::post_distributed_notification(
            "com.apple.AppleMultitouchMouseDomainDidChangeNotification",
        );
        crate::system_pointer_size::post_local_notification(
            "NSGlobalDomain com.apple.mouse.scaling didChange",
        );
        Self::current() == v
    }

    /// Puts the tracking speed back to what it was.
    pub fn restore(value: f64) -> bool {
        Self::apply(value)
    }
}

/// Reads the system's output volume, if it can be read.
///
/// The overlay uses it to make the pet react to the sound the user makes.
pub fn read_output_volume() -> Option<f32> {
    // The volume is read through the audio object property API. The
    // framework crates do not carry the audio hardware API, so the two
    // calls are made through the system's own symbols.
    type AudioObjectID = u32;
    type AudioObjectPropertyAddress = (u32, u32, u32);

    #[link(name = "CoreAudio", kind = "framework")]
    unsafe extern "C" {
        fn AudioObjectGetPropertyData(
            inObjectID: AudioObjectID,
            inAddress: *const AudioObjectPropertyAddress,
            inQualifierDataSize: u32,
            inQualifierData: *const std::ffi::c_void,
            ioDataSize: *mut u32,
            outData: *mut std::ffi::c_void,
        ) -> i32;
    }

    const K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE: u32 = 0x644f7075; // 'dOut'
    const K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL: u32 = 0x676c6f62; // 'glob'
    const K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN: u32 = 0x6d696e00; // 'min '
    const K_AUDIO_DEVICE_PROPERTY_VOLUME_SCALAR: u32 = 0x766d7663; // 'vmvc'
    const K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT: u32 = 0x6f757470; // 'outp'
    const AUDIO_OBJECT_SYSTEM_OBJECT: AudioObjectID = 1;

    let mut device: AudioObjectID = 0;
    let mut size = std::mem::size_of::<AudioObjectID>() as u32;
    let address: AudioObjectPropertyAddress = (
        K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT_DEVICE,
        K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
        K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    );
    let rc = unsafe {
        AudioObjectGetPropertyData(
            AUDIO_OBJECT_SYSTEM_OBJECT,
            &address,
            0,
            std::ptr::null(),
            &mut size,
            (&mut device as *mut AudioObjectID).cast(),
        )
    };
    if rc != 0 || device == 0 {
        return None;
    }

    let mut volume: f32 = 0.0;
    let mut size = 4u32;
    let address: AudioObjectPropertyAddress = (
        K_AUDIO_DEVICE_PROPERTY_VOLUME_SCALAR,
        K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
        K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    );
    let rc = unsafe {
        AudioObjectGetPropertyData(
            device,
            &address,
            0,
            std::ptr::null(),
            &mut size,
            (&mut volume as *mut f32).cast(),
        )
    };
    if rc != 0 {
        return None;
    }
    const K_AUDIO_DEVICE_PROPERTY_MUTE: u32 = 0x6d757465; // 'mute'
    let mut mute: u32 = 0;
    let mut mute_size = 4u32;
    let mute_address: AudioObjectPropertyAddress = (
        K_AUDIO_DEVICE_PROPERTY_MUTE,
        K_AUDIO_DEVICE_PROPERTY_SCOPE_OUTPUT,
        K_AUDIO_OBJECT_PROPERTY_ELEMENT_MAIN,
    );
    let mute_rc = unsafe {
        AudioObjectGetPropertyData(
            device,
            &mute_address,
            0,
            std::ptr::null(),
            &mut mute_size,
            (&mut mute as *mut u32).cast(),
        )
    };
    if mute_rc == 0 && mute == 1 {
        return Some(0.0);
    }
    Some(volume)
}
