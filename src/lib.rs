//! # Serialization and deserialization for reference counted data.
//!
//! `serde_rc` provides serialization and deserialization for `Arc` and `Rc`
//! that preserves references. On serialization, each reference-counted object
//! will only be serialized when it's first encountered. Subsequent references
//! to the same object will serialize only its ID. On deserialization,
//! connections between reference-counted objects are reestablished.
//!
//! `serde_rc` supports both self-describing formats (like JSON and BSON) and
//! compact formats (like postcard or bincode). It integrates seamlessly into
//! any existing serialization infrastructure.
//!
//! `serde_rc` supports the following types:
//!
//! * [`Arc<T>`] and [`Rc<T>`] for sized and unsized (`[T]`, `str`, [`CStr`], [`OsStr`], [`Path`]) content
//! * Their weak counterparts: [`sync::Weak`] and [`rc::Weak`].
//! * For convenience, `Option<T>` fields (where `T` is one of the aforementioned types) are also directly supported.
//!
//! Note that `serde_rc` will only consider `Arc` or `Rc` pointers as pointing to the same object
//! if they have been created by cloning the same `Arc` or `Rc`.
//! Pointers that have been created independently will not be deduplicated, even if they point to the same data.
//! `serde_rc` does not use `PartialEq` to check if object data is equal or not.
//!
//! ## Usage
//!
//! To use `serde_rc`:
//!
//! 1. Annotate your reference counted fields with `#[serde(with = "serde_rc")]`
//!    attribute or wrap them in [`SerdeRc`] adapter.
//! 2. Call [`serde_rc::clear_storage()`](clear_storage)] after each serialization
//!    and deserialization to prevent leaking memory and to ensure that each
//!    serialized document contains the necessary information to decode it.
//!
//! ### Using `serde(with = "serde_rc")`
//! ```
//! # use serde::{Serialize, Deserialize};
//! # use std::sync::Arc;
//!
//! #[derive(Debug, Serialize, Deserialize)]
//! struct Data {
//!     #[serde(with = "serde_rc")]
//!     x: Arc<Item>,
//!     #[serde(with = "serde_rc")]
//!     y: Arc<Item>,
//! }
//!
//! #[derive(Debug, Serialize, Deserialize)]
//! struct Item {
//!     value: String,
//! }
//!
//! let item = Arc::new(Item { value: "hello".into() });
//! let input = Data {
//!     x: item.clone(),
//!     y: item,
//! };
//! let json = serde_json::to_string_pretty(&input).unwrap();
//! serde_rc::clear_storage();
//! ```
//!
//! The resulting JSON will look like this:
//! ```json
//! {
//!   "x": {
//!     "id": 4307131600,
//!     "value": {
//!       "value": "hello"
//!     }
//!   },
//!   "y": {
//!     "id": 4307131600,
//!     "value": null
//!   }
//! }
//! ```
//! Note that the data "hello" only appears once in the JSON.
//!
//! After deserialization, `Arc` values will still point to the same object:
//! ```
//! # use serde::{Serialize, Deserialize};
//! # use std::sync::Arc;
//!
//! # #[derive(Debug, Serialize, Deserialize)]
//! # struct Data {
//! #     #[serde(with = "serde_rc")]
//! #     x: Arc<Item>,
//! #     #[serde(with = "serde_rc")]
//! #     y: Arc<Item>,
//! # }
//! #
//! # #[derive(Debug, Serialize, Deserialize)]
//! # struct Item {
//! #     value: String,
//! # }
//! #
//! # let item = Arc::new(Item { value: "hello".into() });
//! # let input = Data {
//! #     x: item.clone(),
//! #     y: item,
//! # };
//! # let json = serde_json::to_string_pretty(&input).unwrap();
//! # serde_rc::clear_storage();
//!
//! let output = serde_json::from_str::<Data>(&json).unwrap();
//! serde_rc::clear_storage();
//! assert!(Arc::ptr_eq(&output.x, &output.y));
//! assert!(output.x.value == "hello");
//! assert!(output.y.value == "hello");
//! ```
//!
//! ### Using `SerdeRc` adapter
//!
//! In places where attribute annotation is not possible (for example, for `Vec<Arc<T>>`),
//! `SerdeRc` adapter can be used to achieve the same effect:
//!
//! ```
//! # use serde::{Serialize, Deserialize};
//! # use std::sync::Arc;
//! use serde_rc::SerdeRc;
//!
//! #[derive(Debug, Serialize, Deserialize)]
//! struct Data {
//!     items: Vec<SerdeRc<Arc<Item>>>,
//! }
//!
//! # #[derive(Debug, Serialize, Deserialize)]
//! # struct Item {
//! #     value: String,
//! # }
//! ```
//!
//! ## Comparison to `serde`'s `rc` feature
//!
//! When `rc` feature is enabled in `serde`, it provides implementations for `Serialize` and `Deserialize`
//! for `Arc` and `Rc`. However, those implementations do not deduplicate the data on serialization.
//! On deserialization, each of the created `Arc` or `Rc` pointers refer to its own object.
//!
//! In contract, `serde_rc` handles data deduplication on serialization and relinks references on deserialization,
//! allowing you to get full benefit of `Arc`/`Rc` features even across serialization-deserialization cycles.
//!
//! It's advised to leave `rc` feature of `serde` disabled. That way, any use of `Arc` or `Rc` in
//! serializable types will result in a compile error unless it's annotated with `serde_rc`. This makes it easy
//! to make sure that all reference counted data is correctly annotated.
//!
//! However, it's also possible to use `serde` with `rc` feature enabled together with `serde_rc`.
//! In that case, the behavior of serialization and deserialization of `Arc` and `Rc` will depend on
//! whether it was annotated with `serde_rc` or not.
//!
//! ## How `serde_rc` works
//!
//! On serialization, `serde_rc` uses thread local storage to save IDs of the objects that were
//! already fully serialized. The ID is a combination of the type ID of the field being serialized and the
//! address of the object's data.
//!
//! On deserialization, the thread local storage is populated with newly created `Arc`s or `Rc`s.
//! When another reference to the same object is deserialized, the pointer from the thread local storage
//! is cloned and returned.
//!
//! The thread local storage must be cleared after each serialization and after each deserialization
//! using [`serde_rc::clear_storage()`](clear_storage)].

mod adapter;

pub use crate::adapter::SerdeRc;

#[cfg(any(unix, windows))]
use std::ffi::OsStr;
use {
    serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error},
    std::{
        any::{Any, TypeId},
        cell::RefCell,
        collections::{HashMap, HashSet},
        ffi::CStr,
        path::Path,
        rc::{self, Rc},
        sync::{self, Arc},
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct Id(u64);

impl Id {
    fn new(addr: usize) -> Self {
        const _: () = const {
            assert!(size_of::<usize>() <= size_of::<u64>());
        };
        Id(addr as u64)
    }
}

thread_local! {
    static SER_STORAGE: RefCell<HashSet<(TypeId, Id)>> = RefCell::new(HashSet::new());
    static DE_STORAGE: RefCell<HashMap<(TypeId, Id), Box<dyn Any>>> = RefCell::new(HashMap::new());
}

#[derive(Debug, Serialize)]
struct SerRepr<T> {
    id: Id,
    value: Option<T>,
}

#[derive(Debug, Deserialize)]
struct DeRepr<T> {
    id: Id,
    value: Option<T>,
}

/// Serialize a reference counted type, preserving reference information and deduplicating data.
///
/// This function will be called on serialization if the field is annotated with
/// `#[serde(with = "serde_rc")]`.
///
/// See also: [crate level docs](crate).
pub fn serialize<S, T>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: SerializeRc,
{
    value.serialize_rc(serializer)
}

/// Deserialize a reference counted type, recreating reference network that existed on serialization.
///
/// This function will be called on deserialization if the field is annotated with
/// `#[serde(with = "serde_rc")]`.
///
/// See also: [crate level docs](crate).
pub fn deserialize<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeRc<'de>,
{
    T::deserialize_rc(deserializer)
}

/// Clear thread local storage used for serialization and deserialization.
///
/// This function should be called after each serialization and after each deserialization
/// that involved types annotated with `serde_rc`.
///
/// See also: [crate level docs](crate).
pub fn clear_storage() {
    SER_STORAGE.with(|storage| storage.borrow_mut().clear());
    DE_STORAGE.with(|storage| storage.borrow_mut().clear());
}

/// Reference aware serialization.
#[diagnostic::on_unimplemented(
    message = "type `{Self}` is not supported by serde_rc",
    note = "try using `Arc`, `Rc`, `Weak`, or `Option` instead"
)]
pub trait SerializeRc {
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer;
}

/// Reference aware deserialization.
#[diagnostic::on_unimplemented(
    message = "type `{Self}` is not supported by serde_rc",
    note = "try using `Arc`, `Rc`, `Weak`, or `Option` instead"
)]
pub trait DeserializeRc<'de>: Sized {
    fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>;

    #[doc(hidden)]
    fn deserialize_rc_in_place<D>(deserializer: D, place: &mut Self) -> Result<(), D::Error>
    where
        D: Deserializer<'de>,
    {
        *place = DeserializeRc::deserialize_rc(deserializer)?;
        Ok(())
    }
}

fn serialize_helper<IdType, Value, S>(
    addr: usize,
    value: Value,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    IdType: 'static,
    S: Serializer,
    Value: Serialize,
{
    let repr = SER_STORAGE.with(|storage| {
        let mut storage = storage.borrow_mut();

        let id = Id::new(addr);
        let type_id = TypeId::of::<IdType>();
        let is_new = storage.insert((type_id, id));
        SerRepr {
            id,
            value: if is_new { Some(value) } else { None },
        }
    });
    repr.serialize(serializer)
}

fn deserialize_helper<'de, OutputValue, DeserializeValue, D>(
    deserializer: D,
) -> Result<OutputValue, D::Error>
where
    D: Deserializer<'de>,
    OutputValue: From<DeserializeValue> + Clone + 'static,
    DeserializeValue: Deserialize<'de>,
{
    let repr = DeRepr::<DeserializeValue>::deserialize(deserializer)?;
    let type_id = TypeId::of::<OutputValue>();
    if let Some(value) = repr.value {
        let output_value = OutputValue::from(value);
        DE_STORAGE.with(|storage| {
            let mut storage = storage.borrow_mut();
            storage.insert((type_id, repr.id), Box::new(output_value.clone()));
        });
        Ok(output_value)
    } else {
        DE_STORAGE.with(|storage| {
            let storage = storage.borrow();
            storage
                .get(&(type_id, repr.id))
                .ok_or_else(|| D::Error::custom("arc id without data"))?
                .downcast_ref::<OutputValue>()
                .ok_or_else(|| D::Error::custom("arc downcast failed"))
                .cloned()
        })
    }
}

macro_rules! impl_de_unsized {
    (
        $(#[$attr:meta])*
        $rc: ident < $t: ty >
    ) => {
        $(#[$attr])*
        impl<'de> DeserializeRc<'de> for $rc<$t> {
            fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                deserialize_helper::<Self, Box<$t>, _>(deserializer)
            }
        }
    };
}

macro_rules! impl_serde {
    ($rc: ident) => {
        impl<T: ?Sized> SerializeRc for $rc<T>
        where
            T: Serialize + 'static,
        {
            fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serialize_helper::<Self, _, _>($rc::as_ptr(self).addr(), &**self, serializer)
            }
        }

        impl<'de, T> DeserializeRc<'de> for $rc<T>
        where
            T: Deserialize<'de> + 'static,
        {
            fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                deserialize_helper::<Self, Box<T>, _>(deserializer)
            }
        }

        impl<'de, T> DeserializeRc<'de> for $rc<[T]>
        where
            T: Deserialize<'de> + 'static,
        {
            fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                deserialize_helper::<Self, Box<[T]>, _>(deserializer)
            }
        }

        impl_de_unsized!($rc<str>);
        impl_de_unsized!($rc<CStr>);
        impl_de_unsized!(
            #[cfg(any(unix, windows))]
            $rc<OsStr>
        );
        impl_de_unsized!($rc<Path>);
    };
}

impl_serde!(Arc);
impl_serde!(Rc);

impl<T: SerializeRc> SerializeRc for &T {
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        T::serialize_rc(self, serializer)
    }
}

impl<T: SerializeRc> SerializeRc for Option<T> {
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.as_ref().map(SerdeRc).serialize(serializer)
    }
}

impl<'de, T: DeserializeRc<'de>> DeserializeRc<'de> for Option<T> {
    fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<SerdeRc<T>>::deserialize(deserializer).map(|opt| opt.map(|s| s.0))
    }
}

impl<T: Serialize + 'static> SerializeRc for sync::Weak<T> {
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.upgrade().serialize_rc(serializer)
    }
}

impl<'de, T: Deserialize<'de> + 'static> DeserializeRc<'de> for sync::Weak<T> {
    fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<Arc<T>>::deserialize_rc(deserializer)
            .map(|opt| opt.map(|s| Arc::downgrade(&s)).unwrap_or_default())
    }
}

impl<T: Serialize + 'static> SerializeRc for rc::Weak<T> {
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.upgrade().serialize_rc(serializer)
    }
}

impl<'de, T: Deserialize<'de> + 'static> DeserializeRc<'de> for rc::Weak<T> {
    fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<Rc<T>>::deserialize_rc(deserializer)
            .map(|opt| opt.map(|s| Rc::downgrade(&s)).unwrap_or_default())
    }
}
