//! A radix-2 fast Fourier transform.

use std::f32::consts::TAU;

/// Transforms of one size, a power of two, with its twiddles and bit-reversed order worked out
/// once.
pub struct Fft {
    size: usize,
    /// `e^(-2πik/size)` for `k` below `size / 2`.
    twiddles: Vec<(f32, f32)>,
    reversed: Vec<usize>,
}

impl Fft {
    #[must_use]
    pub fn new(size: usize) -> Self {
        assert!(size.is_power_of_two(), "{size} is not a power of two");
        let bits = size.trailing_zeros();
        let twiddles = (0..size / 2)
            .map(|k| {
                let angle = -TAU * k as f32 / size as f32;
                (angle.cos(), angle.sin())
            })
            .collect();
        let reversed = (0..size)
            .map(|index| {
                index
                    .reverse_bits()
                    .checked_shr(usize::BITS - bits)
                    .unwrap_or(0)
            })
            .collect();
        Self {
            size,
            twiddles,
            reversed,
        }
    }

    /// The discrete Fourier transform of `real` and `imaginary`, in place: `X[k] = Σ x[n]
    /// e^(-2πikn/N)`.
    pub fn transform(&self, real: &mut [f32], imaginary: &mut [f32]) {
        assert_eq!(real.len(), self.size);
        assert_eq!(imaginary.len(), self.size);
        for (index, &other) in self.reversed.iter().enumerate() {
            if index < other {
                real.swap(index, other);
                imaginary.swap(index, other);
            }
        }
        let mut half = 1;
        while half < self.size {
            let stride = self.size / (2 * half);
            for start in (0..self.size).step_by(2 * half) {
                for k in 0..half {
                    let (cos, sin) = self.twiddles[k * stride];
                    let (even, odd) = (start + k, start + k + half);
                    let odd_real = real[odd] * cos - imaginary[odd] * sin;
                    let odd_imaginary = real[odd] * sin + imaginary[odd] * cos;
                    real[odd] = real[even] - odd_real;
                    imaginary[odd] = imaginary[even] - odd_imaginary;
                    real[even] += odd_real;
                    imaginary[even] += odd_imaginary;
                }
            }
            half *= 2;
        }
    }
}
