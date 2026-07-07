#![cfg(feature = "postcard_max_size")]

use enum_map::{Enum, EnumMap};
use postcard::experimental::max_size::MaxSize;
use serde::{Deserialize, Serialize};

#[derive(Debug, Enum, Deserialize, Serialize)]
enum TestEnum {
    A,
    B,
    C,
    D,
}

#[test]
fn test_max_size() {
    // Check with a few different inputs

    // The maximum size for unsigned integer types always comes from the largest possible value.
    assert_max_size(&EnumMap::<(), u32>::from_array([u32::MAX; 1]));
    assert_max_size(&EnumMap::<bool, u32>::from_array([u32::MAX; 2]));
    assert_max_size(&EnumMap::<TestEnum, u32>::from_array([u32::MAX; 4]));
    assert_max_size(&EnumMap::<u8, u32>::from_array([u32::MAX; 256]));

    assert_max_size(&EnumMap::<(), u128>::from_array([u128::MAX; 1]));
    assert_max_size(&EnumMap::<bool, u128>::from_array([u128::MAX; 2]));
    assert_max_size(&EnumMap::<TestEnum, u128>::from_array([u128::MAX; 4]));
    assert_max_size(&EnumMap::<u8, u128>::from_array([u128::MAX; 256]));

    // Floats are always a fixed width
    assert_max_size(&EnumMap::<(), f64>::from_array([1.2345; 1]));
    assert_max_size(&EnumMap::<bool, f64>::from_array([1.2345; 2]));
    assert_max_size(&EnumMap::<TestEnum, f64>::from_array([1.2345; 4]));
    assert_max_size(&EnumMap::<u8, f64>::from_array([1.2345; 256]));
}

#[track_caller]
fn assert_max_size<Value: Serialize + MaxSize>(value: &Value) {
    let ser = postcard::to_allocvec(value).expect("Failed to serialize");
    assert!(
        ser.len() <= Value::POSTCARD_MAX_SIZE,
        "Value serialized longer than indicated maximum",
    );
}
