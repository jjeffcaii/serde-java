use super::{
    Class, ClassFlags, JavaDeserializable, JavaObject, JavaSerializable, ObjectReader, ObjectWriter,
};
use std::fmt::{Debug, Formatter};
use std::{fmt, io};

pub trait Extends<P: Sized>: Sized {
    fn extends(self, parent: P) -> ExtendsLayout<Self, P>;
}

impl<T, P> Extends<P> for T {
    fn extends(self, parent: P) -> ExtendsLayout<Self, P> {
        ExtendsLayout::new(self, parent)
    }
}

/// A Java object composed of a subclass and its serializable superclass data.
///
/// The subclass descriptor must declare the superclass represented by `P`.
/// For a deeper hierarchy, use another `ExtendsLayout` as `P`.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct ExtendsLayout<T, P> {
    this: T,
    parent: P,
}

impl<T, P> ExtendsLayout<T, P> {
    pub(crate) fn new(this: T, parent: P) -> Self {
        Self { this, parent }
    }

    pub fn this(&self) -> &T {
        &self.this
    }

    pub fn parent(&self) -> &P {
        &self.parent
    }

    pub fn this_mut(&mut self) -> &mut T {
        &mut self.this
    }

    pub fn parent_mut(&mut self) -> &mut P {
        &mut self.parent
    }
}

impl<T, P> Debug for ExtendsLayout<T, P>
where
    T: fmt::Debug,
    P: fmt::Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExtendsLayout")
            .field("this", &self.this)
            .field("parent", &self.parent)
            .finish()
    }
}

impl<T, P> Into<(T, P)> for ExtendsLayout<T, P> {
    fn into(self) -> (T, P) {
        (self.this, self.parent)
    }
}

impl<T: JavaObject, P: JavaObject> JavaObject for ExtendsLayout<T, P> {
    fn class() -> Class {
        T::class()
    }
}

impl<T, P> JavaDeserializable for ExtendsLayout<T, P>
where
    T: JavaObject + JavaDeserializable,
    P: JavaObject + JavaDeserializable,
{
    fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        let parent_class = P::class();
        if T::class().super_class() != Some(&parent_class) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "superclass descriptor does not match the inheritance layout",
            ));
        }

        let parent = r.read_class_data::<P>(&parent_class)?;
        let this = T::read_object(r)?;
        Ok(Self::new(this, parent))
    }
}

impl<T, P> JavaSerializable for ExtendsLayout<T, P>
where
    T: JavaSerializable + JavaObject,
    P: JavaSerializable + JavaObject,
{
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.this.write_fields(w)
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.parent.write_object(w)?;
        if P::class().flags().contains(ClassFlags::WRITE_METHOD) {
            w.end()?;
        }
        self.this.write_object(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Field, JavaReadableExt, JavaWriteable, JavaWriteableExt, Reader, Writer};
    use once_cell::sync::Lazy;
    use serde_json::json;

    #[derive(Clone)]
    struct PojoA {
        id: i32,
    }

    impl JavaObject for PojoA {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.PojoA", -4387630733789281459)
                    .field(Field::builder("id").int())
                    .super_class(PojoB::class())
                    .build()
            });

            Clone::clone(&CLASS)
        }
    }

    impl JavaDeserializable for PojoA {
        fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
            Ok(Self { id: r.read()? })
        }
    }

    impl JavaSerializable for PojoA {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            w.write(self.id)?;
            Ok(())
        }
    }

    #[derive(Clone)]
    struct PojoB {
        name: String,
    }

    impl JavaObject for PojoB {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.PojoB", 311662489269302022)
                    .field(Field::builder("name").string())
                    .build()
            });

            Clone::clone(&CLASS)
        }
    }

    impl JavaDeserializable for PojoB {
        fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
            Ok(Self { name: r.read()? })
        }
    }

    impl JavaSerializable for PojoB {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.name.write_to(w)?;
            Ok(())
        }
    }

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_serialize() -> anyhow::Result<()> {
        init();

        let a = PojoA { id: 0xff };
        let b = PojoB {
            name: "helloworld".to_string(),
        };

        let expect = {
            let value = json!({
                "id": &a.id,
                "name": &b.name,
            });

            crate::testkit::serialize(
                PojoA::class().name(),
                &["testdata/PojoA.java", "testdata/PojoB.java"],
                &value.to_string(),
            )?
        };

        let c = a.extends(b);

        let actual = c.to_bytes()?;

        assert_eq!(&expect, &actual);
        let decoded = ExtendsLayout::<PojoA, PojoB>::from_bytes(&expect)?;
        assert_eq!(decoded.this().id, c.this().id);
        assert_eq!(decoded.parent().name, c.parent().name);

        let Err(err) = ExtendsLayout::<PojoA, PojoA>::from_bytes(&expect) else {
            panic!("expected a mismatched superclass to fail");
        };
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        Ok(())
    }

    #[derive(Clone)]
    struct A {
        a: String,
    }

    impl JavaObject for A {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.A", 5993405657316421481)
                    .field(Field::builder("a").string())
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaDeserializable for A {
        fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
            Ok(Self { a: r.read()? })
        }
    }

    impl JavaSerializable for A {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.a.write_to(w)?;
            Ok(())
        }
    }

    #[derive(Clone)]
    struct B {
        b: String,
    }

    impl JavaObject for B {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.B", 7601936770627721045)
                    .super_class(A::class())
                    .field(Field::builder("b").string())
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaDeserializable for B {
        fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
            Ok(Self { b: r.read()? })
        }
    }

    impl JavaSerializable for B {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.b.write_to(w)?;
            Ok(())
        }
    }

    #[derive(Clone)]
    struct C {
        c: String,
    }

    impl JavaObject for C {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.C", 1714748359461003911)
                    .super_class(B::class())
                    .field(Field::builder("c").string())
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaDeserializable for C {
        fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
            Ok(Self { c: r.read()? })
        }
    }

    impl JavaSerializable for C {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.c.write_to(w)?;
            Ok(())
        }
    }

    #[test]
    fn test_c_extends_b_extends_a() -> anyhow::Result<()> {
        init();

        let a = A {
            a: "fake-a".to_string(),
        };
        let b = B {
            b: "fake-b".to_string(),
        };
        let c = C {
            c: "fake-c".to_string(),
        };

        let expect = {
            let json = json!({
                "a": &a.a,
                "b": &b.b,
                "c": &c.c,
            })
            .to_string();
            crate::testkit::serialize(
                C::class().name(),
                &["testdata/A.java", "testdata/B.java", "testdata/C.java"],
                &json,
            )?
        };

        let c_b_a = c.extends(b.extends(a));

        let actual = c_b_a.to_bytes()?;

        assert_eq!(&expect, &actual);
        let decoded = ExtendsLayout::<C, ExtendsLayout<B, A>>::from_bytes(&expect)?;
        assert_eq!(decoded.this().c, c_b_a.this().c);
        assert_eq!(decoded.parent().this().b, c_b_a.parent().this().b);
        assert_eq!(decoded.parent().parent().a, c_b_a.parent().parent().a);

        Ok(())
    }

    #[test]
    fn test_read_custom_data_in_superclass_and_subclass() -> anyhow::Result<()> {
        use std::sync::Arc;

        struct Parent(i32);

        impl JavaObject for Parent {
            fn class() -> Class {
                Class::builder("ParentData", 1)
                    .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
                    .field(Field::builder("parent").int())
                    .build()
            }
        }

        impl JavaDeserializable for Parent {
            fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
                r.with_block_data_mode(false, Reader::read).map(Self)
            }
        }

        struct Child(i32, i32);

        impl JavaObject for Child {
            fn class() -> Class {
                Class::builder("ChildData", 2)
                    .super_class(Parent::class())
                    .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
                    .field(Field::builder("child").int())
                    .build()
            }
        }

        impl JavaDeserializable for Child {
            fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
                Ok(Self(
                    r.with_block_data_mode(false, Reader::read)?,
                    r.read()?,
                ))
            }
        }

        // ObjectOutputStream writes the same ChildData twice, then "after".
        // Both writeObject methods write default fields followed by one custom int.
        let bytes = hex::decode(concat!(
            "aced0005737200094368696c644461746100000000000000020300014900056368696c64",
            "7872000a506172656e74446174610000000000000001030001490006706172656e747870",
            "0000001377040000002a780000001777040000004d7871007e00027400056166746572",
        ))?;
        let mut reader = ObjectReader::new(bytes.as_slice())?;
        let first: Arc<ExtendsLayout<Child, Parent>> = reader.read()?;
        let second = reader.read()?;
        assert_eq!(first.parent().0, 19);
        assert_eq!((first.this().0, first.this().1), (23, 77));
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(Reader::<String>::read(&mut reader)?, "after");
        Ok(())
    }
}
