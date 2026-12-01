use super::*;
use serde_json::json;

#[test]
fn metadata_defaults_the_optional_fields() {
    let meta: Metadata = serde_json::from_value(json!({
        "api_version": 5,
        "name": "IPv4",
        "version": "1.0.0",
        "bits_per_cell": 32,
    }))
    .unwrap();
    assert_eq!(meta.sample_text, None);
    assert!(!meta.full_width);
    assert_eq!(meta.key, None);
    assert_eq!(meta.alignment, Alignment::Center);
    assert!(meta.variants.is_empty());
}

#[test]
fn metadata_rejects_a_misspelled_field() {
    let error = serde_json::from_value::<Metadata>(json!({
        "api_version": 5,
        "name": "IPv4",
        "version": "1.0.0",
        "bits_per_cell": 32,
        "sample_txt": "255.255.255.255",
    }))
    .unwrap_err();
    assert!(error.to_string().contains("sample_txt"), "{error}");
}

#[test]
fn alignment_and_key_parse_from_their_text_forms() {
    let meta: Metadata = serde_json::from_value(json!({
        "api_version": 5,
        "name": "IPv4",
        "version": "1.0.0",
        "bits_per_cell": 32,
        "key": "a",
        "alignment": "left",
    }))
    .unwrap();
    assert_eq!(meta.key, Some('a'));
    assert_eq!(meta.alignment, Alignment::Left);
    serde_json::from_value::<Alignment>(json!("middle")).unwrap_err();
}

#[test]
fn a_variant_defaults_all_but_its_name() {
    let meta: Metadata = serde_json::from_value(json!({
        "api_version": 5,
        "name": "Asm",
        "version": "1.0.0",
        "bits_per_cell": 0,
        "variants": [
            { "name": "x86 64-bit", "group": "x86", "key": "x" },
            { "name": "ARM (LE)", "bits_per_cell": 32 },
            { "name": "x86 64-bit graph", "shown_as": "graph" },
        ],
    }))
    .unwrap();
    assert_eq!(
        meta.variants,
        [
            Variant {
                group: Some("x86".to_owned()),
                key: Some('x'),
                ..Variant::new("x86 64-bit")
            },
            Variant {
                bits_per_cell: Some(32),
                ..Variant::new("ARM (LE)")
            },
            Variant {
                shown_as: ShownAs::Graph,
                ..Variant::new("x86 64-bit graph")
            },
        ]
    );
}

#[test]
fn a_variant_rejects_a_misspelled_field() {
    let error =
        serde_json::from_value::<Variant>(json!({ "name": "LE", "grup": "x" })).unwrap_err();
    assert!(error.to_string().contains("grup"), "{error}");
}
