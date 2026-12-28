use embed_manifest::manifest::{ActiveCodePage, DpiAwareness};
use embed_manifest::{embed_manifest, new_manifest};

/// Tells Windows: no administrator rights, sharp on every monitor, modern controls.
fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest(new_manifest("Unbreakables").active_code_page(ActiveCodePage::Utf8).dpi_awareness(DpiAwareness::PerMonitorV2)).expect("manifest");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
