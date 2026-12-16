//! Linux shim for the video thumbnail helper (issue 2): it decodes on the
//! graphics card through D3D11, which Linux does not have. The argument is
//! still recognised so the entry point exits quietly; the parent then
//! simply gets no thumbnail from this route.

pub const ARG: &str = "--thumb-helper";

pub fn is_arg(first: Option<&str>) -> bool {
    first == Some(ARG)
}

pub fn run() -> i32 {
    0
}
