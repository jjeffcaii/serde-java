![logo.png](./logo.png)

# serde-java

English · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Français](README.fr.md) · [Deutsch](README.de.md)

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

A Rust implementation of the [Java Object Serialization Stream Protocol][spec] — the byte format produced by
`java.io.ObjectOutputStream` (magic `AC ED 00 05`).

Rust programs can write streams for `java.io.ObjectInputStream` and read supported values from streams produced by
`java.io.ObjectOutputStream`. The library runs without a JVM or JNI. Use the derive macros for classes with
default field serialization, or implement the traits directly for classes with custom stream behavior.

## Install

| Crate | Workspace version |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.11 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.11 |

```toml
[dependencies]
serde-java = "0.0.11"

# optional: pre-built JDK types (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.11"
```

Requires a Rust toolchain supporting edition 2024.

`JavaSerialize` and `JavaDeserialize` are available through the default-enabled `derive` feature. Use
`default-features = false` for trait implementations written by hand.

## Quick start

Given this Java class:

```java
package com.example;

import java.io.Serializable;
import java.util.List;

public class Demo implements Serializable {
  private static final long serialVersionUID = 5151422842377556126L;

  private int i;
  private Boolean enabled;
  private String message;
  private List<String> names;
}
```

Describe the Java class in Rust and round-trip an instance. This example uses the
`serde-java-ext` dependency for the `ArrayList` adapter.

```rust
use serde_java::{JavaDeserialize, JavaReadableExt, JavaSerialize, JavaWriteableExt};

#[derive(Debug, Clone, PartialEq, JavaSerialize, JavaDeserialize)]
#[java(class = "com.example.Demo", serial_version_uid = 5151422842377556126)]
struct Demo {
    i: i32,
    #[java(signature = "Ljava/lang/Boolean;", with = "serde_java_ext::java::lang::Boolean")]
    enabled: bool,
    message: String,
    #[java(signature = "Ljava/util/List;", with = "serde_java_ext::java::util::ArrayList")]
    names: Vec<String>,
}

fn main() -> std::io::Result<()> {
    let demo = Demo {
        i: 42,
        enabled: true,
        message: String::from("helloWorld"),
        names: vec![String::from("Ada"), String::from("Grace")],
    };

    let bytes = demo.to_bytes()?;
    assert_eq!(Demo::from_bytes(&bytes)?, demo);
    demo.to_file("demo.ser")?;

    Ok(())
}
```

`signature` matches the Java field's declared type, `List<String>`. The `ArrayList` adapter writes
`names` as a concrete `java.util.ArrayList` and reads it back into a `Vec<String>`. The `Boolean`
adapter maps the Rust `bool` to and from a boxed `java.lang.Boolean`. Java can read `demo.ser` with
`ObjectInputStream`. See [Using adapters as fields](#using-adapters-as-fields).

Both container attributes are required. The class name is what the receiving JVM matches on, and
`serial_version_uid` cannot be derived from the Rust side — Java's default algorithm hashes method and constructor
signatures, which don't exist here. Read it off the Java class, or compute it (see
[Computing `serialVersionUID`](#computing-serialversionuid)).

The derives use Java's field order at expansion time. See
[Java field order](#java-field-order).

## The traits behind the derive

- `JavaObject::class()` describes the Java class name, `serialVersionUID`, and ordered field list. A cached `Class`
  is cheap to clone.
- `JavaSerializable::write_fields()` writes the field values in descriptor order. The default `write_object()`
  delegates to `default_write_object()`. Override it and set `ClassFlags::WRITE_METHOD` for classes with custom
  Java `writeObject` behavior.
- `JavaWriteable::write_to()` writes a value to an existing stream. Its blanket object implementation handles
  object framing and class descriptors. `JavaWriteableExt` provides `to_bytes()` and `to_file()`.

Here is the same `Demo` written by hand, using `once_cell` to cache the descriptor.

```rust
use once_cell::sync::Lazy;
use serde_java::*;
use serde_java_ext::java::lang::Boolean;
use serde_java_ext::java::util::ArrayList;
use std::io;

struct Demo {
    i: i32,
    enabled: bool,
    message: String,
    names: Vec<String>,
}

impl JavaObject for Demo {
    fn class() -> Class {
        static CLASS: Lazy<Class> = Lazy::new(|| {
            Class::builder("com.example.Demo", 5151422842377556126)
                .field(Field::builder("i").int())
                .field(Field::builder("enabled").object("Ljava/lang/Boolean;"))
                .field(Field::builder("message").string())
                .field(Field::builder("names").object("Ljava/util/List;"))
                .build()
        });
        Clone::clone(&CLASS)
    }
}

impl JavaSerializable for Demo {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.i.write_to(w)?;
        Boolean::from(self.enabled).write_to(w)?;
        self.message.write_to(w)?;
        ArrayList::from(&self.names).write_to(w)?;
        Ok(())
    }
}
```

A nested object is just `self.address.write_to(w)?` (that one *does* write a full `TC_OBJECT`), and a null reference
is `w.write(())?` with the `Writer` trait in scope.

To stream into an arbitrary `io::Write`, create an `ObjectWriter`.

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // writes the stream header
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn` hands `write_to` the type-erased `ObjectWriter<&mut dyn io::Write>` it expects, over the same sink, keeping
handle allocation and the string/class back-reference tables in sync.

Use `Extends::extends` to compose a child value with its serializable superclass. Keep handwritten
`write_fields()` implementations in the order declared by `class()`.

## Reading Java streams

Use `T::from_bytes(&bytes)` with `JavaReadableExt` for a byte slice that includes the stream header. To read from an
existing stream, use `JavaReadable::read_from`.

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize` implements `JavaFieldsDeserializable` and `JavaDeserializable`. It uses the `JavaObject` descriptor
supplied by `JavaSerialize` or a manual implementation. It reads owned scalars, strings, nested objects, supported
arrays, and nullable strings, objects, and arrays. Renamed fields are read in Java field order, and skipped fields
are initialized with `Default::default()`.

For a field marked with `with`, the derive reads the value through the named adapter. See
[Using adapters as fields](#using-adapters-as-fields).

Use `Reader::read` and `ArrayReader::read_all` for typed reads inside manual implementations. Override
`JavaDeserializable::read_object` to handle class-specific data, as the owned JDK list types do.
See [Limitations](#limitations) for descriptor and reference handling.

## Derive attributes and supported types

Both derives require `#[java(class = "...", serial_version_uid = ...)]`. Field attributes include the following.

- `#[java(rename = "...")]` — changes the Java-side field name (and therefore its sort position)
- `#[java(skip)]` — omit the field from the descriptor and stream. On read, initialize it with `Default`.
- `#[java(signature = "...")]` — sets the declared Java descriptor for an object or array field.
- `#[java(with = "path::to::Adapter")]` — selects the default adapter for both directions.
- `#[java(ser_with = "path::to::Writer")]` — selects a `CustomWriter` for `JavaSerialize`, overriding `with` for writing.
- `#[java(de_with = "path::to::Reader")]` — selects a `CustomReader` for `JavaDeserialize`, overriding `with` for reading.

Each adapter attribute requires an explicit `signature`. Adapted fields sort with the object and array fields.
See [Using adapters as fields](#using-adapters-as-fields).

Both derives accept structs with named fields. `JavaSerialize` also accepts lifetime parameters for borrowed
strings and supported array slices. `JavaDeserialize` requires owned fields and a struct without generic parameters.
See [Type mapping](#type-mapping) for the built-in field types.

## Java field order

This is the single easiest thing to get wrong by hand. `ObjectStreamClass` sorts fields the way the JVM does: **all
primitive fields first, then all object/array fields, each group sorted alphabetically by name.** Your `Class` builder
must list them in *that* order, not in the order the Java source declares them.

`#[derive(JavaSerialize)]` does this for you at expansion time — declare the fields in whatever order reads best
(matching the Java source is the obvious choice) and the generated `class()` and `write_fields()` are sorted
together, from the same list. The rest of this section is about the hand-written path.

So this Java class:

```java
public class User implements Serializable {
  private long id;
  private String name;
  private int age;
  private Address[] addresses;
  private ExtInfo ext1;
  private ExtInfo ext2;
}
```

is described in Rust as `age`, `id` (primitives, alphabetical), then `addresses`, `ext1`, `ext2`, `name` (objects,
alphabetical):

```rust
Class::builder("com.example.User", 4956385333250593913)
    .field(Field::builder("age").int())
    .field(Field::builder("id").long())
    .field(Field::builder("addresses").array(Address::class().signature()))
    .field(Field::builder("ext1").object("Lcom/example/ExtInfo;"))
    .field(Field::builder("ext2").object("Lcom/example/ExtInfo;"))
    .field(Field::builder("name").string())
    .build()
```

`write_fields()` must write the values in that same order. The same ordering applies to `read_fields()`.

The derived version of the same class declares its fields in the Java source's order and needs neither the sort nor
the `[Lcom/example/Address;` array-class magic number:

```rust
#[derive(JavaSerialize)]
#[java(class = "com.example.User", serial_version_uid = 4956385333250593913)]
struct User {
    id: i64,
    name: String,
    age: i32,
    addresses: Vec<Address>,
    ext1: ExtInfo,
    ext2: ExtInfo,
}
```

`examples/` carries both, paired with their Java classes in [`examples/java/`](examples/java/). Both verify their output against a JVM fixture.

```sh
cargo run --example example         # hand-written impls
cargo run --example example_derive  # the same stream, derived
```

## Computing `serialVersionUID`

Set `serial_version_uid` to the value declared by the Java class. For a class with a computed UID, run
`serialver -classpath path/to/classes com.example.Demo` against the Java build you need to interoperate with.
The [Java serialization specification][suid-spec] describes the default UID calculation. The repository has an
internal implementation in [`src/suid.rs`](src/suid.rs).

## Type mapping

The derives use the mapping below for fields without a `with` adapter. With the low-level API, use
`Writer::write` for scalar values and strings, and `ArrayWriter::write_all` for supported slices.

| Rust field type | Java field type | Descriptor |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str` (write only) | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` with the corresponding read or write trait | Object | From `T::class()` |
| `Arc<T>`, `Rc<T>` for a supported object type | Shared object | From `T::class()` |
| `Vec<T>` for a supported object type | Object array | From the element class |
| `Option<T>` for a supported string, array, or object | Nullable reference | Same as `T` |

`JavaSerialize` accepts borrowed slice equivalents for the scalar and string array rows. Java interprets integer
bits in its signed primitive types. Rust `char` values must fit in one UTF-16 code unit. Manual
`ArrayWriter::write_all` supports `&[char]`.

The built-in derive mapping excludes 128-bit integers, `Vec<char>`, nullable primitives, arrays of arrays,
arrays of optional elements, and nested options. Strings use Java modified UTF-8.

### Pre-built JDK types (`serde-java-ext`)

Import JDK types from `serde_java_ext::java::lang` or `serde_java_ext::java::util`.

| Java type | Rust type | Support |
| --- | --- | --- |
| `Boolean`, `Character` | `java::lang::{Boolean, Character}` | Read and write |
| `Byte`, `Short`, `Integer`, `Long`, `Float`, `Double` | Corresponding types in `java::lang` | Read and write, with the `Number` superclass |
| `java.util.Date` | `java::util::Date` | Read and write |
| `java.util.ArrayList`, `java.util.LinkedList` | `ArrayList`, `LinkedList`, `ArrayListOwned`, `LinkedListOwned` | Borrowed wrappers write. Owned variants read and write. |
| `java.util.HashMap` | `HashMap`, `HashMapOwned` in `java::util` | Write with borrowed or owned maps |
| `Throwable`, `StackTraceElement`, `Exception`, `RuntimeException`, `Error` | Corresponding types in `java::lang` | Write. See [Throwable](#throwable). |

### Boxed primitives

Construct boxed values with `From`. Use `JavaReadableExt` to read them back.

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

The six numeric boxes extend `java.lang.Number`, and the stream says so — the superclass descriptor is emitted for you:

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, 1 field
49 0005 76616c7565                             // int value
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // superclass TC_CLASSDESC, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // its suid, no fields, no superclass of its own
01020304                                       // the value
```

### Collections

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::util::{ArrayList, ArrayListOwned, HashMap};
use std::collections::HashMap as RustHashMap;

let names = vec![String::from("foo"), String::from("bar")];
let bytes = ArrayList::from(&names).to_bytes()?;
let decoded: Vec<String> = ArrayListOwned::<String>::from_bytes(&bytes)?.into();
assert_eq!(decoded, names);

let entries = RustHashMap::from([(String::from("key"), String::from("value"))]);
let map_bytes = HashMap::from(&entries).to_bytes()?;
```

`ArrayList` and `LinkedList` borrow slices or vectors. Their owned variants own a `Vec<T>` and can be used
with `JavaDeserialize` on fields declared with the matching concrete Java descriptor.
`HashMap` borrows a Rust `HashMap`, and `HashMapOwned` takes ownership. All three collection classes use
custom Java serialization.

### Using adapters as fields

Use `with` to keep a Rust field type such as `Vec<String>` while writing and reading a JDK collection.

```rust
use serde_java::{JavaDeserialize, JavaReadableExt, JavaSerialize, JavaWriteableExt};

#[derive(Debug, Clone, PartialEq, JavaSerialize, JavaDeserialize)]
#[java(class = "com.example.Payload", serial_version_uid = 3153513349080412905)]
struct Payload {
    id: i64,
    #[java(signature = "Ljava/util/List;", with = "serde_java_ext::java::util::ArrayList")]
    names: Option<Vec<String>>,
}

fn main() -> std::io::Result<()> {
    for names in [Some(vec![String::from("Ada")]), None] {
        let original = Payload { id: 1, names };
        let bytes = original.to_bytes()?;
        let decoded = Payload::from_bytes(&bytes)?;
        assert_eq!(decoded, original);
    }
    Ok(())
}
```

The `signature` matches the Java field declaration, `List<String>`. Present values on the stream carry a
concrete `java.util.ArrayList` descriptor. The adapter writes a borrowed wrapper and reads through
`ArrayListOwned` to return a `Vec<String>`. Use the `LinkedList` adapter when the concrete value is a
`java.util.LinkedList`.

For a custom adapter, implement `serde_java::CustomWriter` on the type selected by `ser_with` or `with`,
and `serde_java::CustomReader` on the type selected by `de_with` or `with`. Set each trait’s `Target` to the
Rust field type, or to `T` for an `Option<T>` field. `JavaSerialize` calls `serialize_with` with a borrowed
value, and `JavaDeserialize` calls `deserialize_from` to return the value. Both methods operate on the
current stream. For optional fields, the derives handle Java `null` directly and call the adapter only for
present values.

The `HashMap` adapter supports both directions. See the [adapter traits](src/custom.rs) for the method signatures.

### Throwable

```rust
use serde_java::JavaWriteableExt;
use serde_java_ext::java::lang::{StackTraceElement, Throwable};

let frame = StackTraceElement::builder("com.example.Foo", "main", "Foo.java", 42).build();
let error: Throwable = Throwable::<()>::builder()
    .detail_message("something blew up")
    .stack_trace(frame)
    .build();
let bytes = error.to_bytes()?;
```

`Throwable` writes the message, cause, and stack trace. It writes an empty list for suppressed exceptions.
Use `set_cause(Some(Cause::This))` to encode Java's self-reference for an unspecified cause, or `set_cause(Some(Cause::Other(cause)))`
for an explicit cause. The `Exception`, `RuntimeException`, and `Error` builders return an `Arc`
and set the self-reference by default. Use `build_with_cause(&cause)` to supply another exception.

### Object identity

Ordinary objects get a new handle on each write. Clone an `Arc<T>` or `Rc<T>` to write the same
allocation through multiple fields. The writer emits a Java back-reference on subsequent writes.
The writer also reuses handles for repeated strings and class descriptors.

The following example uses one player for both fields. The same pattern works with `Rc<T>`.

```rust
use serde_java::{JavaDeserialize, JavaReadableExt, JavaSerialize, JavaWriteableExt};
use std::sync::Arc;

#[derive(JavaSerialize, JavaDeserialize)]
#[java(class = "com.example.Player", serial_version_uid = 1)]
struct Player {
    id: i64,
}

#[derive(Clone, JavaSerialize, JavaDeserialize)]
#[java(class = "com.example.Match", serial_version_uid = 1)]
struct Match {
    first: Arc<Player>,
    second: Option<Arc<Player>>,
}

fn main() -> std::io::Result<()> {
    let player = Arc::new(Player { id: 42 });
    let value = Match {
        first: Arc::clone(&player),
        second: Some(player),
    };

    let decoded = Match::from_bytes(&value.to_bytes()?)?;
    assert!(decoded.second.as_ref().is_some_and(|p| Arc::ptr_eq(&decoded.first, p)));
    Ok(())
}
```

Reading an object by value requires `Clone + 'static`. The reader caches a clone of each decoded
object and clones the cached value when a back-reference is read as the same Rust type. The
`Arc<T>` and `Rc<T>` wrappers provide `Clone` even when `T` itself lacks it. Use
`Arc::<T>::from_bytes(&bytes)` or `Rc::<T>::from_bytes(&bytes)` to read a shared root, and
`Arc::ptr_eq` or `Rc::ptr_eq` to compare object identity. A handle decoded as `T` must be read
back as `T`, and a handle decoded as `Arc<T>` must be read back as `Arc<T>`.

Back-references to objects still being decoded return `InvalidData`. This covers self-references
and cycles between objects. Create and consume each `ObjectReader` on a single thread. Its
handle cache can contain `Rc`, so the reader is neither `Send` nor `Sync`.

### Adding a type

`ext/` is where new JDK descriptions belong — it holds pre-built implementations, not protocol primitives. Each file is
the hand-written path from [The traits behind the derive](#the-traits-behind-the-derive): a `static Lazy<Class>` with
the real class's name, serialVersionUID and sorted field list, plus `JavaObject` and `JavaSerializable`. For readable types, implement the deserialization traits as well. Compare
output against bytes captured from a real `ObjectOutputStream`.

```sh
cargo test -p serde-java-ext
```

## Limitations

- Reading objects requires a matching class descriptor. Polymorphic fields and Java schema evolution
  are outside the reader's supported scope.
- Derive handles default field serialization. Superclass chains and custom `writeObject` or `readObject` methods
  require manual implementations.

## Development

```sh
cargo build
cargo test --workspace                 # core, derive, and extension tests
cargo test --lib test_serialize_nested # one test
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # the derive macro's integration tests
bash derive/verify-compile-errors.sh   # derive compile-time rejections
cargo test -p serde-java-ext           # the pre-built JDK type descriptions
```

The procedural macros live in `derive/`. Both use `attr.rs` to parse attributes and `ty.rs` to resolve field types.
`expand.rs` generates serialization code, and `deserialize.rs` generates deserialization code.

Tests compare output against fixtures from a real `ObjectOutputStream`. Install JBang and a JDK
to run the workspace tests that generate JVM fixtures. Regenerate fixtures with a JVM when changing
wire behavior.

## License

Apache-2.0. See [LICENSE](LICENSE).

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
