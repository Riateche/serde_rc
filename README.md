# serde_rc

## Serialization and deserialization for reference counted data.

`serde_rc` provides serialization and deserialization for `Arc` and `Rc`
that preserves references. On serialization, each reference-counted object
will only be serialized when it's first encountered. Subsequent references
to the same object will serialize only its ID. On deserialization,
connections between reference-counted objects are reestablished.

`serde_rc` supports both self-describing formats (like JSON and BSON) and
compact formats (like postcard or bincode). It integrates seamlessly into
any existing serialization infrastructure.

`serde_rc` supports the following types:

* [`Arc<T>`] and [`Rc<T>`] for sized and unsized (`[T]`, `str`, [`CStr`], [`OsStr`], [`Path`]) content
* Their weak counterparts: [`sync::Weak`] and [`rc::Weak`].
* For convenience, `Option<T>` fields (where `T` is one of the aforementioned types) are also directly supported.

Note that `serde_rc` will only consider `Arc` or `Rc` pointers as pointing to the same object
if they have been created by cloning the same `Arc` or `Rc`.
Pointers that have been created independently will not be deduplicated, even if they point to the same data.
`serde_rc` does not use `PartialEq` to check if object data is equal or not.

### Usage

To use `serde_rc`:

1. Annotate your reference counted fields with `#[serde(with = "serde_rc")]`
   attribute or wrap them in [`SerdeRc`] adapter.
2. Call [`serde_rc::clear_storage()`](clear_storage)] after each serialization
   and deserialization to prevent leaking memory and to ensure that each
   serialized document contains the necessary information to decode it.

#### Using `serde(with = "serde_rc")`
```rust

#[derive(Debug, Serialize, Deserialize)]
struct Data {
    #[serde(with = "serde_rc")]
    x: Arc<Item>,
    #[serde(with = "serde_rc")]
    y: Arc<Item>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Item {
    value: String,
}

let item = Arc::new(Item { value: "hello".into() });
let input = Data {
    x: item.clone(),
    y: item,
};
let json = serde_json::to_string_pretty(&input).unwrap();
serde_rc::clear_storage();
```

The resulting JSON will look like this:
```json
{
  "x": {
    "id": 4307131600,
    "value": {
      "value": "hello"
    }
  },
  "y": {
    "id": 4307131600,
    "value": null
  }
}
```
Note that the data "hello" only appears once in the JSON.

After deserialization, `Arc` values will still point to the same object:
```rust

#
#

let output = serde_json::from_str::<Data>(&json).unwrap();
serde_rc::clear_storage();
assert!(Arc::ptr_eq(&output.x, &output.y));
assert!(output.x.value == "hello");
assert!(output.y.value == "hello");
```

#### Using `SerdeRc` adapter

In places where attribute annotation is not possible (for example, for `Vec<Arc<T>>`),
`SerdeRc` adapter can be used to achieve the same effect:

```rust
use serde_rc::SerdeRc;

#[derive(Debug, Serialize, Deserialize)]
struct Data {
    items: Vec<SerdeRc<Arc<Item>>>,
}

```

### Comparison to `serde`'s `rc` feature

When `rc` feature is enabled in `serde`, it provides implementations for `Serialize` and `Deserialize`
for `Arc` and `Rc`. However, those implementations do not deduplicate the data on serialization.
On deserialization, each of the created `Arc` or `Rc` pointers refer to its own object.

In contract, `serde_rc` handles data deduplication on serialization and relinks references on deserialization,
allowing you to get full benefit of `Arc`/`Rc` features even across serialization-deserialization cycles.

It's advised to leave `rc` feature of `serde` disabled. That way, any use of `Arc` or `Rc` in
serializable types will result in a compile error unless it's annotated with `serde_rc`. This makes it easy
to make sure that all reference counted data is correctly annotated.

However, it's also possible to use `serde` with `rc` feature enabled together with `serde_rc`.
In that case, the behavior of serialization and deserialization of `Arc` and `Rc` will depend on
whether it was annotated with `serde_rc` or not.

### How `serde_rc` works

On serialization, `serde_rc` uses thread local storage to save IDs of the objects that were
already fully serialized. The ID is a combination of the type ID of the field being serialized and the
address of the object's data.

On deserialization, the thread local storage is populated with newly created `Arc`s or `Rc`s.
When another reference to the same object is deserialized, the pointer from the thread local storage
is cloned and returned.

The thread local storage must be cleared after each serialization and after each deserialization
using [`serde_rc::clear_storage()`](clear_storage)].

License: MIT OR Apache-2.0
