use crate::{ObjectReader, ObjectWriter};
use std::io;

pub trait Adapter {
    type Target;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()>;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target>;
}
