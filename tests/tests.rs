use {
    serde::{Deserialize, Serialize, de::DeserializeOwned},
    std::{
        rc::Rc,
        sync::{self, Arc},
    },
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

fn run_test_case<T>(input: T, mut check: impl FnMut(T))
where
    T: Serialize + DeserializeOwned,
{
    let json = serde_json::to_string(&input).unwrap();
    serde_rc::clear_storage();

    let output1 = serde_json::from_str::<T>(&json).unwrap();
    serde_rc::clear_storage();
    check(output1);

    let dump = postcard::to_allocvec(&input).unwrap();
    serde_rc::clear_storage();

    let output2 = postcard::from_bytes::<T>(&dump).unwrap();
    serde_rc::clear_storage();
    check(output2);
}

#[test]
fn test_arc() {
    let item = Arc::new(Item { value: "1".into() });
    let input = Data {
        x: item.clone(),
        y: item,
    };

    run_test_case(input, |output| {
        assert!(Arc::ptr_eq(&output.x, &output.y));
        assert!(output.x.value == "1");
        assert!(output.y.value == "1");
    });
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
    let input = DataStr {
        x: item.clone(),
        y: item,
    };

    run_test_case(input, |output| {
        assert!(Arc::ptr_eq(&output.x, &output.y));
        assert!(&*output.x == "abc");
        assert!(&*output.y == "abc");
    });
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
    let input = DataRc {
        x: item.clone(),
        y: item,
    };

    run_test_case(input, |output| {
        assert!(Rc::ptr_eq(&output.x, &output.y));
        assert!(output.x.value == "1");
        assert!(output.y.value == "1");
    });
}

#[derive(Debug, Serialize, Deserialize)]
struct DataArcOption {
    #[serde(with = "serde_rc")]
    x: Option<Arc<Item>>,
    #[serde(with = "serde_rc")]
    y: Option<Arc<Item>>,
    #[serde(with = "serde_rc")]
    z: Option<Arc<Item>>,
}

#[test]
fn test_arc_option() {
    let item = Arc::new(Item { value: "1".into() });
    let input = DataArcOption {
        x: Some(item.clone()),
        y: Some(item),
        z: None,
    };

    run_test_case(input, |output| {
        assert!(Arc::ptr_eq(
            output.x.as_ref().unwrap(),
            output.y.as_ref().unwrap()
        ));
        assert!(output.x.as_ref().unwrap().value == "1");
        assert!(output.y.as_ref().unwrap().value == "1");
        assert!(output.z.is_none());
    });
}

#[derive(Debug, Serialize, Deserialize)]
struct DataArcWeak {
    #[serde(with = "serde_rc")]
    x: Arc<Item>,
    #[serde(with = "serde_rc")]
    y: sync::Weak<Item>,
    #[serde(with = "serde_rc")]
    z: sync::Weak<Item>,
}

#[test]
fn test_arc_weak() {
    let item = Arc::new(Item { value: "1".into() });
    let input = DataArcWeak {
        x: item.clone(),
        y: Arc::downgrade(&item),
        z: sync::Weak::default(),
    };

    run_test_case(input, |output| {
        assert!(Arc::ptr_eq(&output.x, &output.y.upgrade().unwrap()));
        assert!(output.x.value == "1");
        assert!(output.y.upgrade().unwrap().value == "1");
        assert!(output.z.upgrade().is_none());
    });
}
