use std::process::Command;
fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    assert!(
        Command::new("cc")
            .args([
                "-O3",
                "-std=c11",
                "-fPIC",
                "-c",
                "sqlite_pair.c",
                "-o",
                &format!("{out}/sqlite_pair.o")
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new("ar")
            .args([
                "crs",
                &format!("{out}/libcont100sqlite.a"),
                &format!("{out}/sqlite_pair.o")
            ])
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=cont100sqlite");
    println!("cargo:rustc-link-lib=dylib=sqlite3");
    println!("cargo:rerun-if-changed=sqlite_pair.c");
}
