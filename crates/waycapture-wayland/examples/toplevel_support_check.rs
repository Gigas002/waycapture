//! Checks whether the active Wayland compositor supports toplevel capture.

use waycapture_wayland::CaptureConnection;
fn main() {
    let capture_conn = CaptureConnection::new().unwrap();

    println!(
        "toplevel image copy supported: {}",
        capture_conn.toplevel_capture_support()
    );
}
