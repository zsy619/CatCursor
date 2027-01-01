//! Checks that no colour is hardcoded in the interface's own source.
//!
//! Ported from `Sources/UIColorCheck.swift`.
//!
//! The check reads the sources and reports every literal colour that is not
//! one of the palette's own values, so the hand-drawn parts have to take
//! their colours from the palette like everything else.
//!
//! The pet's own drawings are not covered: a puff of dust or a puddle is part
//! of the character, not part of the interface, and those colours are meant to
//! stay the same in both themes.

use crate::palette::Semantic;

/// A literal colour found in a source file.
pub struct Literal {
    pub file: String,
    pub line: usize,
    pub hex: String,
    pub text: String,
}

/// The colours that are allowed to appear literally, because they are not part
/// of the theme: the bones of the skeleton, the ball of wool, and the traffic
/// lights of the mock window.
pub fn allowed() -> std::collections::BTreeSet<String> {
    let mut set = Semantic::all();
    set.insert(crate::theme::accentHex.to_string());
    set.insert(crate::theme::linkHex.to_string());
    set
}

/// The hex strings inside one piece of text.
fn matches(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let bytes = s.as_bytes();
    let is_hex = |c: u8| c.is_ascii_hexdigit();
    let mut i = 0usize;
    while i < bytes.len() {
        if is_hex(bytes[i]) {
            // A run of hex digits of at least six is a candidate colour.
            let start = i;
            while i < bytes.len() && is_hex(bytes[i]) {
                i += 1;
            }
            let run = i - start;
            if run >= 6 {
                // Only count it if it is a whole word, so a longer number is
                // not read as a colour.
                let before_ok = start == 0 || !is_hex(bytes[start - 1]);
                let after_ok = i == bytes.len() || !is_hex(bytes[i]);
                if before_ok && after_ok {
                    out.push(s[start..start + 6].to_uppercase());
                }
            }
        } else {
            i += 1;
        }
    }
    out
}

/// Finds every six-digit hex colour in the interface's sources.
pub fn literals(source: &str, file: &str) -> Vec<Literal> {
    let mut out: Vec<Literal> = Vec::new();
    for (i, line) in source.split('\n').enumerate() {
        // A hex colour inside a string literal. The pattern deliberately
        // requires the quotes, so a number in the source is not mistaken for
        // a colour.
        let bytes = line.as_bytes();
        let mut j = 0usize;
        while j < bytes.len() {
            if bytes[j] == b'"' {
                let start = j + 1;
                let mut k = start;
                while k < bytes.len() && bytes[k] != b'"' {
                    k += 1;
                }
                if k >= bytes.len() {
                    break;
                }
                let body = &line[start..k];
                for h in matches(body) {
                    out.push(Literal {
                        file: file.to_string(),
                        line: i + 1,
                        hex: h,
                        text: body.to_string(),
                    });
                }
                j = k + 1;
            } else {
                j += 1;
            }
        }
    }
    out
}

/// Runs the check.
pub fn run() -> bool {
    let root = std::env::current_dir().unwrap_or_default();
    let files = [
        "src/studio.rs",
        "src/studio_ux.rs",
        "src/app.rs",
        "src/theme.rs",
        "src/overlay.rs",
    ];
    let mut bad: Vec<Literal> = Vec::new();
    for f in files {
        let path = root.join(f);
        let s = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => {
                println!("FAIL colour literals: could not read {}", f);
                return false;
            }
        };
        for l in literals(&s, f) {
            if allowed().contains(&l.hex) {
                continue;
            }
            bad.push(l);
        }
    }
    if bad.is_empty() {
        println!("PASS colour literals: the interface takes every colour from the palette");
        return true;
    }
    println!(
        "FAIL colour literals: {} hardcoded colour(s) will not follow the theme",
        bad.len()
    );
    for b in bad {
        println!("    {}:{}  #{}  {}", b.file, b.line, b.hex, b.text);
    }
    false
}
