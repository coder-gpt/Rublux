//! Desktop preview of the Android app.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::var_os("RUBLUX_DATA_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("rublux"));
    rublux::run(dir)
}
