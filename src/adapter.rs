use crate::{ObjectReader, ObjectWriter};
use std::io;

/// Custom field serialization and deserialization for `#[java(with = "...")]`.
pub trait Adapter {
    /// The Rust field type, or the inner type for an `Option<T>` field.
    type Target;

    /// Writes the field value to the current object stream.
    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()>;

    /// Reads the field value from the current object stream.
    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target>;
}
