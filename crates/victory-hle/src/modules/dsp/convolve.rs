//! The DSP's convolution, computed on the CPU.
//!
//! The title hands over each impulse response already in the coprocessor's
//! layout. Read from the responses the retail title passes to `XDspActivate`
//! (every block below checked against its neighbours): blocks of 2048 floats, each
//! the unscaled 2048-point FFT of a 2048-sample window of the response that
//! starts one block (1024 samples) before that block's own 1024 samples
//! (window k covers samples (k-1)*1024 .. (k+1)*1024, zeros before 0). The
//! bins are interleaved re/im, 0 to 1023 in natural order; bin 0's imaginary
//! slot is 0 (the Nyquist bin is not kept). A last block that starts with
//! the word 0xFFFFACE1 holds the hardware's schedule and is not response data.
//!
//! With windows like that, an input block zero-padded to 2048 samples and
//! multiplied with window k gives, in the second half of the inverse FFT,
//! that block's part of the output k blocks later: each output block is the
//! second half of IFFT(sum over k of X[t-k] * H[k]) / 2048. How the hardware
//! scales its result is not known; `dsp::GAIN` makes up for it.

const N: usize = 2048;
pub(super) const B: usize = 1024;
const TRAILER: u32 = 0xFFFF_ACE1;

/// A complex radix-2 FFT of 2048 points with contiguous per-stage twiddle tables.
struct Fft {
    stage_cos: Vec<Vec<f32>>,
    stage_sin_fwd: Vec<Vec<f32>>,
    stage_sin_inv: Vec<Vec<f32>>,
    rev: Vec<u16>,
}

fn fft() -> &'static Fft {
    static FFT: std::sync::OnceLock<Fft> = std::sync::OnceLock::new();
    FFT.get_or_init(|| {
        let bits = N.trailing_zeros();
        let rev = (0..N).map(|i| (i.reverse_bits() >> (usize::BITS - bits)) as u16).collect();
        let mut stage_cos = Vec::with_capacity(bits as usize);
        let mut stage_sin_fwd = Vec::with_capacity(bits as usize);
        let mut stage_sin_inv = Vec::with_capacity(bits as usize);
        let mut len = 2usize;
        while len <= N {
            let half = len / 2;
            let mut cos = Vec::with_capacity(half);
            let mut sin_fwd = Vec::with_capacity(half);
            let mut sin_inv = Vec::with_capacity(half);
            for k in 0..half {
                let a = -2.0 * std::f64::consts::PI * k as f64 / len as f64;
                let s = a.sin() as f32;
                cos.push(a.cos() as f32);
                sin_fwd.push(s);
                sin_inv.push(-s);
            }
            stage_cos.push(cos);
            stage_sin_fwd.push(sin_fwd);
            stage_sin_inv.push(sin_inv);
            len *= 2;
        }
        Fft {
            stage_cos,
            stage_sin_fwd,
            stage_sin_inv,
            rev,
        }
    })
}

impl Fft {
    /// In place; `inverse` flips the sign of the exponent and does not scale.
    fn run(&self, re: &mut [f32; N], im: &mut [f32; N], inverse: bool) {
        for i in 0..N {
            let j = self.rev[i] as usize;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        // Stage 0 (len = 2, half = 1): twiddle is always (1, 0).
        for start in (0..N).step_by(2) {
            let (ar, ai) = (re[start], im[start]);
            let (br, bi) = (re[start + 1], im[start + 1]);
            re[start] = ar + br;
            im[start] = ai + bi;
            re[start + 1] = ar - br;
            im[start + 1] = ai - bi;
        }
        // Stage 1 (len = 4, half = 2): twiddles are (1, 0) and (0, +-1).
        let sign = if inverse { 1.0f32 } else { -1.0f32 };
        for start in (0..N).step_by(4) {
            let (a0r, a0i) = (re[start], im[start]);
            let (b0r, b0i) = (re[start + 2], im[start + 2]);
            re[start] = a0r + b0r;
            im[start] = a0i + b0i;
            re[start + 2] = a0r - b0r;
            im[start + 2] = a0i - b0i;

            let (a1r, a1i) = (re[start + 1], im[start + 1]);
            let (b1r, b1i) = (re[start + 3], im[start + 3]);
            // (b1r + i*b1i) * (0 + i*sign) = (-b1i*sign) + i*(b1r*sign)
            let (tr, ti) = (-b1i * sign, b1r * sign);
            re[start + 1] = a1r + tr;
            im[start + 1] = a1i + ti;
            re[start + 3] = a1r - tr;
            im[start + 3] = a1i - ti;
        }
        let stage_sin = if inverse { &self.stage_sin_inv } else { &self.stage_sin_fwd };
        // Stage 2 (len = 8, half = 4): scalar loop.
        {
            let w_cos = &self.stage_cos[2];
            let w_sin = &stage_sin[2];
            for start in (0..N).step_by(8) {
                for k in 0..4 {
                    let (wr, wi) = (w_cos[k], w_sin[k]);
                    let (a, b) = (start + k, start + k + 4);
                    let (br, bi) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                    re[b] = re[a] - br;
                    im[b] = im[a] - bi;
                    re[a] += br;
                    im[a] += bi;
                }
            }
        }
        #[cfg(target_arch = "x86_64")]
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            // SAFETY: feature check above guarantees AVX2 + FMA support.
            unsafe { self.run_stages_avx2(re, im, stage_sin) };
            return;
        }
        self.run_stages_scalar(re, im, stage_sin);
    }

    fn run_stages_scalar(&self, re: &mut [f32; N], im: &mut [f32; N], stage_sin: &[Vec<f32>]) {
        for stage in 3..self.stage_cos.len() {
            let half = 1usize << stage;
            let len = half * 2;
            let w_cos = &self.stage_cos[stage];
            let w_sin = &stage_sin[stage];
            for start in (0..N).step_by(len) {
                for k in 0..half {
                    let (wr, wi) = (w_cos[k], w_sin[k]);
                    let (a, b) = (start + k, start + k + half);
                    let (br, bi) = (re[b] * wr - im[b] * wi, re[b] * wi + im[b] * wr);
                    re[b] = re[a] - br;
                    im[b] = im[a] - bi;
                    re[a] += br;
                    im[a] += bi;
                }
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn run_stages_avx2(&self, re: &mut [f32; N], im: &mut [f32; N], stage_sin: &[Vec<f32>]) {
        use std::arch::x86_64::*;

        let re_ptr = re.as_mut_ptr();
        let im_ptr = im.as_mut_ptr();
        for stage in 3..self.stage_cos.len() {
            let half = 1usize << stage;
            let len = half * 2;
            let cos_ptr = self.stage_cos[stage].as_ptr();
            let sin_ptr = stage_sin[stage].as_ptr();
            for start in (0..N).step_by(len) {
                let mut k = 0usize;
                while k < half {
                    let a = start + k;
                    let b = a + half;
                    // SAFETY: `half >= 8` is a power of two, `k` steps by 8 within `0..half`,
                    // and `b + 8 <= start + len <= N`.
                    unsafe {
                        let ar = _mm256_loadu_ps(re_ptr.add(a));
                        let ai = _mm256_loadu_ps(im_ptr.add(a));
                        let br = _mm256_loadu_ps(re_ptr.add(b));
                        let bi = _mm256_loadu_ps(im_ptr.add(b));
                        let wr = _mm256_loadu_ps(cos_ptr.add(k));
                        let wi = _mm256_loadu_ps(sin_ptr.add(k));
                        let tr = _mm256_fnmadd_ps(bi, wi, _mm256_mul_ps(br, wr));
                        let ti = _mm256_fmadd_ps(bi, wr, _mm256_mul_ps(br, wi));
                        _mm256_storeu_ps(re_ptr.add(a), _mm256_add_ps(ar, tr));
                        _mm256_storeu_ps(im_ptr.add(a), _mm256_add_ps(ai, ti));
                        _mm256_storeu_ps(re_ptr.add(b), _mm256_sub_ps(ar, tr));
                        _mm256_storeu_ps(im_ptr.add(b), _mm256_sub_ps(ai, ti));
                    }
                    k += 8;
                }
            }
        }
    }
}

#[inline]
fn accumulate_spectrum(yr: &mut [f32; N], yi: &mut [f32; N], xr: &[f32], xi: &[f32], hr: &[f32], hi: &[f32]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
        // SAFETY: feature check above guarantees AVX2 + FMA, and all slices have length >= B (1024).
        unsafe { accumulate_spectrum_avx2(yr, yi, xr, xi, hr, hi) };
        return;
    }
    for bin in 0..B {
        yr[bin] += xr[bin] * hr[bin] - xi[bin] * hi[bin];
        yi[bin] += xr[bin] * hi[bin] + xi[bin] * hr[bin];
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn accumulate_spectrum_avx2(yr: &mut [f32; N], yi: &mut [f32; N], xr: &[f32], xi: &[f32], hr: &[f32], hi: &[f32]) {
    use std::arch::x86_64::*;

    debug_assert!(xr.len() >= B && xi.len() >= B && hr.len() >= B && hi.len() >= B);
    let yr_ptr = yr.as_mut_ptr();
    let yi_ptr = yi.as_mut_ptr();
    let xr_ptr = xr.as_ptr();
    let xi_ptr = xi.as_ptr();
    let hr_ptr = hr.as_ptr();
    let hi_ptr = hi.as_ptr();
    let mut bin = 0usize;
    while bin < B {
        // SAFETY: `B == 1024` is a multiple of 16 and all slices have length >= B.
        unsafe {
            let xr0 = _mm256_loadu_ps(xr_ptr.add(bin));
            let xi0 = _mm256_loadu_ps(xi_ptr.add(bin));
            let hr0 = _mm256_loadu_ps(hr_ptr.add(bin));
            let hi0 = _mm256_loadu_ps(hi_ptr.add(bin));
            let yr0 = _mm256_loadu_ps(yr_ptr.add(bin));
            let yi0 = _mm256_loadu_ps(yi_ptr.add(bin));

            let xr1 = _mm256_loadu_ps(xr_ptr.add(bin + 8));
            let xi1 = _mm256_loadu_ps(xi_ptr.add(bin + 8));
            let hr1 = _mm256_loadu_ps(hr_ptr.add(bin + 8));
            let hi1 = _mm256_loadu_ps(hi_ptr.add(bin + 8));
            let yr1 = _mm256_loadu_ps(yr_ptr.add(bin + 8));
            let yi1 = _mm256_loadu_ps(yi_ptr.add(bin + 8));

            let nr0 = _mm256_fnmadd_ps(xi0, hi0, _mm256_fmadd_ps(xr0, hr0, yr0));
            let ni0 = _mm256_fmadd_ps(xi0, hr0, _mm256_fmadd_ps(xr0, hi0, yi0));
            let nr1 = _mm256_fnmadd_ps(xi1, hi1, _mm256_fmadd_ps(xr1, hr1, yr1));
            let ni1 = _mm256_fmadd_ps(xi1, hr1, _mm256_fmadd_ps(xr1, hi1, yi1));

            _mm256_storeu_ps(yr_ptr.add(bin), nr0);
            _mm256_storeu_ps(yi_ptr.add(bin), ni0);
            _mm256_storeu_ps(yr_ptr.add(bin + 8), nr1);
            _mm256_storeu_ps(yi_ptr.add(bin + 8), ni1);
        }
        bin += 16;
    }
}

/// One mono convolution stream's state.
pub(super) struct Convolver {
    /// The response's windows: `parts` blocks of 1024 bins, split re/im.
    h_re: Vec<f32>,
    h_im: Vec<f32>,
    parts: usize,
    /// The last `parts` input spectra, a ring; `head` is the newest.
    x_re: Vec<f32>,
    x_im: Vec<f32>,
    head: usize,
    /// Input blocks in a row that were silent: once the ring holds only
    /// silence, the output is silence without any arithmetic.
    quiet: usize,
}

impl Convolver {
    /// `None` when the response is not in the layout described above.
    pub(super) fn new(ir: &[f32]) -> Option<Self> {
        if ir.is_empty() || !ir.len().is_multiple_of(N) {
            return None;
        }
        let mut blocks = ir.len() / N;
        if ir[(blocks - 1) * N].to_bits() == TRAILER {
            blocks -= 1;
        }
        // trailing windows of zeros add nothing
        while blocks > 0 && ir[(blocks - 1) * N..blocks * N].iter().all(|&v| v == 0.0) {
            blocks -= 1;
        }
        let parts = blocks.max(1);
        let mut h_re = vec![0f32; parts * B];
        let mut h_im = vec![0f32; parts * B];
        for k in 0..blocks {
            let block = &ir[k * N..(k + 1) * N];
            for bin in 0..B {
                let (r, i) = (block[2 * bin], block[2 * bin + 1]);
                // a non-finite value is not response data; leave it out
                h_re[k * B + bin] = if r.is_finite() { r } else { 0.0 };
                h_im[k * B + bin] = if i.is_finite() { i } else { 0.0 };
            }
        }
        Some(Self {
            h_re,
            h_im,
            parts,
            x_re: vec![0f32; parts * B],
            x_im: vec![0f32; parts * B],
            head: 0,
            quiet: usize::MAX,
        })
    }

    /// One block: 1024 input samples in, 1024 output samples out, times `gain`.
    pub(super) fn process(&mut self, input: &[f32], output: &mut [f32], gain: f32) {
        let silent = input.iter().all(|&v| v == 0.0 || !v.is_finite());
        self.quiet = if silent { self.quiet.saturating_add(1) } else { 0 };
        self.head = (self.head + 1) % self.parts;
        let slot = self.head * B;
        if silent {
            self.x_re[slot..slot + B].fill(0.0);
            self.x_im[slot..slot + B].fill(0.0);
            if self.quiet >= self.parts {
                output.fill(0.0);
                return;
            }
        } else {
            let mut re = [0f32; N];
            let mut im = [0f32; N];
            for (r, &v) in re.iter_mut().zip(input) {
                *r = if v.is_finite() { v } else { 0.0 };
            }
            fft().run(&mut re, &mut im, false);
            self.x_re[slot..slot + B].copy_from_slice(&re[..B]);
            self.x_im[slot..slot + B].copy_from_slice(&im[..B]);
        }
        // sum over k of X[t-k] * H[k]
        let mut yr = [0f32; N];
        let mut yi = [0f32; N];
        for k in 0..self.parts {
            let x = ((self.head + self.parts - k) % self.parts) * B;
            let h = k * B;
            let (xr, xi) = (&self.x_re[x..x + B], &self.x_im[x..x + B]);
            let (hr, hi) = (&self.h_re[h..h + B], &self.h_im[h..h + B]);
            accumulate_spectrum(&mut yr, &mut yi, xr, xi, hr, hi);
        }
        // the spectrum of a real signal: the upper half mirrors the lower (Nyquist bin stays 0)
        for bin in 1..B {
            yr[N - bin] = yr[bin];
            yi[N - bin] = -yi[bin];
        }
        yi[0] = 0.0;
        fft().run(&mut yr, &mut yi, true);
        let scale = gain / N as f32;
        for (o, &v) in output.iter_mut().zip(&yr[B..]) {
            *o = v * scale;
        }
    }
}

/// Builds a response in the hardware layout from time-domain samples, as
/// the title's responses were found to be laid out.
#[cfg(test)]
pub(super) fn layout(ir: &[f32]) -> Vec<f32> {
    // one window more than the response has blocks: its first half holds the last block
    let blocks = ir.len().div_ceil(B) + 1;
    let mut out = vec![0f32; (blocks + 1) * N];
    for k in 0..blocks {
        let mut re = [0f32; N];
        let mut im = [0f32; N];
        for (i, r) in re.iter_mut().enumerate() {
            let t = (k * B + i) as isize - B as isize;
            if t >= 0 && (t as usize) < ir.len() {
                *r = ir[t as usize];
            }
        }
        fft().run(&mut re, &mut im, false);
        for bin in 0..B {
            out[k * N + 2 * bin] = re[bin];
            out[k * N + 2 * bin + 1] = if bin == 0 { 0.0 } else { im[bin] };
        }
    }
    out[blocks * N] = f32::from_bits(TRAILER);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_a_direct_convolution_across_blocks() {
        let ir: Vec<f32> = (0..2500).map(|i| ((i * 37 % 101) as f32 - 50.0) / 400.0 * (-(i as f32) / 900.0).exp()).collect();
        let mut c = Convolver::new(&layout(&ir)).unwrap();
        let input: Vec<f32> = (0..B * 5).map(|i| ((i * 13 % 29) as f32 - 14.0) / 20.0).collect();
        let mut got = vec![0f32; B * 5];
        for (i, o) in input.chunks(B).zip(got.chunks_mut(B)) {
            c.process(i, o, 1.0);
        }
        for n in 0..B * 5 {
            let want: f32 = (0..=n).filter(|&m| n - m < ir.len()).map(|m| input[m] * ir[n - m]).sum();
            assert!((got[n] - want).abs() < 2e-3, "sample {n}: {} vs {want}", got[n]);
        }
    }

    #[test]
    fn a_silent_ring_gives_silence() {
        let mut c = Convolver::new(&layout(&[1.0, 0.5])).unwrap();
        let mut out = vec![1f32; B];
        for _ in 0..4 {
            c.process(&[0.0; B], &mut out, 1.0);
        }
        assert!(out.iter().all(|&v| v == 0.0));
    }
}
