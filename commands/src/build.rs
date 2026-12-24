fn main() {
    println!("cargo::rerun-if-changed=startup.cpp");
    println!("cargo::rerun-if-changed=astralia_build.hpp");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .file("startup.cpp")
        .compile("startup");
}
