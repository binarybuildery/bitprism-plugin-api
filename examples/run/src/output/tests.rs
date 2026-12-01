use super::{MAX_BYTES, Output, Stream};

#[test]
fn writes_to_one_stream_join() {
    let mut output = Output::default();
    output.write(Stream::Out, b"Hello, ");
    output.write(Stream::Out, b"world!\n");
    output.write(Stream::Err, b"oops\n");
    assert_eq!(
        output.chunks,
        vec![
            (Stream::Out, b"Hello, world!\n".to_vec()),
            (Stream::Err, b"oops\n".to_vec()),
        ]
    );
    assert!(!output.truncated);
}

#[test]
fn output_past_the_limit_is_dropped() {
    let mut output = Output::default();
    output.write(Stream::Out, &vec![b'x'; MAX_BYTES - 1]);
    output.write(Stream::Out, b"yz");
    output.write(Stream::Err, b"!");
    assert_eq!(output.chunks.len(), 1);
    assert_eq!(output.chunks[0].1.len(), MAX_BYTES);
    assert!(output.truncated);
}
