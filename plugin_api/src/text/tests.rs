use super::*;
use serde_json::json;

#[test]
fn lines_name_their_kind_and_spans_keep_the_default_color_unless_told() {
    let output: TextOutput =
        serde_json::from_value(json!({ "lines": [{ "spans": [{ "text": "hi" }] }] })).unwrap();
    assert_eq!(output, TextOutput::Lines(vec![TextLine::new("hi", None)]));
    let invalid: TextOutput =
        serde_json::from_value(json!({ "invalid": { "reason": "no" } })).unwrap();
    assert_eq!(
        invalid,
        TextOutput::Invalid {
            reason: "no".to_owned()
        }
    );
}
