use super::{flags::TC_REFERENCE, reader::ObjectReader};
use crate::astr::AtomString;
use crate::{Class, ClassFlags, JavaObject};
use std::io;
use std::rc::Rc;
use std::sync::Arc;

/// Typed value reads from an existing object stream.
///
/// [`ObjectReader`] reads primitives in the current block-data mode and
/// decodes object values from their wire markers and class descriptors.
pub trait Reader<T> {
    /// Reads the next value of type `T` from the current stream position.
    fn read(&mut self) -> io::Result<T>;
}

/// A nullable object field that can also refer to its enclosing object.
pub enum ObjectField<T> {
    Null,
    SelfReference,
    Value(T),
}

/// Typed reads for Java arrays. The element type selects the expected Java
/// array class, which [`ObjectReader`] checks before reading the elements.
pub trait ArrayReader<T> {
    /// Reads one serialized Java array and returns its elements in stream order.
    fn read_all(&mut self) -> io::Result<Vec<T>>;
}

/// Defines how to read the default serialized fields of a Java class.
///
/// Implement [`Self::read_fields`] to decode the field values. A custom
/// [`JavaDeserializable::read_object`] callback can use
/// [`Self::default_read_object`] to read those values between blocks of custom data.
pub trait JavaFieldsDeserializable: Sized {
    /// The decoded field values used to construct the Rust object.
    type Fields;

    /// Reads the field values in class descriptor order, starting at the first
    /// field. Read primitive fields first, then object and array fields, with
    /// each group sorted by field name.
    fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
    where
        R: io::Read;

    /// Mirrors Java's `ObjectInputStream.defaultReadObject` mode switch.
    /// Temporarily disables block-data mode while reading the default fields,
    /// then restores the caller's mode. Finish reading any partially consumed
    /// primitive block before calling this method.
    fn default_read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
    where
        R: io::Read,
    {
        r.with_block_data_mode(false, Self::read_fields)
    }
}

/// Constructs a Rust value from its Java class data.
///
/// The object reader handles the wire header and class descriptor before
/// calling this trait. Implementations read the default fields and any custom
/// data needed to construct the value.
pub trait JavaDeserializable: Sized {
    /// Reads the object's class data. For a class with `WRITE_METHOD`, the object
    /// reader starts this callback in block-data mode. Call
    /// [`JavaFieldsDeserializable::default_read_object`] to read the default fields.
    ///
    /// Read custom object values explicitly. After the callback, the reader skips
    /// any remaining primitive blocks and consumes the end marker.
    fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
    where
        R: io::Read;
}

impl<T: JavaDeserializable> JavaDeserializable for Arc<T> {
    fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        T::read_object(r).map(Arc::new)
    }
}

impl<T: JavaDeserializable> JavaDeserializable for Rc<T> {
    fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        T::read_object(r).map(Rc::new)
    }
}

/// Reads a value from an existing [`ObjectReader`].
///
/// Object types implementing [`JavaObject`] and [`JavaDeserializable`] can be
/// read by value with `Clone + 'static`. A Java back-reference clones its
/// decoded target, which must have been read as the same Rust type.
/// `Arc<T>` and `Rc<T>` preserve the identity of completed objects.
/// Both kinds of `Weak<T>` read through their corresponding strong pointer
/// type, so both can resolve the same handle. Java null becomes an empty
/// weak pointer. A weak pointer can be upgraded while the reader's cache or
/// the caller holds a strong pointer. A weak root read with `from_bytes`
/// expires when the temporary reader is dropped.
/// Back-references to objects still being decoded return `InvalidData`.
pub trait JavaReadable {
    /// The value produced by the read.
    type Item;

    /// Reads one value from an initialized stream. The object implementation
    /// checks the class descriptor before invoking the class-data callback.
    fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Item>;
}

/// Convenience entry point for reading a [`JavaReadable`] value directly
/// from a byte slice containing a Java serialization stream.
pub trait JavaReadableExt<T> {
    /// Creates a reader from bytes containing a Java stream header and reads
    /// the first value.
    fn from_bytes(bytes: &[u8]) -> io::Result<T>;
}

impl<T: JavaDeserializable + JavaObject + Clone + 'static> JavaReadable for T {
    type Item = T;

    fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Item> {
        Reader::read(r)
    }
}

macro_rules! impl_java_readable {
    ($($ty:ty),* $(,)?) => {
        $(
            impl JavaReadable for $ty {
                type Item = Self;

                fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
                    Reader::read(r)
                }
            }
        )*
    };
}

impl_java_readable!(
    bool, char, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64, AtomString, String,
);

impl<T> JavaReadableExt<T> for T
where
    T: JavaReadable<Item = T>,
{
    fn from_bytes(bytes: &[u8]) -> io::Result<T> {
        let mut r = ObjectReader::new(bytes)?;
        T::read_from(&mut r)
    }
}

/// Reads Java null as `None` and delegates present values to `T`.
impl<T: JavaReadable> JavaReadable for Option<T> {
    type Item = Option<T::Item>;

    fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Item> {
        if r.read_null()? {
            Ok(None)
        } else {
            T::read_from(r).map(Some)
        }
    }
}

impl JavaReadable for () {
    type Item = Self;

    fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        if r.read_null()? {
            Ok(())
        } else {
            Err(io::Error::new(io::ErrorKind::InvalidData, "expected null"))
        }
    }
}

macro_rules! impl_weak_readable {
    ($module:ident, $strong:ident) => {
        impl<R: io::Read, T> Reader<std::$module::Weak<T>> for ObjectReader<R>
        where
            T: JavaObject + JavaDeserializable + 'static,
        {
            fn read(&mut self) -> io::Result<std::$module::Weak<T>> {
                if self.read_null()? {
                    return Ok(std::$module::Weak::new());
                }
                let strong: $strong<T> = self.read()?;
                Ok($strong::downgrade(&strong))
            }
        }

        impl<T> JavaReadable for std::$module::Weak<T>
        where
            T: JavaObject + JavaDeserializable + 'static,
        {
            type Item = Self;

            fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
                Reader::read(r)
            }
        }
    };
}

impl_weak_readable!(rc, Rc);
impl_weak_readable!(sync, Arc);

impl<R> Reader<bool> for ObjectReader<R>
where
    R: io::Read,
{
    fn read(&mut self) -> io::Result<bool> {
        let i = self.get_u8()?;
        Ok(i == 1)
    }
}

impl<R> Reader<char> for ObjectReader<R>
where
    R: io::Read,
{
    fn read(&mut self) -> io::Result<char> {
        let u = self.get_u16()?;
        std::char::from_u32(u as u32).ok_or_else(|| io::Error::from(io::ErrorKind::InvalidData))
    }
}

macro_rules! impl_primitive_reader {
    ($ty:ty, $get:ident) => {
        impl<W> Reader<$ty> for ObjectReader<W>
        where
            W: io::Read,
        {
            fn read(&mut self) -> io::Result<$ty> {
                self.$get()
            }
        }
    };
}

impl_primitive_reader!(u8, get_u8);
impl_primitive_reader!(u16, get_u16);
impl_primitive_reader!(u32, get_u32);
impl_primitive_reader!(u64, get_u64);
impl_primitive_reader!(i8, get_i8);
impl_primitive_reader!(i16, get_i16);
impl_primitive_reader!(i32, get_i32);
impl_primitive_reader!(i64, get_i64);
impl_primitive_reader!(f32, get_f32);
impl_primitive_reader!(f64, get_f64);

impl<R> Reader<AtomString> for ObjectReader<R>
where
    R: io::Read,
{
    fn read(&mut self) -> io::Result<AtomString> {
        self.get_string()
    }
}

impl<R> Reader<String> for ObjectReader<R>
where
    R: io::Read,
{
    fn read(&mut self) -> io::Result<String> {
        self.get_string().map(|it| it.to_string())
    }
}

impl<R, T> Reader<T> for ObjectReader<R>
where
    T: JavaObject + JavaDeserializable + Clone + 'static,
    R: io::Read,
{
    fn read(&mut self) -> io::Result<T> {
        self.read_object_value()
    }
}

impl<R: io::Read> ObjectReader<R> {
    fn read_object_value<T>(&mut self) -> io::Result<T>
    where
        T: JavaObject + JavaDeserializable + Clone + 'static,
    {
        let result = self.with_block_data_mode(false, |r| {
            if let Some(handle) = r.read_object_reference()? {
                return r.resolve_object_reference(handle);
            }

            let class = r.begin_object()?;
            if class != T::class() {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let handle = r.alloc_handle();
            let previous = r.current_object.replace(handle);
            let value = r.read_class_data::<T>(&class);
            r.current_object = previous;
            let value = value?;
            r.object_handles
                .insert(handle, (class, Box::new(value.clone())));
            Ok(value)
        });
        if result.is_err() {
            self.reference_read_failed = true;
            self.object_handles.clear();
        }
        result
    }

    /// Reads an object field that uses a reference to its enclosing object as a sentinel.
    /// Other references must resolve to completed objects of the same Rust type.
    pub fn read_object_field<T>(&mut self) -> io::Result<ObjectField<T>>
    where
        T: JavaReadable<Item = T> + Clone + 'static,
    {
        self.with_block_data_mode(false, |r| {
            if r.read_null()? {
                return Ok(ObjectField::Null);
            }
            if r.peek()? == TC_REFERENCE {
                let handle = r.with_lookahead(Self::read_object_reference)?;
                if handle.is_some() && handle == r.current_object {
                    r.read_object_reference()?;
                    return Ok(ObjectField::SelfReference);
                }
            }
            T::read_from(r).map(ObjectField::Value)
        })
    }

    fn read_object_reference(&mut self) -> io::Result<Option<u32>> {
        if self.peek()? != TC_REFERENCE {
            return Ok(None);
        }
        self.advance(1)?;
        self.get_u32().map(Some)
    }

    fn resolve_object_reference<T: Clone + 'static>(&self, handle: u32) -> io::Result<T> {
        self.object_handles
            .get(&handle)
            .and_then(|(_, object)| object.downcast_ref::<T>())
            .cloned()
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "invalid or unresolved object reference",
                )
            })
    }

    /// Reads a single class's data without consuming an object header or handle.
    pub(crate) fn read_class_data<T: JavaDeserializable>(
        &mut self,
        class: &Class,
    ) -> io::Result<T> {
        let custom = class.flags().contains(ClassFlags::WRITE_METHOD);
        self.with_block_data_mode(custom, |r| {
            let value = T::read_object(r)?;
            if custom {
                r.end_custom_data()?;
            }
            Ok(value)
        })
    }
}

macro_rules! impl_array_reader {
    ($ty:ty, $class:ident) => {
        impl<R: io::Read> ArrayReader<$ty> for ObjectReader<R> {
            fn read_all(&mut self) -> io::Result<Vec<$ty>> {
                // The array length and elements follow the descriptor in raw mode.
                self.with_block_data_mode(false, |r| {
                    if r.begin_array()? != Class::$class() {
                        return Err(io::ErrorKind::InvalidData.into());
                    }
                    r.alloc_handle();
                    let size = r.get_i32()?;
                    if size < 0 {
                        return Err(io::ErrorKind::InvalidData.into());
                    }
                    let mut items = Vec::new();
                    for _ in 0..size {
                        items.push(Reader::<$ty>::read(r)?);
                    }
                    Ok(items)
                })
            }
        }
    };
}
impl_array_reader!(bool, class_of_boolean_array);
impl_array_reader!(u8, class_of_byte_array);
impl_array_reader!(i8, class_of_byte_array);
impl_array_reader!(u16, class_of_short_array);
impl_array_reader!(i16, class_of_short_array);
impl_array_reader!(u32, class_of_int_array);
impl_array_reader!(i32, class_of_int_array);
impl_array_reader!(u64, class_of_long_array);
impl_array_reader!(i64, class_of_long_array);
impl_array_reader!(usize, class_of_long_array);
impl_array_reader!(isize, class_of_long_array);
impl_array_reader!(f32, class_of_float_array);
impl_array_reader!(f64, class_of_double_array);
impl_array_reader!(String, class_of_string_array);

impl<R: io::Read> Reader<usize> for ObjectReader<R> {
    fn read(&mut self) -> io::Result<usize> {
        usize::try_from(self.get_u64()?).map_err(|_| io::ErrorKind::InvalidData.into())
    }
}
impl<R: io::Read> Reader<isize> for ObjectReader<R> {
    fn read(&mut self) -> io::Result<isize> {
        isize::try_from(self.get_i64()?).map_err(|_| io::ErrorKind::InvalidData.into())
    }
}

impl<R, T> ArrayReader<T> for ObjectReader<R>
where
    T: JavaObject + JavaReadable<Item = T>,
    R: io::Read,
{
    fn read_all(&mut self) -> io::Result<Vec<T>> {
        // Read the array in raw mode. Each element enters its own class-data
        // mode through read_from.
        self.with_block_data_mode(false, |r| {
            let class = r.begin_array()?;
            let t_class = Class::class_of_array(&T::class());
            if t_class != class {
                return Err(io::Error::from(io::ErrorKind::InvalidData));
            }

            let _h = r.alloc_handle();

            let size = r.get_i32()?;
            if size < 0 {
                return Err(io::ErrorKind::InvalidData.into());
            }
            let mut items = Vec::<T>::new();
            for _ in 0..size {
                let next = T::read_from(r)?;
                items.push(next);
            }

            Ok(items)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Class, Field, JavaObject, JavaSerializable, JavaWriteable, ObjectWriter, Reader, Writer,
    };
    use once_cell::sync::Lazy;
    use std::io;
    use std::sync::Arc;

    #[derive(Clone)]
    struct RefDemo {
        id: i64,
        link: Option<Arc<RefDemo>>,
        data: String,
    }

    impl JavaObject for RefDemo {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.RefDemo", 8952467648642045509)
                    .field(Field::builder("id").long())
                    .field(Field::builder("data").string())
                    .field(Field::builder("link").object("Lcom/example/RefDemo;"))
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for RefDemo {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.id.write_to(w)?;
            self.data.write_to(w)?;

            match &self.link {
                None => {
                    w.write(())?;
                }
                Some(link) => {
                    link.write_to(w)?;
                }
            }

            Ok(())
        }
    }

    impl JavaDeserializable for RefDemo {
        fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
            Ok(Self {
                id: r.read()?,
                data: r.read()?,
                link: if r.read_null()? {
                    None
                } else {
                    Some(r.read()?)
                },
            })
        }
    }

    #[test]
    fn test_read_completed_object_reference() -> io::Result<()> {
        let original = Arc::new(RefDemo {
            id: 1,
            link: None,
            data: String::new(),
        });
        let mut bytes = Vec::new();
        {
            let mut writer = ObjectWriter::new(&mut bytes as &mut dyn io::Write)?;
            original.write_to(&mut writer)?;
            original.write_to(&mut writer)?;
        }
        let mut reader = ObjectReader::new(bytes.as_slice())?;
        let first: Arc<RefDemo> = reader.read()?;
        let second: Arc<RefDemo> = reader.read()?;
        assert!(Arc::ptr_eq(&first, &second));

        let mut reader = ObjectReader::new(bytes.as_slice())?;
        let mut first: RefDemo = reader.read()?;
        first.id = 2;
        let second: RefDemo = reader.read()?;
        assert_eq!(second.id, 1);
        Ok(())
    }

    #[test]
    fn test_read_cycle_returns_invalid_data() -> anyhow::Result<()> {
        for json in [
            r#"{"id":1,"data":"first","link":{"$ref":".."}}"#,
            r#"{"id":1,"data":"first","link":{"id":2,"data":"second","link":{"$ref":"$"}}}"#,
        ] {
            let bytes = crate::testkit::serialize(
                RefDemo::class().name(),
                &["testdata/RefDemo.java"],
                json,
            )?;
            let mut reader = ObjectReader::new(bytes.as_slice())?;
            let Err(err) = Arc::<RefDemo>::read_from(&mut reader) else {
                panic!("expected the cycle to fail");
            };
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            assert_eq!(err.to_string(), "invalid or unresolved object reference");
            assert!(reader.object_handles.is_empty());
            assert_eq!(
                reader.peek().unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
        Ok(())
    }
}
