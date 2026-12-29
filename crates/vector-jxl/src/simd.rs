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
            fn $name(self, other: F8) -> F8 {
                F8(std::array::from_fn(|i| self.0[i] $op other.0[i]))
            }
        }
        impl std::ops::$trait<f32> for F8 {
            type Output = F8;
            #[inline(always)]
            fn $name(self, other: f32) -> F8 {
                F8(std::array::from_fn(|i| self.0[i] $op other))
            }
        }
    };
}
lanewise!(Add, add, +);
lanewise!(Sub, sub, -);
lanewise!(Mul, mul, *);

impl F8 {
    #[inline(always)]
    pub fn load(from: &[f32]) -> F8 {
        F8(from[..8].try_into().expect("eight lanes"))
    }

    #[inline(always)]
    pub fn store(self, to: &mut [f32]) {
        to[..8].copy_from_slice(&self.0);
    }
}

#[inline(always)]
pub(crate) fn transpose(r: &[F8; 8]) -> [F8; 8] {
    std::array::from_fn(|i| F8(std::array::from_fn(|j| r[j].0[i])))
}
