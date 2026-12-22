
fn main() {
    println!("cargo:rerun-if-env-changed=MIZUKI_TARGET_EXECUTABLE");
    let export_text = std::fs::read_to_string("astrolabe.exports").unwrap();
    let exports: Vec<&str> = export_text.lines().map(str::trim).filter(|name| !name.is_empty()).collect();
    assert!(!exports.is_empty());
    println!("cargo:rerun-if-changed=astrolabe.exports");

    let feature_sources = ["../mizuki.cpp"];
    let mut native = cc::Build::new();
    let generated = std::env::var("MIZUKI_GENERATED_DIR")
        .unwrap_or_else(|_| "../../target/mizuki-integration/generated".to_owned());
    native.include(&generated);
    println!("cargo:rerun-if-env-changed=MIZUKI_GENERATED_DIR");
    println!("cargo:rerun-if-changed={generated}");
    println!("cargo:rerun-if-env-changed=MIZUKI_CLIENT_JSON_INCLUDE_DIR");
    if let Some(headers) = std::env::var_os("MIZUKI_CLIENT_JSON_INCLUDE_DIR") {
        native.include(headers);
    } else if cfg!(target_os = "macos") {
        if let Ok(prefix) = std::process::Command::new("brew").args(["--prefix", "nlohmann-json"]).output() {
            if prefix.status.success() {
                native.include(std::path::Path::new(String::from_utf8_lossy(&prefix.stdout).trim()).join("include"));
            }
        }
    }
    let is_msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    native.cpp(true).std("c++17").define("MIZUKI_MENU_ENABLED", None);
    if is_msvc {
        native.flag("/utf-8");
    } else {
        native.cpp_link_stdlib(None);
    }
    native.files(feature_sources).compile("mizuki_features");
    println!("cargo:rustc-link-lib=comctl32");
    println!("cargo:rustc-link-lib=winhttp");
    println!("cargo:rerun-if-changed=../mizuki.hpp");
    println!("cargo:rerun-if-changed=client.hpp");
    for source in feature_sources { println!("cargo:rerun-if-changed={source}"); }
    println!("cargo:rustc-link-lib=user32");
    println!("cargo:rustc-link-lib=gdi32");
    println!("cargo:rustc-link-lib=imm32");
    if !is_msvc {
        println!("cargo:rustc-link-lib=static=stdc++");
    }
    println!("cargo:rustc-link-lib=bcrypt");
    println!("cargo:rerun-if-changed=build.rs");

    let mut generated = String::new();
    generated.push_str("\n");

    generated.push_str(&format!(
        "pub const NAMES: [&str; {}] = [\n{}];\n\n",
        exports.len(),
        exports
            .iter()
            .map(|n| format!("    \"{n}\",\n"))
            .collect::<String>()
    ));

    generated.push_str(&format!(
        "pub static mut REAL: [usize; {}] = [0; {}];\n\n",
        exports.len(),
        exports.len()
    ));

    for (i, name) in exports.iter().enumerate() {
        generated.push_str(&format!(
            "core::arch::global_asm!(\n    \".globl {name}\",\n    \"{name}:\",\n    \
             \"jmp qword ptr [rip + {{tbl}} + {}]\",\n    tbl = sym REAL,\n);\n",
            i * 8
        ));
    }

    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("astrolabe_proxy.rs");
    std::fs::write(&out, generated).unwrap();

    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        for name in exports {
            println!("cargo:rustc-cdylib-link-arg=/EXPORT:{name}");
        }
    } else {
        let def = std::path::Path::new(&std::env::var("OUT_DIR").unwrap())
            .join("astrolabe.def");
        std::fs::write(&def, format!("EXPORTS\n{}\n", exports.join("\n"))).unwrap();
        println!("cargo:rustc-cdylib-link-arg={}", def.display());
    }
}
