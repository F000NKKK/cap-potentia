use crate::CapabilitySet;

/// Contextual support, separating implementation, readiness and authorization.
///
/// Construction rejects observations that contradict the declared support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability<S> {
    supported: S,
    ready: S,
    authorized: S,
}

/// Inconsistent contextual support observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidAvailability<S> {
    /// Ready flags outside the supported set.
    pub unsupported_ready: S,
    /// Authorized flags outside the supported set.
    pub unsupported_authorized: S,
}

/// Independent reasons why a request cannot currently execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable<S> {
    /// Flags not implemented.
    pub unsupported: S,
    /// Supported flags not currently ready.
    pub not_ready: S,
    /// Supported flags without authorization.
    pub unauthorized: S,
}

impl<S: CapabilitySet> Availability<S> {
    /// Validates an observation. Readiness and authorization are independent.
    #[inline]
    pub fn new(supported: S, ready: S, authorized: S) -> Result<Self, InvalidAvailability<S>> {
        let unsupported_ready = ready.difference(supported);
        let unsupported_authorized = authorized.difference(supported);
        if unsupported_ready != S::empty() || unsupported_authorized != S::empty() {
            return Err(InvalidAvailability {
                unsupported_ready,
                unsupported_authorized,
            });
        }
        Ok(Self {
            supported,
            ready,
            authorized,
        })
    }

    /// Returns implemented capabilities.
    #[inline]
    pub fn supported(self) -> S {
        self.supported
    }

    /// Returns currently ready capabilities.
    #[inline]
    pub fn ready(self) -> S {
        self.ready
    }

    /// Returns currently authorized capabilities.
    #[inline]
    pub fn authorized(self) -> S {
        self.authorized
    }

    /// Returns the intersection of readiness and authorization.
    #[inline]
    pub fn executable(self) -> S {
        self.ready.intersection(self.authorized)
    }

    /// Diagnoses a request without attempting the underlying operation.
    #[inline]
    pub fn require(self, requested: S) -> Result<(), Unavailable<S>> {
        if self.executable().contains(requested) {
            return Ok(());
        }
        let supported = requested.intersection(self.supported);
        Err(Unavailable {
            unsupported: requested.difference(self.supported),
            not_ready: supported.difference(self.ready),
            unauthorized: supported.difference(self.authorized),
        })
    }
}

impl<S: core::fmt::Debug> core::fmt::Display for InvalidAvailability<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "unsupported ready flags: {:?}; unsupported authorized flags: {:?}",
            self.unsupported_ready, self.unsupported_authorized
        )
    }
}

impl<S: core::fmt::Debug> core::error::Error for InvalidAvailability<S> {}

impl<S: core::fmt::Debug> core::fmt::Display for Unavailable<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "unsupported: {:?}; not ready: {:?}; unauthorized: {:?}",
            self.unsupported, self.not_ready, self.unauthorized
        )
    }
}

impl<S: core::fmt::Debug> core::error::Error for Unavailable<S> {}

/// A context provider for a particular operation target.
///
/// Unknown or failed observations are represented by the provider's error,
/// rather than silently treating them as denied permissions.
pub trait AvailabilityProvider {
    /// Domain-specific set.
    type Set: CapabilitySet;
    /// Target being inspected.
    type Target: ?Sized;
    /// Observation failure.
    type Error;

    /// Observes support, readiness and authorization for the target.
    fn availability(&self, target: &Self::Target) -> Result<Availability<Self::Set>, Self::Error>;
}

/// Failure to observe or satisfy a contextual requirement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextError<S, E> {
    /// The provider could not obtain a trustworthy observation.
    Observation(E),
    /// The observed context does not satisfy the request.
    Requirement(Unavailable<S>),
}

/// Checks a contextual requirement using exactly one provider observation.
#[inline]
pub fn require_for<P: AvailabilityProvider + ?Sized>(
    provider: &P,
    target: &P::Target,
    requested: P::Set,
) -> Result<(), ContextError<P::Set, P::Error>> {
    provider
        .availability(target)
        .map_err(ContextError::Observation)?
        .require(requested)
        .map_err(ContextError::Requirement)
}

impl<S: core::fmt::Debug, E: core::fmt::Display> core::fmt::Display for ContextError<S, E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Observation(error) => write!(f, "capability observation failed: {error}"),
            Self::Requirement(error) => core::fmt::Display::fmt(error, f),
        }
    }
}

impl<S: core::fmt::Debug + 'static, E: core::error::Error + 'static> core::error::Error
    for ContextError<S, E>
{
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Observation(error) => Some(error),
            Self::Requirement(error) => Some(error),
        }
    }
}
