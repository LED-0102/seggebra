use seggebra::prelude::*;

type Spec = SumAdd<i64>;

#[test]
fn test_combined_consistency() {
    let mut arr = vec![1, 2, 3, 4, 5];

    let mut seg = SegTree::<Spec>::build(&arr);
    let mut lazy = LazySegTree::<Spec>::build(&arr);

    // a[2] = 10
    let delta = 10 - arr[2];
    arr[2] = 10;

    seg.point_update(2, 10);
    lazy.range_update(2, 3, delta);

    // a[0] = 5
    let delta = 5 - arr[0];
    arr[0] = 5;

    seg.point_update(0, 5);
    lazy.range_update(0, 1, delta);

    let seg_vals: Vec<_> =
        (0..arr.len())
            .map(|i| seg.range_query(i, i + 1))
            .collect();

    let lazy_vals: Vec<_> =
        (0..arr.len())
            .map(|i| lazy.get(i))
            .collect();

    assert_eq!(seg_vals, arr);
    assert_eq!(lazy_vals, arr);
}