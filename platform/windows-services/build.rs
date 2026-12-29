//! Rebuild the service crate when release identity changes, even if Cargo cached its dependencies.

fn main() {
    for name in [
        "NALAR_BUILD_COMMIT",
        "NALAR_BUILD_DATE",
        "NALAR_BUILD_RUN_ID",
        "NALAR_BUILD_RUN_ATTEMPT",
        "NALAR_BUILD_CHANNEL",
        "NALAR_BUILD_TARGET",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }
}
