use crate::spec::{LazySegTreeSpec, SegTreeSpec};
use num_traits::{FromPrimitive, Zero};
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

    #[inline(always)]
    fn identity() -> T {
        T::zero()
    }

    #[inline(always)]
    fn combine(a: T, b: T) -> T {
        a + b
    }
}

impl<T> LazySegTreeSpec for SumAdd<T>
where
    T: Copy
        + Zero
        + Add<Output = T>
        + Mul<Output = T>
        + FromPrimitive,
{
    type Update = T;

    #[inline(always)]
    fn apply(
        update: T,
        value: T,
        len: usize,
    ) -> T {
        value
            + update
                * T::from_usize(len)
                    .expect("failed to convert segment length")
    }

    #[inline(always)]
    fn compose(
        new: T,
        old: T,
    ) -> T {
        old + new
    }

    #[inline(always)]
    fn update_identity() -> T {
        T::zero()
    }
}