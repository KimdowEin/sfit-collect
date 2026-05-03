use std::env;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let native_dir = manifest_dir.join("native");
    let cpp_dir = manifest_dir.join("cpp");

    cc::Build::new()
        .cpp(true)
        .file(cpp_dir.join("wrapper.cpp"))
        .include(&cpp_dir)
        .compile("datacollect_wrapper");

    println!("cargo:rerun-if-changed=cpp/wrapper.cpp");
    println!("cargo:rerun-if-changed=cpp/DataCollect.h");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();

    let (search_dir, lib_name) = match (target_os.as_str(), target_arch.as_str()) {
        ("linux", _) => (native_dir.clone(), "LinuxDataCollect"),
        ("windows", "x86_64") => (native_dir.join("win64"), "WinDataCollect"),
        ("windows", "x86") => (native_dir.join("win32"), "WinDataCollect"),
        (os, arch) => panic!("unsupported target: {os}-{arch}"),
    };

    println!("cargo:rustc-link-search=native={}", search_dir.display());
    println!("cargo:rustc-link-lib=dylib={lib_name}");

    if target_os == "linux" {
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", search_dir.display());
    }
}
