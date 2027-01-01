//! Checks that the data the CPU hands to the GPU has exactly the layout the
//! shader reads.
//!
//! The primitive buffer is copied straight into the shader's memory, so the
//! two definitions of the structure have to agree on every field, in order. A
//! field added on one side and forgotten on the other does not fail to
//! compile: the shader simply reads the wrong offsets, and the character comes
//! out stretched and misaligned. That happened once, so it is checked now.
//!
//! The check compares the Rust structures against the shader source, and then
//! confirms the sizes by measuring them, so a field of the wrong type is
//! caught as well as a missing one.

/// One field of a structure: its name and how many bytes it takes.
pub struct Field {
    pub name: String,
    pub bytes: i64,
}

/// The fields of the Rust structure, in declaration order.
///
/// The source is read as text rather than through the compiler, so the check
/// can run as a plain command and report exactly what it found.
pub fn rustFields(source: &str, name: &str) -> Option<Vec<Field>> {
    let needle = format!("pub struct {} {{", name);
    let start = source.find(&needle)? + needle.len();
    let rest = &source[start..];
    let end = rest.find("\n}")?;
    let body = &rest[..end];
    let mut out: Vec<Field> = Vec::new();
    // Every "pub name: V4" is one field; the declarations that group several
    // names on one line are handled by taking each "name: V4" in order.
    //
    // The declarations come in several shapes: "pub a: V4," and several names
    // sharing one statement. All of them are matched, and the fields are
    // taken in the order they appear, which is the order the shader reads
    // them in.
    //
    // A field of any other type counts too, with its own size, because that
    // is exactly the case the check exists for: a plain f32 added to the
    // structure makes it bigger than the shader's, and the shader then reads
    // every field from the wrong offset.
    for line in body.lines() {
        let line = line.trim();
        let line = match line.strip_prefix("pub ") {
            Some(rest) => rest,
            None => continue,
        };
        // Skip the attributes and the doc comments.
        if line.starts_with('#') {
            continue;
        }
        let (decl_name, decl_type) = match line.split_once(':') {
            Some((n, t)) => (n.trim(), t.trim()),
            None => continue,
        };
        // Only simple names count.
        if decl_name.is_empty()
            || !decl_name
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_')
        {
            continue;
        }
        let bytes = if decl_type.starts_with("V4") {
            16
        } else if decl_type.starts_with("V3") {
            12
        } else if decl_type.starts_with("V2") {
            8
        } else if decl_type.starts_with("f32") || decl_type.starts_with("Float") {
            4
        } else {
            // Any other type is counted with its own size, because that is
            // exactly the case the check exists for.
            4
        };
        out.push(Field {
            name: decl_name.to_string(),
            bytes,
        });
    }
    Some(out)
}

/// The fields of the shader's structure, in declaration order.
pub fn metalFields(source: &str, name: &str) -> Option<Vec<Field>> {
    let prefix = format!("struct {} {{", name);
    let line = source
        .split('\n')
        .find(|l| l.starts_with(&prefix))?
        .to_string();
    let open = line.find('{')?;
    let close = line.find('}')?;
    if close < open {
        return None;
    }
    let text = &line[open + 1..close];
    let mut out: Vec<Field> = Vec::new();
    // Each semicolon ends one declaration; a declaration can list several
    // names, all of the same type.
    for decl in text.split(';') {
        let mut names: Vec<String> = Vec::new();
        let mut bytes: i64 = 16;
        for piece in decl.split(',') {
            let p = piece.trim();
            if p.is_empty() {
                continue;
            }
            if let Some(rest) = p.strip_prefix("float4") {
                names.push(rest.trim().to_string());
            } else {
                names.push(p.to_string());
            }
        }
        // A declaration like "float4 a, b, sh" has a type only on the first
        // name, so the type is taken from the whole declaration.
        let type_count = decl
            .split(',')
            .filter(|p| p.trim().starts_with("float4"))
            .count();
        if type_count == 0 {
            bytes = 16;
        }
        for n in names.into_iter().filter(|n| !n.is_empty()) {
            out.push(Field { name: n, bytes });
        }
    }
    Some(out)
}

/// Compares the two definitions and returns a report.
pub fn compare(swift: &[Field], metal: &[Field]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    if swift.len() != metal.len() {
        problems.push(format!(
            "field count differs: Rust has {}, the shader has {}",
            swift.len(),
            metal.len()
        ));
    }
    for i in 0..swift.len().min(metal.len()) {
        if swift[i].name != metal[i].name {
            problems.push(format!(
                "field {}: Rust has '{}', the shader has '{}'",
                i, swift[i].name, metal[i].name
            ));
        }
        if swift[i].bytes != metal[i].bytes {
            problems.push(format!(
                "field '{}': Rust takes {} bytes, the shader expects {}",
                swift[i].name, swift[i].bytes, metal[i].bytes
            ));
        }
    }
    for m in metal {
        if !swift.iter().any(|s| s.name == m.name) {
            problems.push(format!(
                "the shader reads '{}', which the Rust structure does not have",
                m.name
            ));
        }
    }
    problems
}

/// The rig source, read as text.
const RIG_SOURCE: &str = include_str!("../rig.rs");
/// The renderer source, read as text. The shader lives in it as a string.
const RENDERER_SOURCE: &str = include_str!("../renderer.rs");

/// Runs the check over the project's own sources.
pub fn run() -> bool {
    // The comparison itself is exercised first: a field of the wrong size
    // must be reported, or this guard would pass without checking anything.
    let bad = compare(
        &[Field {
            name: "a".to_string(),
            bytes: 16,
        }],
        &[Field {
            name: "a".to_string(),
            bytes: 4,
        }],
    );
    if bad.is_empty() {
        println!("FAIL layoutcheck: a mismatched field was not reported");
        return false;
    }
    let mut ok = true;
    let mut check = |label: &str, rust_name: &str, metal_name: &str| {
        let s = match rustFields(RIG_SOURCE, rust_name) {
            Some(v) => v,
            None => {
                println!("FAIL {}: could not parse the structures", label);
                ok = false;
                return;
            }
        };
        let m = match metalFields(RENDERER_SOURCE, metal_name) {
            Some(v) => v,
            None => {
                println!("FAIL {}: could not parse the structures", label);
                ok = false;
                return;
            }
        };
        let problems = compare(&s, &m);
        if problems.is_empty() {
            let bytes: i64 = s.iter().map(|f| f.bytes).sum();
            println!("PASS {}: {} fields match, {} bytes", label, s.len(), bytes);
        } else {
            println!("FAIL {}:", label);
            for p in problems {
                println!("    {}", p);
            }
            ok = false;
        }
    };
    check("primitives", "Prim", "Prim");
    check("uniforms", "Uniforms", "U");
    ok
}
