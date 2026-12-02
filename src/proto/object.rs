use super::{Class, JavaSerializable, ObjectWriter};
use crate::ClassFlags;
use std::io;

impl JavaSerializable for () {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        Ok(())
    }
}

pub(crate) struct ObjectView<'a, T, P> {
    this: (Class, &'a T, Option<usize>),
    parent: Option<(Class, &'a P)>,
}

pub(crate) struct ObjectViewBuilder<'a, T, P> {
    inner: ObjectView<'a, T, P>,
}

impl<'a, T, P> ObjectViewBuilder<'a, T, P> {
    pub(crate) fn key(mut self, key: usize) -> Self {
        self.inner.this.2.replace(key);
        self
    }

    pub(crate) fn extends(mut self, class: Class, parent: &'a P) -> Self {
        self.inner.parent = Some((class, parent));
        self
    }

    pub(crate) fn build(self) -> ObjectView<'a, T, P> {
        let Self { inner } = self;
        inner
    }
}

impl<'a, I, P> ObjectView<'a, I, P> {
    pub(crate) fn builder(class: Class, instance: &'a I) -> ObjectViewBuilder<'a, I, P> {
        ObjectViewBuilder {
            inner: ObjectView {
                this: (class, instance, None),
                parent: None,
            },
        }
    }

    pub(crate) fn this(&self) -> (&Class, &'a I, Option<usize>) {
        (&self.this.0, self.this.1, self.this.2)
    }

    pub(crate) fn extends(&self) -> Option<(&Class, &'a P)> {
        match &self.parent {
            None => None,
            Some((class, instance)) => Some((class, instance)),
        }
    }

    pub(crate) fn write_to<W>(&self, w: &mut ObjectWriter<W>) -> io::Result<()>
    where
        W: io::Write,
        P: JavaSerializable,
        I: JavaSerializable,
    {
        let (class, this, key) = &self.this;

        let old = w.set_block_data_mode(true);
        let result = (|| {
            if let Some(key) = key
                && let Some(&handle) = w.object_handles.get(key)
            {
                w.flush()?;
                return w.write_reference(handle);
            }

            let handle = w.begin_object(class)?;
            if let Some(key) = key {
                w.object_handles.insert(*key, handle);
            }

            w.with_current_object(handle, |w| {
                if let Some((super_class, parent)) = &self.parent {
                    w.with_dyn(|w| parent.write_object(w))?;
                    if super_class.flags().contains(ClassFlags::WRITE_METHOD) {
                        w.end()?;
                    }
                }

                w.with_dyn(|w| this.write_object(w))?;
                if class.flags().contains(ClassFlags::WRITE_METHOD) {
                    w.end()?;
                }
                Ok(())
            })
        })();
        w.set_block_data_mode(old);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Field, Writer};
    use serde_json::json;
    use std::io;

    struct PojoA {
        id: i32,
    }

    impl JavaSerializable for PojoA {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            w.write(self.id)?;
            Ok(())
        }
    }

    struct PojoB {
        name: String,
    }

    impl JavaSerializable for PojoB {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            w.write(&self.name)
        }
    }

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_serialize() -> anyhow::Result<()> {
        init();

        let class_b = Class::builder("com.example.PojoB", 311662489269302022)
            .field(Field::builder("name").string())
            .build();

        let class_a = Class::builder("com.example.PojoA", -4387630733789281459)
            .field(Field::builder("id").int())
            .super_class(Clone::clone(&class_b))
            .build();

        let b = PojoB {
            name: "helloworld".to_string(),
        };

        let a = PojoA { id: 0xff };

        let obj = ObjectView::<PojoA, PojoB>::builder(Clone::clone(&class_a), &a)
            .extends(Clone::clone(&class_b), &b)
            .build();

        let expect = {
            let value = json!({
                "id": &a.id,
                "name": &b.name,
            });

            crate::testkit::serialize(
                class_a.name(),
                &["testdata/PojoA.java", "testdata/PojoB.java"],
                &value.to_string(),
            )?
        };

        let mut actual: Vec<u8> = vec![];
        {
            let mut jw = ObjectWriter::new(&mut actual)?;
            obj.write_to(&mut jw)?;
        }

        assert_eq!(&expect, &actual);

        Ok(())
    }
}
