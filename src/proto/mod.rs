mod class;
mod deserializable;
mod extends;
mod flags;
mod object;
mod reader;
mod reference;
mod serializable;
mod writer;

/// Declares which Java class a Rust type maps to — the Rust-side equivalent of that class's
/// `Class`/`ObjectStreamClass` descriptor.
///
/// This is the minimum information needed for a Rust type to be written to the serialization
/// stream as a Java object: a [`Class`] recording the fully-qualified Java class name, its
/// `serialVersionUID`, class flags ([`crate::ClassFlags`]), and its field list sorted the way the
/// JVM sorts it (all primitive fields first, then all object/array fields, each group ordered
/// alphabetically by name — *not* the Rust struct's declaration order). Writing the object header
/// (`TC_OBJECT` + classdesc) reads straight from this descriptor.
///
/// Usually not hand-written: `#[derive(JavaSerialize)]` combined with
/// `#[java(class = "...", serial_version_uid = ...)]` generates this impl automatically, with
/// field sorting resolved at macro-expansion time. A hand-written impl is only needed for cases
/// the derive doesn't cover yet (the `WRITE_METHOD` flag, superclass chains, custom array
/// classes, ...), and should cache the built `Class` in a `once_cell::sync::Lazy` static so
/// `class()` doesn't rebuild it on every call.
///
/// # Hand-written example
///
/// ```
/// use once_cell::sync::Lazy;
/// use serde_java::*;
/// use std::io;
///
/// struct Point {
///     x: i32,
///     y: i32,
/// }
///
/// impl JavaObject for Point {
///     fn class() -> Class {
///         // Cache with Lazy: built once on first call, cheap Arc clone afterwards.
///         static CLASS: Lazy<Class> = Lazy::new(|| {
///             Class::builder("com.example.Point", 1)
///                 .field(Field::builder("x").int())
///                 .field(Field::builder("y").int())
///                 .build()
///         });
///         Clone::clone(&CLASS)
///     }
/// }
///
/// impl JavaSerializable for Point {
///     fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
///         self.x.write_to(w)?;
///         self.y.write_to(w)?;
///         Ok(())
///     }
/// }
///
/// let bytes = Point { x: 1, y: 2 }.to_bytes().unwrap();
/// assert!(bytes.starts_with(&[0xAC, 0xED, 0x00, 0x05])); // stream magic
/// ```
pub trait JavaObject: Sized {
    /// Returns the Java `Class` descriptor for this type (name, serialVersionUID, field list, etc).
    ///
    /// May be called multiple times (once per object of this type written to a stream), so
    /// implementations should cache the built value in a `once_cell::sync::Lazy` and
    /// `Clone::clone` it out (`Class` is internally an `Arc`, so cloning is cheap).
    fn class() -> Class;
}

pub use class::{Class, ClassBuilder, ClassFlags, Field, FieldBuilder, FieldKind};
pub use deserializable::{
    ArrayReader, JavaDeserializable, JavaFieldsDeserializable, JavaReadable, JavaReadableExt,
    Reader,
};
pub use extends::{Extends, ExtendsLayout};
pub(crate) use object::ObjectView;
pub use reader::ObjectReader;
pub use reference::{Reference, ReferenceID};
pub use serializable::{JavaSerializable, JavaWriteable, JavaWriteableExt};
pub use writer::{ArrayWriter, ObjectWriter, Writer};

#[cfg(test)]
mod tests {
    use super::*;

    use anyhow::Result;
    use once_cell::sync::Lazy;
    use serde::Serialize;
    use std::io;

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[derive(Clone, Debug, Eq, PartialEq, Serialize)]
    struct Demo {
        i: i32,
        message: String,
    }

    impl JavaObject for Demo {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.Demo", 5151422842377556126)
                    .field(Field::builder("i").int())
                    .field(Field::builder("message").string())
                    .build()
            });

            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for Demo {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.i.write_to(w)?;
            self.message.write_to(w)?;
            Ok(())
        }
    }

    impl JavaFieldsDeserializable for Demo {
        type Fields = (i32, String);

        fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
        where
            R: io::Read,
        {
            Ok((r.read()?, r.read()?))
        }
    }

    impl JavaDeserializable for Demo {
        fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
        where
            R: io::Read,
        {
            let (i, message) = Self::read_fields(r)?;
            Ok(Self { i, message })
        }
    }

    #[derive(Clone, Serialize)]
    struct Address {
        city: String,
    }

    impl JavaObject for Address {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.Address", -4433675896693646393)
                    .field(Field::builder("city").string())
                    .build()
            });

            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for Address {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            w.write(&self.city)?;
            Ok(())
        }
    }

    impl JavaFieldsDeserializable for Address {
        type Fields = String;

        fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
        where
            R: io::Read,
        {
            let city = r.read()?;
            Ok(city)
        }
    }

    impl JavaDeserializable for Address {
        fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
        where
            R: io::Read,
        {
            let city = Self::read_fields(r)?;
            Ok(Self { city })
        }
    }

    #[derive(Clone, Serialize)]
    struct Order {
        id: i32,
        address: Address,
    }

    impl JavaObject for Order {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.Order", 2772851369020234932)
                    .field(Field::builder("id").int())
                    .field(Field::builder("address").object("Lcom/example/Address;"))
                    .build()
            });

            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for Order {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.id.write_to(w)?;
            self.address.write_to(w)?;
            Ok(())
        }
    }

    impl JavaFieldsDeserializable for Order {
        type Fields = (i32, Address);

        fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
        where
            R: io::Read,
        {
            let id = r.read()?;
            let address = r.read()?;
            Ok((id, address))
        }
    }

    impl JavaDeserializable for Order {
        fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
        where
            R: io::Read,
        {
            let (id, address) = Self::read_fields(r)?;
            Ok(Self { id, address })
        }
    }

    #[test]
    fn test_string() -> Result<()> {
        init();

        fn check(input: &str) -> Result<()> {
            let expect = {
                let json = serde_json::to_string(input)?;
                crate::testkit::serialize("java.lang.String", &[], &json)?
            };

            let mut actual: Vec<u8> = vec![];

            {
                let mut w = ObjectWriter::new(&mut actual)?;
                w.write(input)?;
            }

            assert_eq!(&expect, &actual);

            let mut r = ObjectReader::new(&actual[..])?;
            let output: String = r.read()?;

            assert_eq!(input, output);

            Ok(())
        }

        // simple
        check("Hello World!")?;

        // with CJK
        check("Hello 世界!")?;

        // with emoji
        check("I♥️みかみゆあ!")?;

        Ok(())
    }

    #[test]
    fn test_serialize() -> Result<()> {
        init();

        let origin = Demo {
            i: 42,
            message: "helloWorld".to_string(),
        };

        let expect = {
            let json = serde_json::to_string(&origin)?;
            crate::testkit::serialize(Demo::class().name(), &["testdata/Demo.java"], &json)?
        };

        let raw = origin.to_bytes()?;
        assert_eq!(&expect, &raw);

        let parsed = Demo::from_bytes(&raw)?;

        assert_eq!(origin, parsed);

        Ok(())
    }

    #[test]
    fn test_serialize_nested() -> Result<()> {
        init();

        let order = Order {
            id: 7,
            address: Address {
                city: "NY".to_string(),
            },
        };

        let expect = {
            let json = serde_json::to_string(&order)?;
            crate::testkit::serialize(
                Order::class().name(),
                &["testdata/Address.java", "testdata/Order.java"],
                &json,
            )?
        };

        let actual = order.to_bytes()?;
        assert_eq!(&expect, &actual);

        Ok(())
    }

    fn enc_password(input: &str) -> String {
        format!("ENCRYPT_{}", input)
    }

    fn dec_password(input: &str) -> Option<&str> {
        input.strip_prefix("ENCRYPT_")
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    struct CustomPojo1 {
        username: String,
        password: String, // transient
        admin: bool,      // transient
        enabled: bool,    // transient
    }

    impl JavaObject for CustomPojo1 {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.CustomPojo1", -3231298442776514728)
                    .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
                    .field(Field::builder("username").string())
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for CustomPojo1 {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.username.write_to(w)?;
            Ok(())
        }

        fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.default_write_object(w)?;

            self.admin.write_to(w)?;
            self.enabled.write_to(w)?;

            let enc_password = enc_password(&self.password);
            enc_password.write_to(w)?;

            Ok(())
        }
    }

    impl JavaFieldsDeserializable for CustomPojo1 {
        type Fields = String;

        fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
        where
            R: io::Read,
        {
            let username = r.read()?;
            Ok(username)
        }
    }

    impl JavaDeserializable for CustomPojo1 {
        fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
        where
            R: io::Read,
        {
            let username = Self::default_read_object(r)?;

            let admin: bool = r.read()?;
            let enabled: bool = r.read()?;

            let password = {
                let enc_password: String = r.read()?;
                dec_password(&enc_password).unwrap_or_default().to_string()
            };

            Ok(Self {
                username,
                password,
                admin,
                enabled,
            })
        }
    }

    #[test]
    fn test_custom_pojo1() -> Result<()> {
        init();

        let input = CustomPojo1 {
            username: "fake_username".to_string(),
            password: "fake_password".to_string(),
            admin: true,
            enabled: false,
        };

        let expect = {
            let json = serde_json::to_string(&input)?;
            crate::testkit::serialize(
                CustomPojo1::class().name(),
                &["testdata/CustomPojo1.java"],
                &json,
            )?
        };

        let actual = input.to_bytes()?;
        assert_eq!(&expect, &actual);

        let output = CustomPojo1::from_bytes(&actual)?;

        assert_eq!(input, output);

        Ok(())
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    struct CustomPojo2 {
        username: String,
        password: String, // transient
        admin: bool,      // transient
        enabled: bool,    // transient
    }

    impl JavaObject for CustomPojo2 {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.CustomPojo2", -3231298442776514729)
                    .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
                    .field(Field::builder("username").string())
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for CustomPojo2 {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.username.write_to(w)?;
            Ok(())
        }

        fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.default_write_object(w)?;

            self.admin.write_to(w)?;
            let enc_password = format!("ENCRYPT_{}", self.password);
            enc_password.write_to(w)?;
            self.enabled.write_to(w)?;
            Ok(())
        }
    }

    impl JavaFieldsDeserializable for CustomPojo2 {
        type Fields = String;

        fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
        where
            R: io::Read,
        {
            let username = r.read()?;
            Ok(username)
        }
    }

    impl JavaDeserializable for CustomPojo2 {
        fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
        where
            R: io::Read,
        {
            let username = Self::default_read_object(r)?;

            let admin: bool = r.read()?;

            let password = {
                let enc_password: String = r.read()?;
                dec_password(&enc_password).unwrap_or_default().to_string()
            };

            let enabled: bool = r.read()?;

            Ok(Self {
                username,
                password,
                admin,
                enabled,
            })
        }
    }

    #[test]
    fn test_custom_pojo2() -> Result<()> {
        init();

        let input = CustomPojo2 {
            username: "fake_username".to_string(),
            password: "fake_password".to_string(),
            admin: true,
            enabled: false,
        };

        let expect = {
            let json = serde_json::to_string(&input)?;
            crate::testkit::serialize(
                CustomPojo2::class().name(),
                &["testdata/CustomPojo2.java"],
                &json,
            )?
        };

        let actual = input.to_bytes()?;
        assert_eq!(&expect, &actual);

        let output = CustomPojo2::from_bytes(&actual)?;

        assert_eq!(input, output);

        Ok(())
    }

    #[derive(Clone, Debug, PartialEq, Eq, Serialize)]
    struct CustomPojo3 {
        username: String,
        password: String, // transient
        admin: bool,      // transient
        enabled: bool,    // transient
    }

    impl JavaObject for CustomPojo3 {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.CustomPojo3", -3231298442776514730)
                    .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
                    .field(Field::builder("username").string())
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for CustomPojo3 {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.username.write_to(w)?;
            Ok(())
        }

        fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            self.default_write_object(w)?;

            let enc_password = format!("ENCRYPT_{}", self.password);
            enc_password.write_to(w)?;

            self.admin.write_to(w)?;
            self.enabled.write_to(w)?;
            Ok(())
        }
    }

    impl JavaFieldsDeserializable for CustomPojo3 {
        type Fields = String;

        fn read_fields<R>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields>
        where
            R: io::Read,
        {
            Ok(r.read()?)
        }
    }

    impl JavaDeserializable for CustomPojo3 {
        fn read_object<R>(r: &mut ObjectReader<R>) -> io::Result<Self>
        where
            R: io::Read,
        {
            let username = Self::default_read_object(r)?;

            let password = {
                let enc_password: String = r.read()?;
                dec_password(&enc_password).unwrap_or_default().to_string()
            };

            let admin: bool = r.read()?;
            let enabled: bool = r.read()?;

            Ok(Self {
                username,
                password,
                admin,
                enabled,
            })
        }
    }

    #[test]
    fn test_custom_pojo3() -> Result<()> {
        init();

        let input = CustomPojo3 {
            username: "fake_username".to_string(),
            password: "fake_password".to_string(),
            admin: true,
            enabled: false,
        };

        let expect = {
            let json = serde_json::to_string(&input)?;
            crate::testkit::serialize(
                CustomPojo3::class().name(),
                &["testdata/CustomPojo3.java"],
                &json,
            )?
        };

        let actual = input.to_bytes()?;
        assert_eq!(&expect, &actual);

        let output = CustomPojo3::from_bytes(&actual)?;
        assert_eq!(input, output);

        Ok(())
    }

    #[derive(Serialize)]
    struct CharDemo {
        ch: char,
    }

    impl JavaObject for CharDemo {
        fn class() -> Class {
            static CLASS: Lazy<Class> = Lazy::new(|| {
                Class::builder("com.example.CharDemo", -7957532738628518212)
                    .field(Field::builder("ch").char())
                    .build()
            });
            Clone::clone(&CLASS)
        }
    }

    impl JavaSerializable for CharDemo {
        fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
            w.write(self.ch)
        }
    }

    #[test]
    fn test_char_demo() -> Result<()> {
        init();

        let real_java_ser = |c: &CharDemo| {
            let json = serde_json::to_string(c)?;
            crate::testkit::serialize(CharDemo::class().name(), &["testdata/CharDemo.java"], &json)
        };

        // normal char 'a'
        {
            let o = CharDemo { ch: 'a' };
            let expect = real_java_ser(&o)?;
            let actual = o.to_bytes()?;
            assert_eq!(&expect, &actual);
        }

        // CJK char, still a single UTF-16 code unit: same classdesc, only the trailing 2-byte
        // value (last 4 hex chars) differs from the 'a' case above.
        {
            let o = CharDemo { ch: '世' };
            let expect = real_java_ser(&o)?;
            let actual = o.to_bytes()?;
            assert_eq!(&expect, &actual);
        }

        // Emoji is outside BMP, will return an error
        let o = CharDemo { ch: '😀' };
        assert!(o.to_bytes().is_err());

        Ok(())
    }

    #[test]
    fn test_char_write() -> Result<()> {
        init();

        fn check(origin: char, expect: &str) -> Result<()> {
            let mut b: Vec<u8> = vec![];
            let mut w = ObjectWriter::new(&mut b)?;
            // A bare `char` is a raw 2-byte value with no framing of its own, so it must be
            // written outside block-data mode, same as `default_write_object` does for declared
            // fields; a fresh `ObjectWriter` otherwise starts in block-data mode and would
            // silently buffer the bytes instead of emitting them.
            w.set_block_data_mode(false);

            w.write(origin)?;

            let actual = hex::encode(&b);

            info!("{:?}: {}", origin, actual);

            assert_eq!(expect, &actual);
            Ok(())
        }

        // ASCII
        check('a', "aced00050061")?;

        // CJK, still a single UTF-16 code unit
        check('世', "aced00054e16")?;

        // the highest BMP code point
        check('\u{ffff}', "aced0005ffff")?;

        // outside the BMP: cannot be represented by a single Java `char`
        let mut b: Vec<u8> = vec![];
        let mut w = ObjectWriter::new(&mut b)?;
        w.set_block_data_mode(false);
        assert!(w.write('😀').is_err());

        Ok(())
    }
}
