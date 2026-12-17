/// Constructs mandatory and alternative requirements for one domain.
#[macro_export]
macro_rules! requirements {
    ($domain:ty; all: [$($all:ident),* $(,)?], any: [$($any:ident),* $(,)?] $(,)?) => {
        $crate::Requirements::all($crate::capability_set!($domain; $($all),*))
            .with_any($crate::capability_set!($domain; $($any),*))
    };
}

/// Constructs a borrowed logical capability expression.
///
/// Bind the result in the scope where its temporary child arrays live.
#[macro_export]
macro_rules! capability_expr {
    (all($set:expr)) => { $crate::Expression::All($set) };
    (any($set:expr)) => { $crate::Expression::Any($set) };
    (and($($kind:ident($($args:tt)*)),* $(,)?)) => {
        $crate::Expression::And(&[$($crate::capability_expr!($kind($($args)*))),*])
    };
    (or($($kind:ident($($args:tt)*)),* $(,)?)) => {
        $crate::Expression::Or(&[$($crate::capability_expr!($kind($($args)*))),*])
    };
    (not($kind:ident($($args:tt)*))) => {
        $crate::Expression::Not(&$crate::capability_expr!($kind($($args)*)))
    };
}

/// Evaluates a static logical expression without constructing a tree.
///
/// The available set is evaluated once; operands are evaluated lazily.
/// Uses the same empty-set and short-circuit semantics as `Expression`.
#[macro_export]
macro_rules! capability_matches {
    ($available:expr; $kind:ident($($args:tt)*)) => {{
        let available = $available;
        $crate::capability_matches!(@eval available; $kind($($args)*))
    }};
    (@eval $available:ident; all($set:expr)) => {
        $crate::CapabilitySet::contains($available, $set)
    };
    (@eval $available:ident; any($set:expr)) => {
        $crate::CapabilitySet::intersection($available, $set)
            != $crate::CapabilitySet::empty()
    };
    (@eval $available:ident; and($($kind:ident($($args:tt)*)),* $(,)?)) => {
        true $(&& $crate::capability_matches!(@eval $available; $kind($($args)*)))*
    };
    (@eval $available:ident; or($($kind:ident($($args:tt)*)),* $(,)?)) => {
        false $(|| $crate::capability_matches!(@eval $available; $kind($($args)*)))*
    };
    (@eval $available:ident; not($kind:ident($($args:tt)*))) => {
        !$crate::capability_matches!(@eval $available; $kind($($args)*))
    };
}
