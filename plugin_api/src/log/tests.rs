#[test]
fn every_level_takes_format_arguments() {
    let value = 7;
    crate::log::info!("info {value}");
    crate::log::warn!("warn {}", value);
    crate::log::error!("error");
    crate::log::debug!("debug {value:#x}");
    crate::log::trace!("trace");
}
