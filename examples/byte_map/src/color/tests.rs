use super::*;

#[test]
fn counting_afresh_and_sliding_agree() {
    let bytes: Vec<u8> = (0_u32..10_000)
        .map(|index| (index.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    let len = bytes.len() as u64;
    for (per_pixel, window) in [(64, 64), (100, 100), (1, 64), (7, 64)] {
        let c_log_c = c_log_c(window);
        let counted = counted(&bytes, windows(len, per_pixel, window), &c_log_c);
        let slid = slid(&bytes, windows(len, per_pixel, window), &c_log_c);
        assert_eq!(counted.len(), slid.len());
        for ((n_a, sum_a), (n_b, sum_b)) in counted.iter().zip(&slid) {
            assert_eq!(n_a, n_b);
            assert!((sum_a - sum_b).abs() < 1e-6, "{per_pixel} {window}");
        }
    }
}
