use super::misc::{read_boxed, write_boxed};
use serde_java::__private::once_cell::sync::Lazy;
use serde_java::{
    Class, ClassFlags, CustomReader, CustomWriter, Field, JavaDeserializable,
    JavaFieldsDeserializable, JavaObject, JavaReadable, JavaSerializable, JavaWriteable,
    ObjectReader, ObjectWriter, Reader,
};
use std::ops::Deref;
use std::{fmt, io};

static CLASS_OF_LINKED_LIST: Lazy<Class> = Lazy::new(|| {
    Class::builder("java.util.LinkedList", 876323262645176354)
        .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
        .build()
});

#[derive(Clone)]
pub struct LinkedListOwned<T>(pub Vec<T>);

impl<T> From<Vec<T>> for LinkedListOwned<T> {
    fn from(value: Vec<T>) -> Self {
        Self(value)
    }
}

impl<T> From<LinkedListOwned<T>> for Vec<T> {
    fn from(value: LinkedListOwned<T>) -> Self {
        value.0
    }
}

impl<T> Deref for LinkedListOwned<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> fmt::Debug for LinkedListOwned<T>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS_OF_LINKED_LIST.name())?;
        f.debug_list().entries(self.0.iter()).finish()
    }
}

impl<T> fmt::Display for LinkedListOwned<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (i, next) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            fmt::Display::fmt(next, f)?;
        }
        f.write_str("]")
    }
}

impl<T> JavaObject for LinkedListOwned<T> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_LINKED_LIST)
    }
}

impl<T> JavaSerializable for LinkedListOwned<T>
where
    T: 'static + JavaWriteable,
{
    fn write_fields(&self, _w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        Ok(())
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.default_write_object(w)?;

        (self.0.len() as i32).write_to(w)?;

        for next in &self.0 {
            write_boxed(w, next)?;
        }

        Ok(())
    }
}

impl<T> JavaFieldsDeserializable for LinkedListOwned<T> {
    type Fields = ();

    fn read_fields<R: io::Read>(_r: &mut ObjectReader<R>) -> io::Result<Self::Fields> {
        Ok(())
    }
}

impl<T> JavaDeserializable for LinkedListOwned<T>
where
    T: 'static + JavaReadable<Item = T>,
{
    fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        Self::default_read_object(r)?;

        // LinkedList stores its size in the custom data block.
        let length: i32 = r.read()?;
        if length < 0 {
            return Err(io::ErrorKind::InvalidData.into());
        }

        let mut items = Vec::new();
        for _ in 0..length {
            items.push(read_boxed(r)?);
        }
        Ok(Self(items))
    }
}

pub struct LinkedList<'a, T>(pub &'a [T]);

impl<'a, T> fmt::Debug for LinkedList<'a, T>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS_OF_LINKED_LIST.name())?;
        f.debug_list().entries(self.0.iter()).finish()
    }
}

impl<'a, T> fmt::Display for LinkedList<'a, T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (i, next) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            fmt::Display::fmt(next, f)?;
        }
        f.write_str("]")
    }
}

impl<'a, T> From<&'a Vec<T>> for LinkedList<'a, T> {
    fn from(value: &'a Vec<T>) -> Self {
        Self::from(value.as_slice())
    }
}

impl<'a, T> From<&'a [T]> for LinkedList<'a, T> {
    fn from(value: &'a [T]) -> Self {
        Self(value)
    }
}

impl<'a, T> From<LinkedList<'a, T>> for Vec<T>
where
    T: Clone,
{
    fn from(value: LinkedList<'a, T>) -> Self {
        let mut v = Vec::with_capacity(value.0.len());
        for next in value.0 {
            v.push(Clone::clone(next));
        }
        v
    }
}

impl<'a, T> JavaObject for LinkedList<'a, T> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_LINKED_LIST)
    }
}

impl<'a, T> JavaSerializable for LinkedList<'a, T>
where
    T: 'static + JavaWriteable,
{
    fn write_fields(&self, _w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        Ok(())
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.default_write_object(w)?;

        (self.0.len() as i32).write_to(w)?;

        for next in self.0 {
            write_boxed(w, next)?;
        }

        Ok(())
    }
}

impl<'a, T> CustomWriter for LinkedList<'a, T>
where
    T: 'static + JavaWriteable,
{
    type Target = Vec<T>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        LinkedList::from(input).write_to(w)
    }
}

impl<'a, T> CustomReader for LinkedList<'a, T>
where
    T: Clone + 'static + JavaReadable<Item = T>,
{
    type Target = Vec<T>;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target> {
        LinkedListOwned::<T>::read_from(r).map(|it| it.into())
    }
}

static CLASS_OF_ARRAY_LIST: Lazy<Class> = Lazy::new(|| {
    Class::builder("java.util.ArrayList", 8683452581122892189)
        .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
        .field(Field::builder("size").int())
        .build()
});

#[derive(Clone)]
pub struct ArrayListOwned<T>(pub Vec<T>);

impl<T> fmt::Debug for ArrayListOwned<T>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS_OF_ARRAY_LIST.name())?;
        f.debug_list().entries(self.0.iter()).finish()
    }
}

impl<T> fmt::Display for ArrayListOwned<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (i, next) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            fmt::Display::fmt(next, f)?;
        }
        f.write_str("]")
    }
}

impl<T> From<Vec<T>> for ArrayListOwned<T> {
    fn from(value: Vec<T>) -> Self {
        Self(value)
    }
}

impl<T> From<ArrayListOwned<T>> for Vec<T> {
    fn from(value: ArrayListOwned<T>) -> Self {
        value.0
    }
}

impl<T> Deref for ArrayListOwned<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> JavaObject for ArrayListOwned<T> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_ARRAY_LIST)
    }
}

impl<T> JavaSerializable for ArrayListOwned<T>
where
    T: 'static + JavaWriteable,
{
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        (self.0.len() as i32).write_to(w)?;
        Ok(())
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.default_write_object(w)?;

        (self.0.len() as i32).write_to(w)?;

        for next in &self.0 {
            write_boxed(w, next)?;
        }

        Ok(())
    }
}

impl<T> JavaFieldsDeserializable for ArrayListOwned<T> {
    type Fields = i32;

    fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
    where
        R: io::Read,
    {
        r.read()
    }
}

impl<T> JavaDeserializable for ArrayListOwned<T>
where
    T: 'static + JavaReadable<Item = T>,
{
    fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
    where
        R: io::Read,
    {
        let length = Self::default_read_object(r)?;
        // Java writes a legacy capacity value here and uses the default size field.
        let _: i32 = r.read()?;
        if length < 0 {
            return Err(io::ErrorKind::InvalidData.into());
        }

        let mut items = Vec::new();
        for _ in 0..length {
            items.push(read_boxed(r)?);
        }
        Ok(Self(items))
    }
}

pub struct ArrayList<'a, T>(pub &'a [T]);

impl<'a, T> fmt::Debug for ArrayList<'a, T>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(CLASS_OF_ARRAY_LIST.name())?;
        f.debug_list().entries(self.0.iter()).finish()
    }
}

impl<'a, T> fmt::Display for ArrayList<'a, T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (i, next) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            fmt::Display::fmt(next, f)?;
        }
        f.write_str("]")
    }
}

impl<'a, T> From<&'a Vec<T>> for ArrayList<'a, T> {
    fn from(value: &'a Vec<T>) -> Self {
        From::from(value.as_slice())
    }
}

impl<'a, T> From<&'a [T]> for ArrayList<'a, T> {
    fn from(value: &'a [T]) -> Self {
        Self(value)
    }
}

impl<'a, T> From<ArrayList<'a, T>> for &'a [T] {
    fn from(value: ArrayList<'a, T>) -> Self {
        value.0
    }
}

impl<'a, T> From<ArrayList<'a, T>> for Vec<T>
where
    T: Clone,
{
    fn from(value: ArrayList<'a, T>) -> Self {
        let mut v = Vec::with_capacity(value.0.len());
        for next in value.0 {
            v.push(Clone::clone(next));
        }
        v
    }
}

impl<'a, T> JavaObject for ArrayList<'a, T> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_ARRAY_LIST)
    }
}

impl<'a, T> JavaSerializable for ArrayList<'a, T>
where
    T: 'static + JavaWriteable,
{
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        (self.0.len() as i32).write_to(w)?;
        Ok(())
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.default_write_object(w)?;

        (self.0.len() as i32).write_to(w)?;

        for next in self.0 {
            write_boxed(w, next)?;
        }

        Ok(())
    }
}

impl<'a, T> CustomWriter for ArrayList<'a, T>
where
    T: 'static + JavaWriteable,
{
    type Target = Vec<T>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        ArrayList::from(input).write_to(w)
    }
}

impl<'a, T> CustomReader for ArrayList<'a, T>
where
    T: Clone + 'static + JavaReadable<Item = T>,
{
    type Target = Vec<T>;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target> {
        ArrayListOwned::<T>::read_from(r).map(|it| it.into())
    }
}

static CLASS_OF_EMPTY_LIST: Lazy<Class> =
    Lazy::new(|| Class::builder("java.util.Collections$EmptyList", 8842843931221139166).build());

#[derive(Clone, Default)]
pub struct EmptyList;

impl JavaObject for EmptyList {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_EMPTY_LIST)
    }
}

impl JavaSerializable for EmptyList {
    fn write_fields(&self, _w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        Ok(())
    }
}

impl JavaDeserializable for EmptyList {
    fn read_object<R>(_: &mut ObjectReader<R>) -> io::Result<Self>
    where
        R: io::Read,
    {
        Ok(EmptyList)
    }
}

/// An owned Java list backed by a Rust `Vec<T>`.
///
/// Reading uses the concrete class in the stream. It accepts
/// `java.util.ArrayList`, `java.util.LinkedList`, and
/// `java.util.Collections$EmptyList`. The empty-list class becomes an empty
/// vector. Unsupported classes return [`std::io::ErrorKind::InvalidData`].
/// Writing always uses `java.util.ArrayList`, including for empty lists.
/// Use `List<Option<T>>` for nullable elements. Each `None` corresponds to
/// a Java `null` element at the same position.
///
/// Use `List<T>` directly as a value, or use it as a field adapter for
/// `Vec<T>` and `Option<Vec<T>>`. Declare the Java field as
/// `Ljava/util/List;` and select the adapter with `with` for both directions,
/// `ser_with` for writing, or `de_with` for reading. To accept Java `null`
/// in a derived field, use `Option<Vec<T>>`.
///
/// # Examples
///
/// ```
/// use serde_java::{JavaDeserialize, JavaReadableExt, JavaSerialize, JavaWriteableExt};
///
/// #[derive(Clone, JavaSerialize, JavaDeserialize)]
/// #[java(class = "example.Names", serial_version_uid = 1)]
/// struct Names {
///     #[java(signature = "Ljava/util/List;", with = "serde_java_ext::java::util::List")]
///     values: Option<Vec<String>>,
/// }
///
/// let names = Names { values: Some(vec!["Ada".to_owned()]) };
/// let bytes = names.to_bytes()?;
/// assert_eq!(Names::from_bytes(&bytes)?.values, names.values);
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Default, Clone, Eq, PartialEq, Hash)]
pub struct List<T>(pub Vec<T>);

impl<T> fmt::Debug for List<T>
where
    T: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("java.util.List")?;
        f.debug_list().entries(self.0.iter()).finish()
    }
}

impl<T> fmt::Display for List<T>
where
    T: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[")?;
        for (i, next) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            fmt::Display::fmt(next, f)?;
        }
        f.write_str("]")
    }
}

impl<T> Deref for List<T> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> From<Vec<T>> for List<T> {
    fn from(value: Vec<T>) -> Self {
        Self(value)
    }
}

impl<T> From<List<T>> for Vec<T> {
    fn from(value: List<T>) -> Self {
        value.0
    }
}

impl<T> JavaObject for List<T> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_ARRAY_LIST)
    }
}

impl<T> JavaWriteable for List<T>
where
    T: 'static + JavaWriteable,
{
    fn write_to(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        ArrayList::from(&self.0).write_to(w)
    }
}

impl<T> JavaReadable for List<T>
where
    T: 'static + Clone + JavaReadable<Item = T>,
{
    type Item = List<T>;

    fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Item> {
        if let Some(class) = r.peek_class()? {
            if class == *CLASS_OF_ARRAY_LIST {
                return Ok(Self(ArrayListOwned::<T>::read_from(r)?.into()));
            }
            if class == *CLASS_OF_LINKED_LIST {
                return Ok(Self(LinkedListOwned::<T>::read_from(r)?.into()));
            }
            if class == *CLASS_OF_EMPTY_LIST {
                let _ = EmptyList::read_from(r)?;
                return Ok(Self(vec![]));
            }
            warn!("class '{}' is unsupported yet!", class.name());
        }

        Err(io::ErrorKind::InvalidData.into())
    }
}

impl<T> CustomWriter for List<T>
where
    T: 'static + JavaWriteable,
{
    type Target = Vec<T>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        ArrayList::from(input).write_to(w)
    }
}

impl<T> CustomReader for List<T>
where
    T: Clone + 'static + JavaReadable<Item = T>,
{
    type Target = Vec<T>;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target> {
        List::<T>::read_from(r).map(|it| it.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit;
    use serde::Serialize;
    use serde_java::{JavaDeserialize, JavaReadableExt, JavaSerialize, JavaWriteableExt};
    use std::io;

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_empty_list() -> anyhow::Result<()> {
        init();

        let input = EmptyList;

        let raw = input.to_bytes()?;
        assert_eq!(
            "aced00057372001f6a6176612e7574696c2e436f6c6c656374696f6e7324456d7074794c6973747ab817b43ca79ede0200007870",
            hex::encode(&raw)
        );

        let _ = EmptyList::from_bytes(&raw)?;

        Ok(())
    }

    #[test]
    fn test_linked_list() -> anyhow::Result<()> {
        init();

        let origin = ["foo".to_string(), "bar".to_string(), "qux".to_string()];

        let expect = {
            let json = serde_json::to_string(&origin)?;
            testkit::serialize(LinkedList::<()>::class().name(), &[], &json)?
        };

        let l = LinkedList::from(&origin[..]);

        info!("debug: {:?}", l);
        info!("display: {}", l);

        let actual = l.to_bytes()?;

        assert_eq!(expect, actual);
        let deserialized = LinkedListOwned::<String>::from_bytes(&expect)?;
        assert_eq!(deserialized.0, origin);

        info!("deserialized: [{}]", deserialized.join(","));

        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Serialize, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.LinkedListDemo",serial_version_uid=-2897624825673425478)]
    struct LinkedListDemo {
        id: i32,
        #[java(signature = "Ljava/util/List;", with = "crate::java::util::LinkedList")]
        names: Vec<String>,
        #[java(signature = "Ljava/util/List;", with = "crate::java::util::LinkedList")]
        scores: Vec<f32>,
    }

    #[test]
    fn test_linked_list_in_fields() -> anyhow::Result<()> {
        init();

        let origin = LinkedListDemo {
            id: -1,
            names: vec!["foo".into(), "bar".into(), "qux".into()],
            scores: vec![1.1, 2.2, 3.3],
        };

        info!("{:?}", origin);

        let expect = {
            let json = serde_json::to_string(&origin)?;
            testkit::serialize(
                LinkedListDemo::class().name(),
                &["testdata/LinkedListDemo.java"],
                &json,
            )?
        };

        let raw = origin.to_bytes()?;
        assert_eq!(expect, raw);

        let de = LinkedListDemo::from_bytes(&raw)?;
        assert_eq!(origin, de);

        Ok(())
    }

    #[test]
    fn test_array_list() -> anyhow::Result<()> {
        init();

        let origin = [
            "foo".to_string(),
            "bar".to_string(),
            "baz".to_string(),
            "qux".to_string(),
            "gob".to_string(),
        ];
        let input = ArrayList::from(&origin[..]);

        info!("debug: {:?}", input);
        info!("display: {}", input);

        let expect = {
            let json = serde_json::to_string(&origin)?;
            testkit::serialize(ArrayList::<()>::class().name(), &[], &json)?
        };

        let actual = input.to_bytes()?;

        assert_eq!(expect, actual);
        let deserialized = ArrayListOwned::<String>::from_bytes(&actual)?;
        assert_eq!(deserialized.0, origin);

        info!("deserialized: [{}]", deserialized.join(","));

        Ok(())
    }

    #[derive(Clone, Debug, PartialEq, Serialize, JavaSerialize, JavaDeserialize)]
    #[java(
        class = "com.example.ArrayListDemo",
        serial_version_uid = 3153513349080412905
    )]
    struct ArrayListDemo {
        id: i32,
        #[java(signature = "Ljava/util/List;", with = "crate::java::util::ArrayList")]
        names: Option<Vec<String>>,
        #[java(signature = "Ljava/util/List;", with = "crate::java::util::ArrayList")]
        scores: Option<Vec<i32>>,
    }

    #[test]
    fn test_array_list_in_fields() -> anyhow::Result<()> {
        init();

        for next in [
            // check null names
            ArrayListDemo {
                id: 0xffff,
                names: None,
                scores: None,
            },
            // check non-null names
            ArrayListDemo {
                id: 0xffff,
                names: Some(vec!["foo".into(), "bar".into(), "qux".into()]),
                scores: Some(vec![1, 2, 3]),
            },
        ] {
            info!("{:?}", next);

            let expect = {
                let json = serde_json::to_string(&next)?;
                testkit::serialize(
                    ArrayListDemo::class().name(),
                    &["testdata/ArrayListDemo.java"],
                    &json,
                )?
            };

            let actual = next.to_bytes()?;

            assert_eq!(expect, actual);
            assert_eq!(next, ArrayListDemo::from_bytes(&expect)?);
        }

        Ok(())
    }

    #[test]
    fn test_lists_with_optional_elements() -> anyhow::Result<()> {
        let strings = vec![Some("foo".to_owned()), None, Some("bar".to_owned())];
        let numbers = vec![Some(42_i32), None, Some(-7)];
        let array_bytes = testkit::serialize("java.util.ArrayList", &[], r#"["foo",null,"bar"]"#)?;
        let linked_bytes = testkit::serialize("java.util.LinkedList", &[], "[42,null,-7]")?;

        assert_eq!(array_bytes, List::from(strings.clone()).to_bytes()?);
        assert_eq!(strings, ArrayListOwned::from_bytes(&array_bytes)?.0);
        assert_eq!(strings, List::from_bytes(&array_bytes)?.0);

        assert_eq!(linked_bytes, LinkedList::from(&numbers).to_bytes()?);
        assert_eq!(numbers, LinkedListOwned::from_bytes(&linked_bytes)?.0);
        assert_eq!(numbers, List::from_bytes(&linked_bytes)?.0);
        Ok(())
    }

    #[test]
    fn test_list_in_list() -> io::Result<()> {
        init();

        {
            let l = LinkedListOwned::from(vec![
                ArrayListOwned::from(vec![1i32]),
                ArrayListOwned::from(vec![2, 22]),
                ArrayListOwned::from(vec![3, 33, 333]),
            ]);
            let raw = l.to_bytes()?;

            assert_eq!(
                "aced0005737200146a6176612e7574696c2e4c696e6b65644c6973740c29535d4a6088220300007870770400000003737200136a6176612e7574696c2e41727261794c6973747881d21d99c7619d03000149000473697a65787000000001770400000001737200116a6176612e6c616e672e496e746567657212e2a0a4f781873802000149000576616c7565787200106a6176612e6c616e672e4e756d62657286ac951d0b94e08b020000787000000001787371007e0002000000027704000000027371007e0004000000027371007e000400000016787371007e0002000000037704000000037371007e0004000000037371007e0004000000217371007e00040000014d7878",
                hex::encode(&raw),
            );
        }

        {
            let l = ArrayListOwned::from(vec![
                ArrayListOwned::from(vec![1i32]),
                ArrayListOwned::from(vec![2, 22]),
                ArrayListOwned::from(vec![3, 33, 333]),
            ]);

            let raw = l.to_bytes()?;

            assert_eq!(
                "aced0005737200136a6176612e7574696c2e41727261794c6973747881d21d99c7619d03000149000473697a657870000000037704000000037371007e000000000001770400000001737200116a6176612e6c616e672e496e746567657212e2a0a4f781873802000149000576616c7565787200106a6176612e6c616e672e4e756d62657286ac951d0b94e08b020000787000000001787371007e0000000000027704000000027371007e0003000000027371007e000300000016787371007e0000000000037704000000037371007e0003000000037371007e0003000000217371007e00030000014d7878",
                hex::encode(&raw),
            );
        }

        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Serialize, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.LinkedListDemo",serial_version_uid=-2897624825673425478)]
    struct LinkedListDemo2 {
        id: i32,
        #[java(signature = "Ljava/util/List;", with = "crate::java::util::List")]
        names: Option<Vec<String>>,
        #[java(
            signature = "Ljava/util/List;",
            ser_with = "crate::java::util::ArrayList",
            de_with = "crate::java::util::LinkedList"
        )]
        scores: Option<Vec<f32>>,
    }

    #[test]
    fn test_auto_list_de() -> anyhow::Result<()> {
        init();

        let origin = LinkedListDemo2 {
            id: -1,
            names: Some(vec!["foo".into(), "bar".into(), "qux".into()]),
            scores: Some(vec![1.1, 2.2, 3.3]),
        };

        info!("{:?}", origin);

        let ser_in_java = {
            let json = serde_json::to_string(&origin)?;
            testkit::serialize(
                LinkedListDemo2::class().name(),
                &["testdata/LinkedListDemo.java"],
                &json,
            )?
        };

        let ser_in_rust = origin.to_bytes()?;
        assert_ne!(ser_in_java, ser_in_rust);

        let de = LinkedListDemo2::from_bytes(&ser_in_java)?;
        assert_eq!(origin, de);

        Ok(())
    }

    #[test]
    fn test_auto_list_de_null() -> anyhow::Result<()> {
        init();

        let ser_in_java = {
            testkit::serialize(
                LinkedListDemo2::class().name(),
                &["testdata/LinkedListDemo.java"],
                r#"{"id":123,"names":null,"values":null}"#,
            )?
        };

        let de = LinkedListDemo2::from_bytes(&ser_in_java)?;
        assert_eq!(123, de.id);
        assert!(de.names.is_none());
        assert!(de.scores.is_none());

        Ok(())
    }
}
