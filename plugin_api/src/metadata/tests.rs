use super::*;
use serde_json::json;

#[test]
fn cells_default_all_but_their_size() {
    let meta: Metadata = serde_json::from_value(json!({
        "api_version": 1,
        "name": "IPv4",
        "version": "1.0.0",
        "shown_as": { "cells": { "bits_per_cell": 32 } },
    }))
    .unwrap();
    assert_eq!(
        meta,
        Metadata::new("IPv4", "1.0.0", ShownAs::Cells(Cells::fixed(32)))
    );
    assert!(meta.variants.is_empty());
}

#[test]
fn metadata_rejects_a_misspelled_field() {
    let error = serde_json::from_value::<Metadata>(json!({
        "api_version": 1,
        "name": "IPv4",
        "version": "1.0.0",
        "shown_as": { "cells": { "bits_per_cell": 32, "sample_txt": "255.255.255.255" } },
    }))
    .unwrap_err();
    assert!(error.to_string().contains("sample_txt"), "{error}");
}

#[test]
fn alignment_and_key_parse_from_their_text_forms() {
    let meta: Metadata = serde_json::from_value(json!({
        "api_version": 1,
        "name": "IPv4",
        "version": "1.0.0",
        "shown_as": { "cells": { "bits_per_cell": 32, "alignment": "left" } },
        "key": "a",
    }))
    .unwrap();
    assert_eq!(meta.key, Some('a'));
    assert_eq!(
        meta.shown_as,
        Some(ShownAs::Cells(Cells::fixed(32).alignment(Alignment::Left)))
    );
    serde_json::from_value::<Alignment>(json!("middle")).unwrap_err();
}

#[test]
fn a_variant_defaults_all_but_its_name_and_look() {
    let meta: Metadata = serde_json::from_value(json!({
        "api_version": 1,
        "name": "Asm",
        "version": "1.0.0",
        "variants": [
            { "name": "x86 64-bit", "group": "x86", "key": "x",
              "shown_as": { "cells": { "bits_per_cell": 0, "full_width": true } } },
            { "name": "x86 64-bit graph", "shown_as": "graph" },
        ],
    }))
    .unwrap();
    assert_eq!(
        meta,
        Metadata::with_variants(
            "Asm",
            "1.0.0",
            [
                Variant::new("x86 64-bit", ShownAs::Cells(Cells::any_size().full_width()))
                    .group("x86")
                    .key('x'),
                Variant::new("x86 64-bit graph", ShownAs::Graph),
            ]
        )
    );
}

#[test]
fn a_variant_rejects_a_misspelled_field() {
    let error = serde_json::from_value::<Variant>(
        json!({ "name": "LE", "grup": "x", "shown_as": "graph" }),
    )
    .unwrap_err();
    assert!(error.to_string().contains("grup"), "{error}");
}

#[test]
fn the_builder_speaks_the_current_api() {
    assert_eq!(
        Metadata::new("A", "1", ShownAs::Text).api_version,
        API_VERSION
    );
}
