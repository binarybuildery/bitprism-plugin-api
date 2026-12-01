//! `info!`, `warn!`, `error!`, `debug!` and `trace!`: into BitPrism's log inside wasm, to stderr
//! outside it, as in tests.

#[cfg(target_arch = "wasm32")]
pub use extism_pdk::{debug, error, info, trace, warn};

#[cfg(not(target_arch = "wasm32"))]
pub use crate::{debug, error, info, trace, warn};

#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! __to_stderr {
    ($level:literal, $($arg:tt)+) => {
        ::std::eprintln!("{}: {}", $level, ::std::format_args!($($arg)+))
    };
}

/// Logs at info level, which BitPrism shows.
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! info {
    ($($arg:tt)+) => { $crate::__to_stderr!("info", $($arg)+) };
}

/// Logs at warn level, which BitPrism shows.
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! warn {
    ($($arg:tt)+) => { $crate::__to_stderr!("warn", $($arg)+) };
}

/// Logs at error level, which BitPrism shows.
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! error {
    ($($arg:tt)+) => { $crate::__to_stderr!("error", $($arg)+) };
}

/// Logs at debug level, which BitPrism drops.
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! debug {
    ($($arg:tt)+) => { $crate::__to_stderr!("debug", $($arg)+) };
}

/// Logs at trace level, which BitPrism drops.
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! trace {
    ($($arg:tt)+) => { $crate::__to_stderr!("trace", $($arg)+) };
}

#[cfg(test)]
mod tests;
