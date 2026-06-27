use {
    serde::{Deserialize, Serialize},
    std::sync::Arc,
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
fn test1() {
    let item = Arc::new(Item { value: "1".into() });
    let data = Data {
        x: item.clone(),
        y: item,
    };

    let json = serde_json::to_string(&data).unwrap();
    serde_rc::clear_stoarge();

    let data2 = serde_json::from_str::<Data>(&json).unwrap();
    assert!(Arc::ptr_eq(&data2.x, &data2.y));
    assert!(data2.x.value == "1");
    assert!(data2.y.value == "1");
}
