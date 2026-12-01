//! The encoding of every export but `metadata`: msgpack with field names, unlike Extism's
//! positional `Msgpack`. A reader skips fields it doesn't know and defaults optional ones it
//! misses, so payloads can grow without breaking plugins built against an older version.

extism_convert::encoding!(pub NamedMsgpack, rmp_serde::to_vec_named, rmp_serde::from_slice);

#[cfg(test)]
mod tests;
