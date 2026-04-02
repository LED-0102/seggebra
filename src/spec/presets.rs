use crate::spec::SegTreeSpec;
use num_traits::{Zero, FromPrimitive};
use std::marker::PhantomData;
use std::ops::{Add, Mul};

pub struct SumAdd<T>(PhantomData<T>);

impl<T> SegTreeSpec for SumAdd<T>
where
    T: Copy
        + Zero
        + Add<Output = T>
        + Mul<Output = T>
        + FromPrimitive,
{
    type Value = T;
    type Update = T;

    #[inline(always)]
    fn identity() -> T {
        T::zero()
    }

    #[inline(always)]
    fn combine(a: T, b: T) -> T {
        a + b
    }

    #[inline(always)]
    fn apply(update: T, value: T, len: usize) -> T {
        let len_t = T::from_usize(len).expect("conversion failed");
        value + update * len_t
    }

    #[inline(always)]
    fn compose(new: T, old: T) -> T {
        new + old
    }

    #[inline(always)]
    fn update_identity() -> T {
        T::zero()
    }
}