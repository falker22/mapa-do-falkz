//! Downloads and checksums: Windows' own means there ([`windows`]), rustls elsewhere ([`other`]).
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(not(windows))]
mod other;
#[cfg(not(windows))]
pub use other::*;
