//! The CLI and the WASM viewer must run bit-identical battles, so every transcendental in the
//! simulation goes through `crate::fmath` (the pure-Rust libm) rather than the platform libm.
//! This fails if a std call such as `x.sin()` or `y.atan2(x)` creeps back into `src/`.

#[test]
fn no_platform_transcendentals_in_sim() {
    let pat = ["sin_cos", "sin", "cos", "tan", "asin", "acos", "atan2", "atan", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "powf", "hypot", "cbrt", "mul_add"];
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut bad = Vec::new();
    for ent in std::fs::read_dir(dir).unwrap() {
        let p = ent.unwrap().path();
        if p.extension().map(|x| x != "rs").unwrap_or(true) || p.file_name().unwrap() == "fmath.rs" {
            continue;
        }
        let src = std::fs::read_to_string(&p).unwrap();
        for (ln, line) in src.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for f in pat {
                for needle in [format!(".{f}("), format!("f32::{f}("), format!("f64::{f}(")] {
                    if code.contains(&needle) {
                        bad.push(format!("{}:{}: {}", p.file_name().unwrap().to_string_lossy(), ln + 1, line.trim()));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "platform transcendental calls (use the crate::fmath::DetMath `d` methods):\n{}", bad.join("\n"));
}
