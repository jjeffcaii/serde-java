# Derive with a custom adapter

The `with` attribute names a type that implements `serde_java::Adapter`. The required
`signature` gives the declared Java field descriptor. `JavaSerialize` calls
`Adapter::serialize_with` with a borrowed field, and `JavaDeserialize` reads it with
`Adapter::deserialize_from`.

For an `Option<T>` field, the adapter targets `T`. The derives handle Java null
directly and call the adapter for values that are present.

```rust
use serde_java::{JavaDeserialize, JavaSerialize};

#[derive(JavaSerialize, JavaDeserialize)]
#[java(class = "com.example.ListDemo", serial_version_uid = 3153513349080412905)]
struct ListDemo {
    id: i32,
    #[java(signature = "Ljava/util/List;", with = "serde_java_ext::java::util::ArrayList")]
    names: Option<Vec<String>>,
}
```
