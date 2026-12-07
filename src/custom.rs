use crate::{ObjectReader, ObjectWriter};
use std::io;

/// Custom field serialization for `#[java(ser_with = "...")]` or `#[java(with = "...")]`.
pub trait CustomWriter {
    /// The Rust field type, or the inner type for an `Option<T>` field.
    type Target;

    /// Writes the field value to the current object stream.
    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()>;
}

/// Custom field deserialization for `#[java(de_with = "...")]` or `#[java(with = "...")]`.
pub trait CustomReader {
    /// The Rust field type, or the inner type for an `Option<T>` field.
    type Target;

    /// Reads the field value from the current object stream.
    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target>;
}
