//! `info!`, `warn!`, `error!`, `debug!` and `trace!`: into BitPrism's log inside wasm, to stderr
//! outside it, as in tests.

#[cfg(target_arch = "wasm32")]
pub use extism_pdk::{debug, error, info, trace, warn};

#[cfg(not(target_arch = "wasm32"))]
pub use crate::{
    __log_debug as debug, __log_error as error, __log_info as info, __log_trace as trace,
    __log_warn as warn,
};

#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! __to_stderr {
    ($level:literal, $($arg:tt)+) => {
        ::std::eprintln!("{}: {}", $level, ::std::format_args!($($arg)+))
    };
}

/// Logs at info level, which BitPrism shows.
#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! __log_info {
    ($($arg:tt)+) => { $crate::__to_stderr!("info", $($arg)+) };
}

/// Logs at warn level, which BitPrism shows.
#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! __log_warn {
    ($($arg:tt)+) => { $crate::__to_stderr!("warn", $($arg)+) };
}

/// Logs at error level, which BitPrism shows.
#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! __log_error {
    ($($arg:tt)+) => { $crate::__to_stderr!("error", $($arg)+) };
}

/// Logs at debug level, which BitPrism drops.
#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! __log_debug {
    ($($arg:tt)+) => { $crate::__to_stderr!("debug", $($arg)+) };
}

/// Logs at trace level, which BitPrism drops.
#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
#[macro_export]
macro_rules! __log_trace {
    ($($arg:tt)+) => { $crate::__to_stderr!("trace", $($arg)+) };
}

#[cfg(test)]
mod tests;
