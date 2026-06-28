use {
    serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error},
    std::{
        any::{Any, TypeId},
        cell::RefCell,
        collections::{HashMap, HashSet},
        rc::Rc,
        sync::Arc,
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

pub fn serialize<S, T>(value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: SerializeRc,
{
    value.serialize_rc(serializer)
}

pub fn deserialize<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeRc<'de>,
{
    T::deserialize_rc(deserializer)
}

pub fn clear_storage() {
    SER_STORAGE.with(|storage| storage.borrow_mut().clear());
    DE_STORAGE.with(|storage| storage.borrow_mut().clear());
}

#[diagnostic::on_unimplemented(
    message = "field type `{Self}` is not supported by serde_rc",
    note = "try using `Arc` or `Rc` instead"
)]
pub trait SerializeRc {
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer;
}

#[diagnostic::on_unimplemented(
    message = "field type `{Self}` is not supported by serde_rc",
    note = "try using `Arc` or `Rc` instead"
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

fn deserialize_helper<'de, IdType, DeserializeValue, OutputValue, D>(
    deserializer: D,
) -> Result<OutputValue, D::Error>
where
    IdType: 'static,
    D: Deserializer<'de>,
    DeserializeValue: Deserialize<'de>,
    OutputValue: From<DeserializeValue> + Clone + 'static,
{
    let repr = DeRepr::<DeserializeValue>::deserialize(deserializer)?;
    let type_id = TypeId::of::<IdType>();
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

impl<T> SerializeRc for Arc<T>
where
    T: Serialize + Any,
{
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_helper::<Self, _, _>(Arc::as_ptr(self).addr(), &**self, serializer)
    }
}

impl<'de, T> DeserializeRc<'de> for Arc<T>
where
    T: Deserialize<'de> + Any,
{
    fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserialize_helper::<Self, Box<T>, Self, _>(deserializer)
    }
}

impl SerializeRc for Arc<str> {
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_helper::<Self, _, _>(Arc::as_ptr(self).addr(), &**self, serializer)
    }
}

impl<'de> DeserializeRc<'de> for Arc<str> {
    fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserialize_helper::<Self, Box<str>, Self, _>(deserializer)
    }
}

impl<T> SerializeRc for Rc<T>
where
    T: Serialize + Any,
{
    fn serialize_rc<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serialize_helper::<Self, _, _>(Rc::as_ptr(self).addr(), &**self, serializer)
    }
}

impl<'de, T> DeserializeRc<'de> for Rc<T>
where
    T: Deserialize<'de> + Any,
{
    fn deserialize_rc<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserialize_helper::<Self, Box<T>, Self, _>(deserializer)
    }
}
