/// Specification trait defining the algebraic structure required by a
/// non-lazy segment tree.
///
/// Implementations define a monoid over `Value`.
///
/// # Algebraic Requirements
///
/// Let `V = Value`.
///
/// `(V, combine, identity)` must form a monoid.
///
/// ## Associativity
///
/// ```text
/// combine(a, combine(b, c))
/// = combine(combine(a, b), c)
/// ```
///
/// ## Identity
///
/// ```text
/// combine(identity(), x) = x
/// combine(x, identity()) = x
/// ```
///
/// # Semantics
///
/// - `Value` is the aggregate stored at each node.
/// - `combine` merges two child aggregates.
/// - `identity` is the neutral element.
///
/// # Examples
///
/// - Sum
/// - Min
/// - Max
/// - GCD
/// - XOR
pub trait SegTreeSpec {
    type Value: Copy;

    /// Identity element of the value monoid.
    fn identity() -> Self::Value;

    /// Associative combine operation.
    fn combine(a: Self::Value, b: Self::Value) -> Self::Value;
}

/// Extension of [`SegTreeSpec`] for lazy propagation.
///
/// A lazy segment tree requires updates to act as endomorphisms on the
/// underlying value monoid.
///
/// # Algebraic Requirements
///
/// Let:
///
/// - `V = Value`
/// - `U = Update`
///
/// ## Endomorphism Law
///
/// For any update `f`:
///
/// ```text
/// apply(f, combine(a, b), len_a + len_b)
/// = combine(
///     apply(f, a, len_a),
///     apply(f, b, len_b)
/// )
/// ```
///
/// ## Composition Law
///
/// ```text
/// apply(new, apply(old, x))
/// = apply(compose(new, old), x)
/// ```
///
/// where:
///
/// ```text
/// compose(new, old)
/// ```
///
/// means:
///
/// ```text
/// old -> new
/// ```
///
/// ## Identity Update
///
/// ```text
/// apply(update_identity(), x) = x
///
/// compose(update_identity(), f) = f
///
/// compose(f, update_identity()) = f
/// ```
///
/// # Semantics
///
/// - `Update` represents a lazy tag.
/// - `apply` applies an update to a segment aggregate.
/// - `len` is the represented segment length.
/// - `compose(new, old)` means:
///
/// ```text
/// apply old first
/// apply new second
/// ```
pub trait LazySegTreeSpec: SegTreeSpec {
    type Update: Copy;

    /// Applies an update to a segment aggregate.
    fn apply(
        update: Self::Update,
        value: Self::Value,
        len: usize,
    ) -> Self::Value;

    /// Compose two updates.
    ///
    /// `compose(new, old)` means:
    ///
    /// ```text
    /// apply old first
    /// apply new second
    /// ```
    fn compose(
        new: Self::Update,
        old: Self::Update,
    ) -> Self::Update;

    /// Identity update.
    fn update_identity() -> Self::Update;
}