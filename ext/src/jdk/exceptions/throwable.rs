use super::stack_trace_element::StackTraceElement;
use crate::jdk::EmptyList;

use serde_java::__private::once_cell::sync::Lazy;
use serde_java::{
    ArrayReader, Class, ClassFlags, Field, JavaDeserializable, JavaFieldsDeserializable,
    JavaObject, JavaReadable, JavaSerializable, JavaWriteable, ObjectField, ObjectReader,
    ObjectWriter, Reader,
};
use std::io;
use std::sync::Arc;

static EMPTY_SUPPRESSED_EXCEPTIONS: Lazy<Arc<EmptyList>> = Lazy::new(|| Arc::new(EmptyList));

pub(crate) static CLASS_OF_THROWABLE: Lazy<Class> = Lazy::new(|| {
    Class::builder("java.lang.Throwable", -3042686055658047285)
        .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
        .field(Field::builder("cause").object("Ljava/lang/Throwable;"))
        .field(Field::builder("detailMessage").string())
        .field(Field::builder("stackTrace").array(StackTraceElement::class().signature()))
        .field(Field::builder("suppressedExceptions").object("Ljava/util/List;"))
        .build()
});

/// A Java throwable with an optional cause of the Rust type `C`.
///
/// Reading supports null or empty suppressed-exception lists. Use a readable
/// cause type for streams that supply a cause other than null or self.
#[derive(Clone)]
pub struct Throwable<C = ()> {
    inner: Inner,
    cause: Option<Cause<C>>,
}

/// The cause of a Java throwable. An absent cause is represented by `None`.
#[derive(Clone)]
pub enum Cause<C> {
    /// The throwable itself, Java's sentinel for an uninitialized cause.
    This,
    /// An explicitly supplied cause.
    Other(C),
}

#[derive(Clone)]
pub struct Inner {
    detail_message: Option<String>,
    stack_trace: Option<Vec<StackTraceElement>>,
    suppressed_exceptions: Option<Arc<EmptyList>>,
}

impl<C> Throwable<C> {
    pub fn builder<'a>() -> ThrowableBuilder<'a> {
        ThrowableBuilder::default()
    }

    /// Sets the cause, or writes Java null when given `None`.
    pub fn set_cause(&mut self, cause: Option<Cause<C>>) {
        self.cause = cause;
    }

    pub fn detail_message(&self) -> Option<&str> {
        self.inner.detail_message.as_deref()
    }

    pub fn stack_trace(&self) -> &[StackTraceElement] {
        self.inner.stack_trace.as_deref().unwrap_or_default()
    }
}

impl<C> JavaObject for Throwable<C> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_THROWABLE)
    }
}

impl<C> JavaSerializable for Throwable<C>
where
    C: JavaWriteable,
{
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        match &self.cause {
            None => ().write_to(w)?,
            Some(Cause::This) => w.write_self_reference()?,
            Some(Cause::Other(cause)) => cause.write_to(w)?,
        }

        match &self.inner.detail_message {
            Some(s) => s.write_to(w)?,
            None => ().write_to(w)?,
        }

        match &self.inner.stack_trace {
            Some(stack) => stack.write_to(w)?,
            None => ().write_to(w)?,
        }

        match &self.inner.suppressed_exceptions {
            Some(list) => list.write_to(w)?,
            None => ().write_to(w)?,
        }

        Ok(())
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.default_write_object(w)?;
        Ok(())
    }
}

impl<C: JavaReadable<Item = C> + Clone + 'static> JavaFieldsDeserializable for Throwable<C> {
    type Fields = Self;

    fn read_fields<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        let cause = match r.read_object_field::<C>()? {
            ObjectField::Null => None,
            ObjectField::SelfReference => Some(Cause::This),
            ObjectField::Value(cause) => Some(Cause::Other(cause)),
        };
        let detail_message = if r.read_null()? {
            None
        } else {
            Some(r.read()?)
        };
        let stack_trace = if r.read_null()? {
            None
        } else {
            Some(r.read_all()?)
        };
        let suppressed_exceptions = if r.read_null()? {
            None
        } else {
            Some(r.read()?)
        };

        Ok(Self {
            inner: Inner {
                detail_message,
                stack_trace,
                suppressed_exceptions,
            },
            cause,
        })
    }
}

impl<C: JavaReadable<Item = C> + Clone + 'static> JavaDeserializable for Throwable<C> {
    fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        Self::default_read_object(r)
    }
}

#[derive(Default)]
pub struct ThrowableBuilder<'a> {
    detail_message: Option<&'a str>,
    stack_trace: Vec<StackTraceElement>,
}

impl<'a> ThrowableBuilder<'a> {
    pub fn detail_message(mut self, detail_message: &'a str) -> Self {
        self.detail_message.replace(detail_message);
        self
    }

    pub fn stack_trace<T>(mut self, stack_trace: T) -> Self
    where
        T: Into<StackTraceElement>,
    {
        self.stack_trace.push(stack_trace.into());
        self
    }

    pub fn build<C>(self) -> Throwable<C> {
        let Self {
            detail_message,
            stack_trace,
        } = self;

        let detail_message = detail_message.map(|s| s.to_owned());
        let inner = Inner {
            detail_message,
            stack_trace: Some(stack_trace),
            suppressed_exceptions: Some(Arc::clone(&EMPTY_SUPPRESSED_EXCEPTIONS)),
        };

        Throwable { inner, cause: None }
    }

    pub fn build_with_cause<C>(self, cause: Cause<C>) -> Throwable<C> {
        let mut throwable = self.build();
        throwable.set_cause(Some(cause));
        throwable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::FormatFlags;
    use serde_java::{JavaReadableExt, JavaWriteableExt};
    use std::io;

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_java_lang_throwable() -> io::Result<()> {
        init();

        // ===== com/example/ThrowableDemo.java =====
        //
        // package com.example;
        //
        // import org.apache.commons.codec.binary.Hex;
        // import org.apache.commons.lang3.SerializationUtils;
        //
        // public class ThrowableDemo {
        //
        //   public static void main(String[] args) {
        // 	   Throwable th = new Throwable("fake");
        // 	   byte[] raw = SerializationUtils.serialize(th);
        // 	   System.out.println("result: " + Hex.encodeHexString(raw));
        //   }
        //
        // }

        let stack = StackTraceElement::builder(
            "com.example.ThrowableDemo",
            "main",
            "ThrowableDemo.java",
            9,
        )
        .format(FormatFlags::BUILTIN_CLASS_LOADER)
        .class_loader_name("app")
        .build();

        let th: Throwable = Throwable::<()>::builder()
            .detail_message("fake")
            .stack_trace(stack)
            .build_with_cause(Cause::This);

        let raw = th.to_bytes()?;

        assert_eq!(
            "aced0005737200136a6176612e6c616e672e5468726f7761626c65d5c635273977b8cb0300044c000563617573657400154c6a6176612f6c616e672f5468726f7761626c653b4c000d64657461696c4d6573736167657400124c6a6176612f6c616e672f537472696e673b5b000a737461636b547261636574001e5b4c6a6176612f6c616e672f537461636b5472616365456c656d656e743b4c001473757070726573736564457863657074696f6e737400104c6a6176612f7574696c2f4c6973743b787071007e000574000466616b657572001e5b4c6a6176612e6c616e672e537461636b5472616365456c656d656e743b02462a3c3cfd22390200007870000000017372001b6a6176612e6c616e672e537461636b5472616365456c656d656e746109c59a2636dd85020008420006666f726d617449000a6c696e654e756d6265724c000f636c6173734c6f616465724e616d6571007e00024c000e6465636c6172696e67436c61737371007e00024c000866696c654e616d6571007e00024c000a6d6574686f644e616d6571007e00024c000a6d6f64756c654e616d6571007e00024c000d6d6f64756c6556657273696f6e71007e000278700100000009740003617070740019636f6d2e6578616d706c652e5468726f7761626c6544656d6f7400125468726f7761626c6544656d6f2e6a6176617400046d61696e70707372001f6a6176612e7574696c2e436f6c6c656374696f6e7324456d7074794c6973747ab817b43ca79ede020000787078",
            hex::encode(&raw)
        );

        let decoded = Throwable::<()>::from_bytes(&raw)?;
        assert!(matches!(decoded.cause, Some(Cause::This)));
        assert_eq!(decoded.detail_message(), th.detail_message());
        assert_eq!(decoded.stack_trace(), th.stack_trace());
        assert_eq!(decoded.to_bytes()?, raw);

        Ok(())
    }

    #[test]
    fn test_throwable_with_explicit_cause() -> io::Result<()> {
        let cause: Throwable = Throwable::<()>::builder().detail_message("cause").build();
        let throwable: Throwable<Throwable> =
            Throwable::<()>::builder().build_with_cause(Cause::Other(cause));

        let raw = throwable.to_bytes()?;
        let decoded = Throwable::<Throwable>::from_bytes(&raw)?;
        assert_eq!(decoded.detail_message(), None);
        assert!(decoded.stack_trace().is_empty());
        let Some(Cause::Other(cause)) = &decoded.cause else {
            panic!("expected an explicit cause");
        };
        assert_eq!(cause.detail_message(), Some("cause"));
        assert!(cause.cause.is_none());
        assert_eq!(decoded.to_bytes()?, raw);
        Ok(())
    }
}
