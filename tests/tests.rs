use {
    serde::{Deserialize, Serialize},
    std::{rc::Rc, sync::Arc},
};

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

#[test]
fn test_arc() {
    let item = Arc::new(Item { value: "1".into() });
    let data = Data {
        x: item.clone(),
        y: item,
    };

    let json = serde_json::to_string(&data).unwrap();
    serde_rc::clear_storage();

    let data2 = serde_json::from_str::<Data>(&json).unwrap();
    serde_rc::clear_storage();
    assert!(Arc::ptr_eq(&data2.x, &data2.y));
    assert!(data2.x.value == "1");
    assert!(data2.y.value == "1");

    let dump = postcard::to_allocvec(&data).unwrap();
    serde_rc::clear_storage();

    let data3 = postcard::from_bytes::<Data>(&dump).unwrap();
    serde_rc::clear_storage();
    assert!(Arc::ptr_eq(&data3.x, &data3.y));
    assert!(data3.x.value == "1");
    assert!(data3.y.value == "1");
}

#[derive(Debug, Serialize, Deserialize)]
struct DataStr {
    #[serde(with = "serde_rc")]
    x: Arc<str>,
    #[serde(with = "serde_rc")]
    y: Arc<str>,
}

#[test]
fn test_arc_str() {
    let item = Arc::<str>::from("abc");
    let data = DataStr {
        x: item.clone(),
        y: item,
    };

    let json = serde_json::to_string(&data).unwrap();
    serde_rc::clear_storage();

    let data2 = serde_json::from_str::<DataStr>(&json).unwrap();
    assert!(Arc::ptr_eq(&data2.x, &data2.y));
    assert!(&*data2.x == "abc");
    assert!(&*data2.y == "abc");

    let dump = postcard::to_allocvec(&data).unwrap();
    serde_rc::clear_storage();

    let data3 = postcard::from_bytes::<DataStr>(&dump).unwrap();
    serde_rc::clear_storage();
    assert!(Arc::ptr_eq(&data3.x, &data3.y));
    assert!(&*data3.x == "abc");
    assert!(&*data3.y == "abc");
}

#[derive(Debug, Serialize, Deserialize)]
struct DataRc {
    #[serde(with = "serde_rc")]
    x: Rc<Item>,
    #[serde(with = "serde_rc")]
    y: Rc<Item>,
}

#[test]
fn test_rc() {
    let item = Rc::new(Item { value: "1".into() });
    let data = DataRc {
        x: item.clone(),
        y: item,
    };

    let json = serde_json::to_string(&data).unwrap();
    serde_rc::clear_storage();

    let data2 = serde_json::from_str::<Data>(&json).unwrap();
    assert!(Arc::ptr_eq(&data2.x, &data2.y));
    assert!(data2.x.value == "1");
    assert!(data2.y.value == "1");
}
