use crate::internal::Array;
use crate::{Enum, EnumMap};
use postcard::experimental::max_size::MaxSize;

impl<K: Enum, V: MaxSize> MaxSize for EnumMap<K, V> {
    const POSTCARD_MAX_SIZE: usize = V::POSTCARD_MAX_SIZE * K::Array::<V>::LENGTH;
}
