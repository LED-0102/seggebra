use seggebra::prelude::*;

type Spec = SumAdd<i64>;

#[test]
fn test_combined_consistency() {
    let arr = vec![1, 2, 3, 4, 5];

    let mut seg = SegTree::<Spec>::build(&arr);
    let mut lazy = LazySegTree::<Spec>::build(&arr);

    seg.point_apply(2, 10);
    lazy.range_update(2, 3, 10);

    seg.point_apply(0, 5);
    lazy.range_update(0, 1, 5);

    let seg_vals: Vec<_> = (0..5).map(|i| seg.range_query(i, i + 1)).collect();
    let lazy_vals: Vec<_> = (0..5).map(|i| lazy.point_query(i)).collect();

    assert_eq!(seg_vals, lazy_vals);
}