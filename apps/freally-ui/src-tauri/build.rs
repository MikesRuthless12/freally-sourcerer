fn main() {
    // The report key a release build carries (`report.rs`, `option_env!`):
    // a build with one and a build without are different builds.
    println!("cargo:rerun-if-env-changed=FREALLY_REPORT_KEY");
    tauri_build::build();
}
