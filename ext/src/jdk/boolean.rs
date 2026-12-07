use serde_java::__private::once_cell::sync::Lazy;
use serde_java::{
    Class, CustomReader, CustomWriter, Field, JavaDeserializable, JavaFieldsDeserializable,
    JavaObject, JavaReadable, JavaSerializable, JavaWriteable, ObjectReader, ObjectWriter, Reader,
};
use std::{fmt, io};

/// Reference of java.lang.Boolean
#[derive(Default, Copy, Clone, PartialEq, Eq, Hash)]
pub struct Boolean(pub bool);

impl fmt::Debug for Boolean {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl fmt::Display for Boolean {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl From<Boolean> for bool {
    fn from(value: Boolean) -> Self {
        value.0
    }
}

impl From<bool> for Boolean {
    fn from(value: bool) -> Self {
        Self(value)
    }
}

impl From<&bool> for Boolean {
    fn from(value: &bool) -> Self {
        Boolean(*value)
    }
}

impl CustomWriter for Boolean {
    type Target = bool;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        Boolean::from(input).write_to(w)
    }
}

impl CustomReader for Boolean {
    type Target = bool;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target> {
        Boolean::read_from(r).map(|it| it.0)
    }
}

impl JavaObject for Boolean {
    fn class() -> Class {
        static CLASS: Lazy<Class> = Lazy::new(|| {
            Class::builder("java.lang.Boolean", -3665804199014368530)
                .field(Field::builder("value").boolean())
                .build()
        });
        Clone::clone(&CLASS)
    }
}

impl JavaSerializable for Boolean {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.0.write_to(w)
    }
}

impl JavaFieldsDeserializable for Boolean {
    type Fields = bool;

    fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
    where
        R: io::Read,
    {
        let b = r.read()?;
        Ok(b)
    }
}

impl JavaDeserializable for Boolean {
    fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
    where
        R: io::Read,
    {
        let b = Self::read_fields(r)?;
        Ok(Self(b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit;
    use serde::Serialize;
    use serde_java::{JavaDeserialize, JavaReadableExt, JavaSerialize, JavaWriteableExt};
    use std::rc::Rc;
    use std::sync::Arc;

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_java_lang_boolean() -> anyhow::Result<()> {
        init();

        for next in [true, false] {
            let b = Boolean::from(next);
            info!("{}: {}", Boolean::class().name(), b);

            let expect = testkit::serialize(
                Boolean::class().name(),
                &[],
                if next { "true" } else { "false" },
            )?;

            let actual = b.to_bytes()?;
            assert_eq!(expect, actual);

            let b2 = Boolean::from_bytes(&actual)?;
            assert_eq!(b, b2);

            let barc = Arc::<Boolean>::from_bytes(&actual)?;
            assert_eq!(next, barc.0);

            let brc = Rc::<Boolean>::from_bytes(&actual)?;
            assert_eq!(next, brc.0);
        }

        Ok(())
    }

    #[derive(Clone, Debug, PartialEq, Serialize, JavaSerialize, JavaDeserialize)]
    #[java(
        class = "com.example.BooleanDemo",
        serial_version_uid = 3043629198327648182
    )]
    struct BooleanDemo {
        #[java(signature = "Ljava/lang/Boolean;", with = "crate::java::lang::Boolean")]
        enabled: Option<bool>,
    }

    #[test]
    fn test_java_lang_boolean_field() -> anyhow::Result<()> {
        init();

        for next in [
            // check enabled=null
            BooleanDemo { enabled: None },
            // check enabled=true
            BooleanDemo {
                enabled: Some(true),
            },
            // check enabled=false
            BooleanDemo {
                enabled: Some(false),
            },
        ] {
            info!("{:?}", next);

            let expect = {
                let json = serde_json::to_string(&next)?;
                testkit::serialize(
                    BooleanDemo::class().name(),
                    &["testdata/BooleanDemo.java"],
                    &json,
                )?
            };

            let actual = next.to_bytes()?;
            assert_eq!(expect, actual);
            assert_eq!(next, BooleanDemo::from_bytes(&expect)?);
        }

        Ok(())
    }
}
