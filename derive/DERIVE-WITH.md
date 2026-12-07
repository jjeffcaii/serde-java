# Derive with a custom adapter

The `with` attribute selects the default adapter type. Set `ser_with` to override it
for serialization and `de_with` to override it for deserialization. The required
`signature` gives the declared Java field descriptor. `JavaSerialize` uses
`CustomWriter::serialize_with`, and `JavaDeserialize` uses `CustomReader::deserialize_from`.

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
