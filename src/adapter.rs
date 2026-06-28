use {
    crate::{DeserializeRc, SerializeRc},
    serde::{Deserialize, Deserializer, Serialize, Serializer},
    std::ops::{Deref, DerefMut},
};

/// Adapter for reference aware serialization and deserialization.
///
/// If `T` is one of the types supported by `serde_rc`
/// ([`Arc`](std::sync::Arc), [`Rc`](std::rc::Rc),
/// [`sync::Weak`](std::sync::Weak), [`rc::Weak`](std::rc::Weak), or `Option` of those types),
/// `SerdeRc<T>` implements `Serialize` and `Deserialize`.
///
/// See also: [crate level docs](crate).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SerdeRc<T>(pub T);

impl<T> SerdeRc<T> {
    /// Wrap `value` into `SerdeRc` adapter.
    pub fn new(value: T) -> Self {
        Self(value)
    }

    /// Destroy `SerdeRc` adapter and return the wrapped value.
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for SerdeRc<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for SerdeRc<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T: SerializeRc> Serialize for SerdeRc<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        T::serialize_rc(&self.0, serializer)
    }
}

impl<'de, T: DeserializeRc<'de>> Deserialize<'de> for SerdeRc<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        T::deserialize_rc(deserializer).map(Self)
    }
}

impl<T> From<T> for SerdeRc<T> {
    fn from(value: T) -> Self {
        SerdeRc(value)
    }
}
