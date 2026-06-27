use {
    serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error},
    std::{
        any::{Any, TypeId},
        cell::RefCell,
        collections::{HashMap, HashSet},
        sync::Arc,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct Id(u64);

impl<T> From<*const T> for Id {
    fn from(value: *const T) -> Self {
        const _: () = const {
            assert!(size_of::<usize>() <= size_of::<u64>());
        };
        Id(value as usize as u64)
    }
}

thread_local! {
    static SER_STORAGE: RefCell<HashSet<(TypeId, Id)>> = RefCell::new(HashSet::new());
    static DE_STORAGE: RefCell<HashMap<(TypeId, Id), Box<dyn Any>>> = RefCell::new(HashMap::new());
}

#[derive(Debug, Serialize)]
struct SerRepr<'a, T> {
    id: Id,
    value: Option<&'a T>,
}

#[derive(Debug, Deserialize)]
struct DeRepr<T> {
    id: Id,
    value: Option<T>,
}

pub fn serialize<S, T>(value: &Arc<T>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Serialize + Any,
{
    let repr = SER_STORAGE.with(|storage| {
        let mut storage = storage.borrow_mut();

        let id = Id::from(Arc::as_ptr(value));
        let type_id = TypeId::of::<T>();
        let is_new = storage.insert((type_id, id));
        SerRepr {
            id,
            value: if is_new { Some(&**value) } else { None },
        }
    });
    repr.serialize(serializer)
}

pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Arc<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Any + 'static,
{
    let repr = DeRepr::<T>::deserialize(deserializer)?;
    let type_id = TypeId::of::<T>();
    if let Some(value) = repr.value {
        let arc_value = Arc::new(value);
        DE_STORAGE.with(|storage| {
            let mut storage = storage.borrow_mut();
            storage.insert((type_id, repr.id), Box::new(arc_value.clone()));
        });
        Ok(arc_value)
    } else {
        DE_STORAGE.with(|storage| {
            let storage = storage.borrow();
            storage
                .get(&(type_id, repr.id))
                .ok_or_else(|| D::Error::custom("arc id without data"))?
                .downcast_ref::<Arc<T>>()
                .ok_or_else(|| D::Error::custom("arc downcast failed"))
                .cloned()
        })
    }
}

pub fn clear_stoarge() {
    SER_STORAGE.with(|storage| storage.borrow_mut().clear());
    DE_STORAGE.with(|storage| storage.borrow_mut().clear());
}
