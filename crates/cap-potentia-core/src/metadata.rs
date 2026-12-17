use crate::CapabilitySet;

/// Static metadata for a single declared flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag<S> {
    /// Stable Rust declaration name.
    pub name: &'static str,
    /// Single-bit value.
    pub value: S,
}

/// A set with statically declared flag metadata.
pub trait DescribedSet: CapabilitySet + 'static {
    /// All enabled declarations, in declaration order.
    const FLAGS: &'static [Flag<Self>];

    /// Iterates over enabled flags without allocating.
    #[inline]
    fn enabled(self) -> impl Iterator<Item = &'static Flag<Self>> {
        Self::FLAGS
            .iter()
            .filter(move |flag| self.contains(flag.value))
    }

    /// Looks up a declaration by its exact name.
    fn named(name: &str) -> Option<Self> {
        Self::FLAGS
            .iter()
            .find(|flag| flag.name == name)
            .map(|flag| flag.value)
    }
}
