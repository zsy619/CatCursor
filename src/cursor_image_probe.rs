//! Reads the pointer image the window server is drawing.
//!
//! Ported from `Sources/CursorImageProbe.swift`.
//!
//! The pointer is a private window server object, but the image it draws
//! can be fetched with CGSDefaultCursorImage. Reading it is the only way to
//! find out what the pointer actually looks like, because a screenshot of
//! the screen does not include the pointer.

use std::os::raw::c_void;

use objc2_core_graphics::{CGImage, CGImageAlphaInfo};

/// The probe for the pointer's own image.
pub struct CursorImageProbe;

/// One colour in the pointer's image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColourCount {
    pub r: i32,
    pub g: i32,
    pub b: i32,
    pub a: i32,
    pub count: i32,
}

type GetImage = unsafe extern "C" fn() -> *mut CGImage;

impl CursorImageProbe {
    /// The window server's own call for the pointer's image, if it is there.
    fn getImage() -> Option<GetImage> {
        static GET_IMAGE: std::sync::OnceLock<Option<GetImage>> = std::sync::OnceLock::new();
        *GET_IMAGE.get_or_init(|| unsafe {
            let handle = libc::dlopen(std::ptr::null(), libc::RTLD_NOW);
            if handle.is_null() {
                return None;
            }
            let sym = libc::dlsym(handle, b"CGSDefaultCursorImage\0".as_ptr() as *const libc::c_char);
            if sym.is_null() {
                None
            } else {
                Some(std::mem::transmute::<*mut c_void, GetImage>(sym))
            }
        })
    }

    /// The colours in the pointer's own image, most common first.
    pub fn colours() -> Option<Vec<ColourCount>> {
        // The window server's own call is the direct source. Where it is not
        // available, the system cursor's current image gives the same picture.
        let img: Option<objc2::rc::Retained<CGImage>> = if let Some(get_image) = Self::getImage() {
            let raw = unsafe { get_image() };
            if raw.is_null() {
                None
            } else {
                unsafe { objc2::rc::Retained::retain(raw) }
            }
        } else {
            Self::currentSystemImage()
        };
        let img = img?;
        let w = CGImage::width(Some(&img));
        let h = CGImage::height(Some(&img));
        if w == 0 || h == 0 {
            return None;
        }
        let mut buf = vec![0u8; w * h * 4];
        let space = objc2_core_graphics::CGColorSpace::with_name(Some(
            &objc2_core_foundation::CFString::from_static_str("kCGColorSpaceSRGB"),
        ))?;
        let info = CGImageAlphaInfo::PremultipliedLast.0;
        let ctx = unsafe {
            objc2_core_graphics::CGBitmapContextCreate(
                buf.as_mut_ptr().cast(),
                w,
                h,
                8,
                w * 4,
                Some(&space),
                info,
            )
        }?;
        unsafe {
            objc2_core_graphics::CGContextDrawImage(
                Some(&ctx),
                objc2_core_foundation::CGRect {
                    origin: objc2_core_foundation::CGPoint { x: 0.0, y: 0.0 },
                    size: objc2_core_foundation::CGSize {
                        width: w as f64,
                        height: h as f64,
                    },
                },
                Some(&img),
            );
        }
        let mut counts: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
        let mut i = 0;
        while i + 3 < buf.len() {
            let r = buf[i] as i32;
            let g = buf[i + 1] as i32;
            let b = buf[i + 2] as i32;
            let a = buf[i + 3] as i32;
            let key = (r << 24) | (g << 16) | (b << 8) | a;
            *counts.entry(key).or_insert(0) += 1;
            i += 4;
        }
        let mut all: Vec<(i32, i32)> = counts.into_iter().collect();
        // The most common colours come first; the order between colours with
        // the same count does not matter, so the key breaks the tie.
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        Some(
            all.into_iter()
                .take(8)
                .map(|(k, v)| ColourCount {
                    r: (k >> 24) & 255,
                    g: (k >> 16) & 255,
                    b: (k >> 8) & 255,
                    a: k & 255,
                    count: v,
                })
                .collect(),
        )
    }

    /// The system cursor's current image, when the private call is missing.
    fn currentSystemImage() -> Option<objc2::rc::Retained<CGImage>> {
        use objc2_app_kit::NSCursor;
        let cursor = unsafe { NSCursor::currentSystemCursor() }?;
        let image = unsafe { cursor.image() };
        let size = unsafe { image.size() };
        let mut rect = objc2_core_foundation::CGRect {
            origin: objc2_core_foundation::CGPoint { x: 0.0, y: 0.0 },
            size: objc2_core_foundation::CGSize {
                width: size.width,
                height: size.height,
            },
        };
        unsafe {
            image.CGImageForProposedRect_context_hints(
                &mut rect,
                None,
                None,
            )
        }
    }

    /// Runs the probe as a command.
    pub fn run() -> bool {
        let cols = match Self::colours() {
            Some(c) => c,
            None => {
                println!("FAIL could not read the pointer image");
                return false;
            }
        };
        println!("pointer image colours:");
        for c in cols {
            println!(
                "  #{:02X}{:02X}{:02X} alpha {:3}  {:5} px",
                c.r, c.g, c.b, c.a, c.count
            );
        }
        println!("PASS read the pointer image");
        true
    }
}
