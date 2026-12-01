use super::misc::{read_boxed, write_boxed};
use serde_java::__private::once_cell::sync::Lazy;
use serde_java::{
    Adapter, Class, ClassFlags, Field, JavaDeserializable, JavaFieldsDeserializable, JavaObject,
    JavaReadable, JavaSerializable, JavaWriteable, ObjectReader, ObjectWriter, Reader,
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

impl<'a, T> Adapter for LinkedList<'a, T>
where
    T: Clone + Send + Sync + 'static + JavaWriteable + JavaReadable<Item = T>,
{
    type Target = Vec<T>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        LinkedList::from(input).write_to(w)
    }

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

impl<'a, T> Adapter for ArrayList<'a, T>
where
    T: Clone + Send + Sync + 'static + JavaWriteable + JavaReadable<Item = T>,
{
    type Target = Vec<T>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        ArrayList::from(input).write_to(w)
    }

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

    fn virtual_ptr(&self) -> Option<usize> {
        Some(usize::MAX - 1) // fixed pointer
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

    #[derive(Debug, Serialize, JavaSerialize)]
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

        let v = LinkedListDemo {
            id: -1,
            names: vec!["foo".into(), "bar".into(), "qux".into()],
            scores: vec![1.1, 2.2, 3.3],
        };

        info!("{:?}", v);

        let expect = {
            let json = serde_json::to_string(&v)?;
            testkit::serialize(
                LinkedListDemo::class().name(),
                &["testdata/LinkedListDemo.java"],
                &json,
            )?
        };

        let raw = v.to_bytes()?;

        assert_eq!(expect, raw);

        assert_eq!(
            "aced00057372001a636f6d2e6578616d706c652e4c696e6b65644c69737444656d6fd7c99192c561ddba02000349000269644c00056e616d65737400104c6a6176612f7574696c2f4c6973743b4c000673636f72657371007e00017870ffffffff737200146a6176612e7574696c2e4c696e6b65644c6973740c29535d4a6088220300007870770400000003740003666f6f740003626172740003717578787371007e00037704000000037372000f6a6176612e6c616e672e466c6f6174daedc9a2db3cf0ec02000146000576616c7565787200106a6176612e6c616e672e4e756d62657286ac951d0b94e08b02000078703f8ccccd7371007e0009400ccccd7371007e00094053333378",
            hex::encode(&raw)
        );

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
}
