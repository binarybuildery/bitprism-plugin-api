//! The wasm side of each export: reading the input, answering, and handing back the answer or the
//! plugin's error.

use extism_pdk::{FromBytesOwned, Json, Memory, ToMemory, extism, input, output};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{Error, NamedMsgpack};

/// Answers `metadata`, in JSON so BitPrism can read `api_version` whatever else changed.
pub fn json(answer: impl Serialize) -> i32 {
    respond(Json(answer))
}

/// Answers every other export, in msgpack with field names.
pub fn msgpack<I, O>(answer: impl FnOnce(I) -> Result<O, Error>) -> i32
where
    I: DeserializeOwned,
    O: Serialize,
    NamedMsgpack<I>: FromBytesOwned,
{
    let answered = input::<NamedMsgpack<I>>()
        .map_err(|error| error.to_string())
        .and_then(|NamedMsgpack(asked)| answer(asked).map_err(|error| error.to_string()));
    match answered {
        Ok(answer) => respond(NamedMsgpack(answer)),
        Err(reason) => fail(&reason),
    }
}

fn respond(answer: impl ToMemory) -> i32 {
    match output(answer) {
        Ok(()) => 0,
        Err(error) => fail(&error.to_string()),
    }
}

/// Hands BitPrism `reason` as the call's error.
fn fail(reason: &str) -> i32 {
    if let Ok(memory) = Memory::from_bytes(reason) {
        // SAFETY: `memory` holds `reason` and stays allocated for the host to read.
        unsafe { extism::error_set(memory.offset()) };
    }
    1
}
