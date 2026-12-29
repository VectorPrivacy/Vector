//! Eight lanes of `f32` as a plain array: every operation is element-wise, so the compiler turns
//! each into vector instructions of whatever width the enclosing function is built for.

#[derive(Clone, Copy)]
#[repr(C, align(32))]
pub(crate) struct F8(pub [f32; 8]);

macro_rules! lanewise {
    ($trait:ident, $name:ident, $op:tt) => {
        impl std::ops::$trait for F8 {
            type Output = F8;
            #[inline(always)]
            #[allow(clippy::assign_op_pattern)]
            fn $name(mut self, other: F8) -> F8 {
                for i in 0..8 {
                    self.0[i] = self.0[i] $op other.0[i];
                }
                self
            }
        }
        impl std::ops::$trait<f32> for F8 {
            type Output = F8;
            #[inline(always)]
            #[allow(clippy::assign_op_pattern)]
            fn $name(mut self, other: f32) -> F8 {
                for i in 0..8 {
                    self.0[i] = self.0[i] $op other;
                }
                self
            }
        }
    };
}
lanewise!(Add, add, +);
lanewise!(Sub, sub, -);
lanewise!(Mul, mul, *);

// Plain loops throughout: they are inlined whatever the size of the caller, so they are built with
// the caller's instruction set.
impl F8 {
    pub const ZERO: F8 = F8([0.0; 8]);

    #[inline(always)]
    pub fn splat(v: f32) -> F8 {
        F8([v; 8])
    }

    #[inline(always)]
    pub fn load(from: &[f32]) -> F8 {
        F8(*from.first_chunk().expect("eight lanes"))
    }

    #[inline(always)]
    pub fn store(self, to: &mut [f32]) {
        *to.first_chunk_mut().expect("eight lanes") = self.0;
    }

    #[inline(always)]
    pub fn map(mut self, f: impl Fn(f32) -> f32) -> F8 {
        for i in 0..8 {
            self.0[i] = f(self.0[i]);
        }
        self
    }

    #[inline(always)]
    pub fn zip(mut self, other: F8, f: impl Fn(f32, f32) -> f32) -> F8 {
        for i in 0..8 {
            self.0[i] = f(self.0[i], other.0[i]);
        }
        self
    }

    #[inline(always)]
    pub fn abs(self) -> F8 {
        self.map(f32::abs)
    }

    #[inline(always)]
    pub fn floor(self) -> F8 {
        self.map(f32::floor)
    }

    #[inline(always)]
    pub fn sqrt(self) -> F8 {
        self.map(f32::sqrt)
    }

    #[inline(always)]
    pub fn max(self, other: F8) -> F8 {
        self.zip(other, |a, b| if a > b { a } else { b })
    }

    #[inline(always)]
    pub fn min(self, other: F8) -> F8 {
        self.zip(other, |a, b| if a < b { a } else { b })
    }

    /// One in each lane where `self` is at least `other`, zero elsewhere.
    #[inline(always)]
    pub fn at_least(self, other: F8) -> F8 {
        self.zip(other, |a, b| if a >= b { 1.0 } else { 0.0 })
    }

    /// Each lane, a whole number under 2^22 in magnitude, as an integer. Adding 1.5 * 2^23 leaves
    /// it in the mantissa: a plain addition and subtraction, where `as` also checks for overflow.
    #[inline(always)]
    pub fn whole_to_int(self, out: &mut [i32; 8]) {
        const SHIFT: f32 = 12_582_912.0;
        for i in 0..8 {
            out[i] = ((self.0[i] + SHIFT).to_bits() as i32).wrapping_sub(SHIFT.to_bits() as i32);
        }
    }

    #[inline(always)]
    pub fn sum(self) -> f32 {
        let v = self.0;
        (v[0] + v[4]) + (v[2] + v[6]) + ((v[1] + v[5]) + (v[3] + v[7]))
    }
}

#[inline(always)]
pub(crate) fn transpose(r: &[F8; 8]) -> [F8; 8] {
    let mut out = [F8::ZERO; 8];
    for i in 0..8 {
        for j in 0..8 {
            out[i].0[j] = r[j].0[i];
        }
    }
    out
}

/// The base-2 logarithm of a positive finite number, within 2e-5: quicker than the library's, and
/// the same on every machine.
#[inline(always)]
pub(crate) fn log2(x: f32) -> f32 {
    let bits = x.to_bits();
    let exponent = (bits >> 23) as i32 - 127;
    let mantissa = f32::from_bits(bits & 0x007F_FFFF | 0x3F80_0000);
    // The series of 2 atanh((m - 1) / (m + 1)), over ln 2.
    let t = (mantissa - 1.0) / (mantissa + 1.0);
    let t2 = t * t;
    exponent as f32 + t * (2.885_39 + t2 * (0.961_8 + t2 * (0.577 + t2 * 0.412_2)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn whole_numbers_convert_exactly() {
        for start in [-32767i32, -5000, -4, 0, 1, 32760] {
            let v = super::F8(std::array::from_fn(|i| (start + i as i32) as f32));
            let mut out = [0; 8];
            v.whole_to_int(&mut out);
            assert_eq!(out, std::array::from_fn(|i| start + i as i32));
        }
    }

    #[test]
    fn logarithms_are_close() {
        for i in 1..100_000 {
            let x = i as f32 * 0.37;
            assert!((super::log2(x) - x.log2()).abs() < 3e-5, "{x}");
        }
    }
}
