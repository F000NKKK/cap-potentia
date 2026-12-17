/// Implements a native capability provider using an explicit expression.
#[macro_export]
macro_rules! capability_provider {
    ($provider:ty, $domain:ty, |$this:ident| $body:expr $(,)?) => {
        impl $crate::CapabilityProvider for $provider {
            type Set = $domain;
            #[inline]
            fn capabilities(&self) -> Self::Set {
                let $this = self;
                $body
            }
        }
    };
}

/// Implements an addition provider using an explicit expression.
#[macro_export]
macro_rules! addition_provider {
    ($provider:ty, $domain:ty, |$this:ident| $body:expr $(,)?) => {
        impl $crate::AdditionProvider for $provider {
            type Set = $domain;
            #[inline]
            fn additions(&self) -> Self::Set {
                let $this = self;
                $body
            }
        }
    };
}
