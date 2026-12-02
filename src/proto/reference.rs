use super::flags::TC_REFERENCE;
use super::{
    JavaDeserializable, JavaObject, JavaReadable, JavaSerializable, JavaWriteable, ObjectReader,
    ObjectView, ObjectWriter,
};
use crate::Class;
use parking_lot::{
    MappedRwLockReadGuard, MappedRwLockWriteGuard, RwLock, RwLockReadGuard, RwLockWriteGuard,
};
use std::any::Any;
use std::sync::Arc;
use std::{fmt, io};

/// A shared Java object. Use `Reference<T>` for fields that need shared
/// identity and for back-references to objects still being decoded.
///
/// Strong reference cycles must be broken explicitly to release their objects.
#[deprecated]
pub struct Reference<T>(Arc<RwLock<Option<T>>>);

impl<T> fmt::Debug for Reference<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reference")
            .field("key", &self.key())
            .finish()
    }
}

impl<T> fmt::Display for Reference<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Reference({})", self.key())
    }
}

impl<T> Reference<T> {
    #[inline]
    pub fn new(t: T) -> Self {
        Self(Arc::new(RwLock::new(Some(t))))
    }

    pub fn id(&self) -> ReferenceID {
        let key = self.key();
        ReferenceID(key)
    }

    #[inline]
    pub(crate) fn key(&self) -> usize {
        Arc::as_ptr(&self.0) as usize
    }

    #[inline]
    /// Panics if called on a back-reference whose object is still being read.
    pub fn borrow(&self) -> MappedRwLockReadGuard<'_, T> {
        RwLockReadGuard::map(self.0.read(), |value| {
            value.as_ref().expect("reference is not initialized")
        })
    }

    #[inline]
    /// Panics if called on a back-reference whose object is still being read.
    pub fn borrow_mut(&self) -> MappedRwLockWriteGuard<'_, T> {
        RwLockWriteGuard::map(self.0.write(), |value| {
            value.as_mut().expect("reference is not initialized")
        })
    }

    /// Returns whether both references point to the same object.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> From<T> for Reference<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<T> Clone for Reference<T> {
    fn clone(&self) -> Self {
        let inner = Clone::clone(&self.0);
        Reference(inner)
    }
}

impl<T> JavaWriteable for Reference<T>
where
    T: JavaSerializable + JavaObject + 'static,
{
    fn write_to(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        // A back-reference can reach this lock again while its object is being written.
        let guard = self.0.read_recursive();
        let borrowed = guard.as_ref().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "reference is not initialized")
        })?;

        // 1. write reference key directly for T:Key
        if let Some(k) = (borrowed as &dyn Any).downcast_ref::<ReferenceID>() {
            match w.object_handles.get(&k.0) {
                None => panic!("cannot found ref"),
                Some(h) => {
                    return w.write_reference(*h);
                }
            }
        }

        // 2. write automatically
        let key = self.key();
        let class = T::class();
        let obj = ObjectView::<T, ()>::builder(class, borrowed)
            .key(key)
            .build();

        obj.write_to(w)?;

        Ok(())
    }
}

impl<T: JavaObject> JavaObject for Reference<T> {
    fn class() -> Class {
        T::class()
    }
}

impl<T> Reference<T>
where
    T: JavaObject + JavaDeserializable + 'static,
{
    pub(crate) fn read_owned<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<T>
    where
        T: Clone,
    {
        Self::read_with(
            r,
            |reference, value| {
                let cached = value.clone();
                *reference.0.write() = Some(cached);
                value
            },
            |reference| {
                reference.0.read().as_ref().cloned().ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "object reference is not initialized",
                    )
                })
            },
        )
    }

    fn read_with<R: io::Read, U>(
        r: &mut ObjectReader<R>,
        finish: impl FnOnce(Self, T) -> U,
        resolve: impl FnOnce(Self) -> io::Result<U>,
    ) -> io::Result<U> {
        let result = r.with_block_data_mode(false, |r| {
            if r.peek()? == TC_REFERENCE {
                r.advance(1)?;
                let handle = r.get_u32()?;
                let reference = r
                    .object_handles
                    .get(&handle)
                    .and_then(|object| object.downcast_ref::<Self>())
                    .cloned()
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidData, "invalid object reference")
                    })?;
                return resolve(reference);
            }

            let (value, reference) = r.read_new_object::<T, _>(|r, handle| {
                let reference = Self(Arc::new(RwLock::new(None)));
                r.object_handles.insert(handle, Box::new(reference.clone()));
                reference
            })?;
            Ok(finish(reference, value))
        });
        if result.is_err() {
            r.reference_read_failed = true;
            r.object_handles.clear();
        }
        result
    }
}

impl<T> JavaReadable for Reference<T>
where
    T: JavaObject + JavaDeserializable + 'static,
{
    type Item = Self;

    fn read_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        Self::read_with(
            r,
            |reference, value| {
                *reference.0.write() = Some(value);
                reference
            },
            Ok,
        )
    }
}

#[deprecated]
pub struct ReferenceID(usize);

impl JavaObject for ReferenceID {
    fn class() -> Class {
        unreachable!()
    }
}

impl JavaSerializable for ReferenceID {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Class, Field, JavaObject, JavaReadableExt, JavaSerializable, JavaWriteable,
        JavaWriteableExt, ObjectWriter, Reader, Writer,
    };
    use anyhow::Result;
    use once_cell::sync::Lazy;
    use std::io;

    #[derive(Clone)]
    struct RefDemo {
        id: i64,
        link: Option<Reference<RefDemo>>,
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
                    Some(Reference::read_from(r)?)
                },
            })
        }
    }

    #[test]
    fn test_reference_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Reference<RefDemo>>();
    }

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_reference() -> Result<()> {
        init();

        let r = {
            let origin = RefDemo {
                id: 72623859790382856,
                link: None,
                data: "foobar".to_string(),
            };

            Reference::new(origin)
        };
        // write self-reference
        r.borrow_mut().link.replace(Clone::clone(&r));

        info!("reference: {:?}", r);
        info!("reference: {}", r);

        // the self-referenced JSON in fastjson:
        // ```java
        //  RefDemo d = new RefDemo();
        // 	d.setId(0x0102030405060708L);
        // 	d.setData("foobar");
        // 	d.setLink(d);
        //  String result = JSON.toJSONString(d, Feature.ReferenceDetection)
        // ```
        let json = r#"{"id":72623859790382856,"data":"foobar","link":{"$ref":".."}}"#;

        let actual =
            crate::testkit::serialize(RefDemo::class().name(), &["testdata/RefDemo.java"], json)?;

        let b = hex::encode(&actual);

        info!("binary: {}", &b);

        let raw = r.to_bytes()?;

        assert_eq!(actual, raw);

        let decoded = Reference::<RefDemo>::from_bytes(&actual)?;
        let link = decoded.borrow_mut().link.take().unwrap();
        assert!(decoded.ptr_eq(&link));
        assert_eq!(decoded.borrow().id, 72623859790382856);
        assert_eq!(decoded.borrow().data, "foobar");
        r.borrow_mut().link = None;

        Ok(())
    }

    #[test]
    fn test_reference_reuses_completed_object() -> io::Result<()> {
        let original = Reference::new(RefDemo {
            id: 1,
            link: None,
            data: String::new(),
        });
        let mut bytes = Vec::new();
        {
            let mut writer = ObjectWriter::new(&mut bytes as &mut dyn io::Write)?;
            for _ in 0..3 {
                original.write_to(&mut writer)?;
            }
        }
        let mut reader = ObjectReader::new(bytes.as_slice())?;
        let first = Reference::<RefDemo>::read_from(&mut reader)?;
        let second = Reference::<RefDemo>::read_from(&mut reader)?;
        assert!(first.ptr_eq(&second));
        first.borrow_mut().id = 2;
        assert_eq!(second.borrow().id, 2);
        assert_eq!(RefDemo::read_from(&mut reader)?.id, 2);

        // The owned value and the handle's cached value are separate.
        let mut reader = ObjectReader::new(bytes.as_slice())?;
        let mut owned = RefDemo::read_from(&mut reader)?;
        owned.id = 3;
        assert_eq!(RefDemo::read_from(&mut reader)?.id, 1);
        let shared = Reference::<RefDemo>::read_from(&mut reader)?;
        assert_eq!(shared.borrow().id, 1);

        Ok(())
    }

    #[test]
    fn test_reference_decodes_mutual_cycle() -> io::Result<()> {
        let first = Reference::new(RefDemo {
            id: 1,
            link: None,
            data: "first".into(),
        });
        let second = Reference::new(RefDemo {
            id: 2,
            link: Some(first.clone()),
            data: "second".into(),
        });
        first.borrow_mut().link = Some(second);
        let bytes = first.to_bytes()?;
        first.borrow_mut().link = None;

        let first = Reference::<RefDemo>::from_bytes(&bytes)?;
        let second = first.borrow_mut().link.take().unwrap();
        let back_reference = second.borrow_mut().link.take().unwrap();
        assert_eq!(second.borrow().id, 2);
        assert!(first.ptr_eq(&back_reference));
        assert!(!first.ptr_eq(&second));
        Ok(())
    }
}
