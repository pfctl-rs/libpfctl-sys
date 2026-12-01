use std::env;
use std::path::PathBuf;

fn main() {
    let include_dir = env::var("PFCTL_INCLUDE_DIR").unwrap_or_else(|_| "/usr/local/include".into());
    let lib_dir = env::var("PFCTL_LIB_DIR").unwrap_or_else(|_| "/usr/local/lib".into());
    let header = PathBuf::from(&include_dir).join("libpfctl.h");

    println!("cargo:rerun-if-changed={}", header.display());
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-env-changed=PFCTL_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=PFCTL_LIB_DIR");
    println!("cargo:rustc-link-search=native={lib_dir}");
    println!("cargo:rustc-link-lib=dylib=pfctl");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg(format!("-I{include_dir}"))
        .allowlist_function("pfctl_.*")
        .allowlist_type("pfctl_.*")
        .allowlist_type("pfioc_.*")
        .allowlist_type("pfr_.*")
        .allowlist_var("DIOC.*")
        .allowlist_var("LIBPFCTL_DIOC.*")
        .allowlist_var("PF.*")
        .allowlist_var("MAXPATHLEN")
        .allowlist_var("IFNAMSIZ")
        .generate()
        .expect("failed to generate libpfctl bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("failed to write libpfctl bindings");
}
