use seggebra::prelude::*;

type Spec = SumAdd<i64>;

#[test]
fn test_rupq_basic() {
    let mut seg = LazySegTree::<Spec>::build(&vec![0; 5]);

    seg.range_update(1, 4, 5);

    let res: Vec<_> = (0..5).map(|i| seg.point_query(i)).collect();

    assert_eq!(res, vec![0, 5, 5, 5, 0]);
}

#[test]
fn test_rupq_overlapping_updates() {
    let mut seg = LazySegTree::<Spec>::build(&vec![0; 5]);

    seg.range_update(0, 3, 2);
    seg.range_update(1, 5, 3);

    let res: Vec<_> = (0..5).map(|i| seg.point_query(i)).collect();

    assert_eq!(res, vec![2, 5, 5, 3, 3]);
}

#[test]
fn test_rupq_multiple_updates() {
    let mut seg = LazySegTree::<Spec>::build(&vec![0; 5]);

    seg.range_update(0, 5, 1);
    seg.range_update(0, 5, 2);

    let res: Vec<_> = (0..5).map(|i| seg.point_query(i)).collect();

    assert_eq!(res, vec![3, 3, 3, 3, 3]);
}

#[test]
fn test_rupq_negative_updates() {
    let mut seg = LazySegTree::<Spec>::build(&vec![0; 5]);

    seg.range_update(0, 5, 5);
    seg.range_update(1, 4, -3);
    seg.range_update(2, 3, -10);

    let res: Vec<_> = (0..5).map(|i| seg.point_query(i)).collect();

    assert_eq!(res, vec![5, 2, -8, 2, 5]);
}