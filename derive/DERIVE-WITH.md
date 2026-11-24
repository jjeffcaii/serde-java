# Derive with a custom adapter

The `with` attribute names a type that implements `From<&T>` and `JavaWriteable`. The explicit
`signature` gives the declared Java field type. For `Option<T>`, the macro converts the borrowed
inner value for `Some` and writes Java null for `None`.

```rust

#[derive(Debug, JavaSerialize)]
#[java(
    class = "com.example.ListDemo",
    serial_version_uid = 3153513349080412905
)]
struct ListDemo {
    id: i32,
    #[java(signature = "Ljava/util/List;", with = "serde_java_ext::ArrayList")]
    names: Vec<String>,
}
```

- expand macros:

```rust

struct ListDemo {
    id: i32,
    names: Vec<String>,
}

impl JavaObject for ListDemo {
    fn class() -> Class {
        static CLASS: Lazy<Class> = Lazy::new(|| {
            Class::builder("com.example.ListDemo", 3153513349080412905)
                .field(Field::builder("id").int())
                .field(Field::builder("names").object("Ljava/util/List;"))
                .build()
        });
        Clone::clone(&CLASS)
    }
}

impl JavaSerializable for ListDemo {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn Write>) -> io::Result<()> {
        self.id.write_to(w)?;
        JavaWriteable::write_to(
            &serde_java_ext::ArrayList::from(&self.names),
            w,
        )?;
        Ok(())
    }
}

```
