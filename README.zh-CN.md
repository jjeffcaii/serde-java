![logo.png](./logo.png)

# serde-java

[English](README.md) · 简体中文 · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Français](README.fr.md) · [Deutsch](README.de.md)

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

serde-java 是用 Rust 实现的 [Java 对象序列化流协议][spec]，支持 `java.io.ObjectOutputStream` 生成的字节格式，流头的魔数和版本为 `AC ED 00 05`。

Rust 程序可以写出供 `java.io.ObjectInputStream` 读取的流，也可以从 `java.io.ObjectOutputStream` 生成的流中读取受支持的值。库运行时无需 JVM 或 JNI。使用默认字段序列化的类可以使用派生宏。需要自定义流格式的类可以手动实现相应的 trait。

## 安装

| Crate | 工作区版本 |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.11 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.11 |

```toml
[dependencies]
serde-java = "0.0.11"

# 可选：内置 JDK 类型 (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.11"
```

需要支持 Rust 2024 edition 的工具链。

默认启用的 `derive` 特性提供 `JavaSerialize` 和 `JavaDeserialize`。如果只使用手写的 trait 实现，可以设置 `default-features = false`。

## 快速开始

假设有以下 Java 类。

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

在 Rust 中描述这个类，并对实例执行一次序列化和反序列化。这个示例使用 `serde-java-ext` 中的 `ArrayList` 适配器。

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

`signature` 对应 Java 字段声明的类型 `List<String>`。`ArrayList` 适配器将 `names` 写成具体的 `java.util.ArrayList`，读取时还原为 `Vec<String>`。`Boolean` 适配器负责在 Rust 的 `bool` 与装箱类型 `java.lang.Boolean` 之间转换。Java 可以用 `ObjectInputStream` 读取 `demo.ser`。参见[在字段中使用适配器](#在字段中使用适配器)。

两个容器属性都是必填项。接收端 JVM 按类名匹配。Java 的默认 UID 算法会对方法和构造函数的签名做哈希，因此需要从 Java 类获取或计算 `serial_version_uid`。参见[计算 serialVersionUID](#计算-serialversionuid)。

派生宏在展开时采用 Java 的字段顺序。参见 [Java 字段顺序](#java-字段顺序)。

## 派生宏使用的 trait

- `JavaObject::class()` 描述 Java 类名、`serialVersionUID` 和有序字段列表。缓存后的 `Class` 可以低成本克隆。
- `JavaSerializable::write_fields()` 按类描述符中的顺序写入字段值。默认的 `write_object()` 委托给 `default_write_object()`。如果 Java 类自定义了 `writeObject`，请覆写该方法并设置 `ClassFlags::WRITE_METHOD`。
- `JavaWriteable::write_to()` 将值写入已有的流。对象的通用实现负责写入对象边界和类描述符。`JavaWriteableExt` 提供 `to_bytes()` 和 `to_file()`。

下面手动实现同一个 `Demo`，并用 `once_cell` 缓存类描述符。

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

使用 `self.address.write_to(w)?` 写入嵌套对象。首次写入会带有完整的 `TC_OBJECT` 对象记录。让 `Writer` trait 进入作用域后，可以用 `w.write(())?` 写入空引用。

要写入任意 `io::Write`，请创建 `ObjectWriter`。

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // 写入流头
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn` 将底层输出包装成 `write_to` 所需的 `ObjectWriter<&mut dyn io::Write>`，并沿用当前流的句柄分配状态及字符串和类描述符的回引用表。

使用 `Extends::extends` 将子类值与可序列化的父类组合起来。手写的 `write_fields()` 应遵循 `class()` 中的字段顺序。

## 读取 Java 序列化流

从包含流头的字节切片读取时，通过 `JavaReadableExt` 调用 `T::from_bytes(&bytes)`。从已经打开的流读取时，使用 `JavaReadable::read_from`。

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize` 实现 `JavaFieldsDeserializable` 和 `JavaDeserializable`，使用由 `JavaSerialize` 或手写实现提供的 `JavaObject` 描述符。它支持读取拥有所有权的标量、字符串、嵌套对象、受支持的数组，以及可为空的字符串、对象和数组。重命名后的字段按 Java 字段顺序读取，跳过的字段用 `Default::default()` 初始化。

标记了 `with` 的字段由指定适配器读取。参见[在字段中使用适配器](#在字段中使用适配器)。

在手写实现中，使用 `Reader::read` 和 `ArrayReader::read_all` 按类型读取。可以像拥有所有权的 JDK 列表类型一样，覆写 `JavaDeserializable::read_object` 来处理类自定义的数据。类描述符和引用读取的范围见[限制](#限制)。

## 派生属性和支持的类型

两个派生宏都要求填写 `#[java(class = "...", serial_version_uid = ...)]`。字段支持以下属性。

- `#[java(rename = "...")]` 更改 Java 端的字段名，也会影响其排序位置。
- `#[java(skip)]` 从描述符和流中省略该字段。读取时使用 `Default` 初始化。
- `#[java(signature = "...")]` 指定对象或数组字段的 Java 类型描述符。
- `#[java(with = "path::to::Adapter")]` 指定默认适配器类型，写入使用 `CustomWriter`，读取使用 `CustomReader`。需要同时指定 `signature`。使用适配器的字段与对象和数组字段一起排序。参见[在字段中使用适配器](#在字段中使用适配器)。

两个派生宏都接受带命名字段的结构体。对于借用的字符串和受支持的数组切片，`JavaSerialize` 也接受生命周期参数。`JavaDeserialize` 要求字段拥有所有权，且结构体没有泛型参数。内置的字段类型见[类型映射](#类型映射)。

## Java 字段顺序

`ObjectStreamClass` 按 JVM 规则排列字段。**基本类型字段在前，对象和数组字段在后。每组分别按字段名字母顺序排列。** 手动构建 `Class` 时应遵循此顺序。

`#[derive(JavaSerialize)]` 会在展开时完成排序，生成的 `class()` 和 `write_fields()` 使用同一个排序结果。Rust 字段可以按 Java 源码中的顺序声明。

以下 Java 类可以手写为排序后的 Rust 描述符。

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

基本类型字段依次为 `age`、`id`，对象和数组字段依次为 `addresses`、`ext1`、`ext2`、`name`。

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

`write_fields()` 和 `read_fields()` 都需要遵循这个顺序。

使用派生宏时，可以沿用 Java 源码的字段顺序，宏会推导出数组类描述符 `[Lcom/example/Address;`。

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

`examples/` 中有手写版和派生版示例，对应的 Java 类位于 [`examples/java/`](examples/java/)。两个示例都用 JVM 生成的字节验证输出。

```sh
cargo run --example example         # 手写实现
cargo run --example example_derive  # 通过派生宏生成相同的流
```

## 计算 serialVersionUID

将 `serial_version_uid` 设置为 Java 类声明的值。如果 UID 由 Java 自动计算，请对需要互操作的 Java 构建产物运行 `serialver -classpath path/to/classes com.example.Demo`。[Java 序列化规范][suid-spec]说明了默认 UID 的计算方法。仓库内部的实现在 [`src/suid.rs`](src/suid.rs)。

## 类型映射

以下映射适用于没有指定 `with` 适配器的字段。使用底层 API 时，可以用 `Writer::write` 写标量和字符串，用 `ArrayWriter::write_all` 写受支持的切片。

| Rust 字段类型 | Java 字段类型 | 描述符 |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str`（仅写入） | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` 并实现对应的读写 trait | 对象 | 由 `T::class()` 决定 |
| `Arc<T>`, `Rc<T>`，其中 `T` 为受支持的对象类型 | 共享对象 | 由 `T::class()` 决定 |
| `Vec<T>`，其中 `T` 为受支持的对象类型 | 对象数组 | 由元素类型的类描述符决定 |
| `Option<T>`，其中 `T` 为受支持的字符串、数组或对象 | 可空引用 | 与 `T` 相同 |

`JavaSerialize` 也接受标量数组和字符串数组对应的借用切片。Java 按有符号的基本类型解释整数位模式。Rust 的 `char` 必须能用一个 UTF-16 代码单元表示。手写实现可以用 `ArrayWriter::write_all` 写入 `&[char]`。

内置派生映射的范围排除 128 位整数、`Vec<char>`、可为空的基本类型、多维数组、元素为 `Option` 的数组以及嵌套的 `Option`。字符串使用 Java 的修订版 UTF-8。

### 内置 JDK 类型（`serde-java-ext`）

从 `serde_java_ext::java::lang` 或 `serde_java_ext::java::util` 导入 JDK 类型。

| Java 类型 | Rust 类型 | 支持情况 |
| --- | --- | --- |
| `Boolean`、`Character` | `java::lang::{Boolean, Character}` | 读写 |
| `Byte`、`Short`、`Integer`、`Long`、`Float`、`Double` | `java::lang` 中的对应类型 | 读写，包含 `Number` 父类 |
| `java.util.Date` | `java::util::Date` | 读写 |
| `java.util.ArrayList`、`java.util.LinkedList` | `ArrayList`、`LinkedList`、`ArrayListOwned`、`LinkedListOwned` | 借用版支持写入，拥有所有权的版本支持读写 |
| `java.util.HashMap` | `java::util` 中的 `HashMap`、`HashMapOwned` | 两个版本均支持写入 |
| `Throwable`、`StackTraceElement`、`Exception`、`RuntimeException`、`Error` | `java::lang` 中的对应类型 | 写入。参见 [Throwable](#throwable)。 |

### 装箱基本类型

用 `From` 构造装箱值，用 `JavaReadableExt` 读取。

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

六种数值装箱类型继承自 `java.lang.Number`。序列化时会写入父类描述符。

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, 1 个字段
49 0005 76616c7565                             // int 类型的 value 字段
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // 父类的 TC_CLASSDESC, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // 父类的 UID，零个字段，无更上层的父类
01020304                                       // 字段值
```

### 集合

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

`ArrayList` 和 `LinkedList` 借用切片或向量。拥有所有权的版本持有 `Vec<T>`，可在字段使用匹配的具体 Java 描述符时与 `JavaDeserialize` 配合使用。`HashMap` 借用 Rust 的 `HashMap`，`HashMapOwned` 则取得其所有权。这三种 Java 集合都使用自定义序列化。

### 在字段中使用适配器

使用 `with` 可以保留 `Vec<String>` 等 Rust 字段类型，同时读写 JDK 集合。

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

`signature` 对应 Java 字段声明的类型 `List<String>`。流中的非空值带有具体的 `java.util.ArrayList` 描述符。适配器写入借用版封装，并通过 `ArrayListOwned` 读取并返回 `Vec<String>`。实际值为 `java.util.LinkedList` 时，使用 `LinkedList` 适配器。

要自定义适配器，请为 `with` 指定的类型实现写入所需的 `serde_java::CustomWriter` 和读取所需的 `serde_java::CustomReader`。将各 trait 的 `Target` 设为 Rust 字段类型。如果字段类型为 `Option<T>`，则设为 `T`。`JavaSerialize` 将借用的值传给 `serialize_with`，`JavaDeserialize` 调用 `deserialize_from` 取得值。两个方法都直接操作当前流。对于可为空的字段，派生宏会处理 Java `null`，只对非空值调用适配器。

方法签名见[适配器 trait](src/custom.rs)。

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

`Throwable` 写入异常消息、原因和堆栈跟踪，并将 suppressed exceptions 写成空列表。使用 `set_cause(Some(Cause::This))` 将未指定的原因编码为 Java 自引用，或使用 `set_cause(Some(Cause::Other(cause)))` 指定原因。`Exception`、`RuntimeException` 和 `Error` 的构建器返回 `Arc`，默认使用自引用作为原因。可以通过 `build_with_cause(&cause)` 提供另一个异常。

### 对象标识

普通对象每次写入都会分配新句柄。克隆 `Arc<T>` 或 `Rc<T>` 可以让多个字段指向同一次分配的对象。再次写入该对象时，writer 会生成 Java 回引用。重复的字符串和类描述符也会复用句柄。

以下示例让两个字段共享一个玩家对象。同样的方法也适用于 `Rc<T>`。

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

按值读取对象要求 `Clone + 'static`。reader 会缓存每个已解码对象的副本。回引用以相同的 Rust 类型读取时，reader 会克隆缓存中的值。`Arc<T>` 和 `Rc<T>` 的 `Clone` 实现无需 `T` 实现 `Clone`。使用 `Arc::<T>::from_bytes(&bytes)` 或 `Rc::<T>::from_bytes(&bytes)` 读取共享的根对象，使用 `Arc::ptr_eq` 或 `Rc::ptr_eq` 比较对象标识。以 `T` 解码的句柄必须以 `T` 读取，以 `Arc<T>` 解码的句柄必须以 `Arc<T>` 读取。

指向仍在解码的对象的回引用会返回 `InvalidData`，包括自引用和对象之间的循环引用。请在同一线程中创建和使用每个 `ObjectReader`。它的句柄缓存可以保存 `Rc`，因此它既非 `Send`，也非 `Sync`。

### 添加类型

新的 JDK 类型实现在 `ext/` 中。每个文件可以采用[派生宏使用的 trait](#派生宏使用的-trait)一节中的手写方式。使用 `static Lazy<Class>` 保存实际类名、`serialVersionUID` 和排序后的字段列表，再实现 `JavaObject` 和 `JavaSerializable`。可读取的类型还需实现反序列化 trait。用真实的 `ObjectOutputStream` 生成字节，并据此验证输出。

```sh
cargo test -p serde-java-ext
```

## 限制

- 读取对象要求类描述符匹配。多态字段和 Java 序列化类结构的演进超出 reader 的支持范围。
- 派生宏处理默认字段序列化。父类链及自定义 `writeObject` 或 `readObject` 需手动实现。

## 开发

```sh
cargo build
cargo test --workspace                 # 核心库、派生宏和扩展库测试
cargo test --lib test_serialize_nested # 运行单个测试
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # 派生宏集成测试
bash derive/verify-compile-errors.sh   # 派生宏的编译失败测试
cargo test -p serde-java-ext           # 内置 JDK 类型测试
```

过程宏位于 `derive/`。两个宏都使用 `attr.rs` 解析属性，用 `ty.rs` 解析字段类型。`expand.rs` 生成序列化代码，`deserialize.rs` 生成反序列化代码。

测试将输出与真实 `ObjectOutputStream` 生成的样本比较。运行需要生成 JVM 样本的工作区测试前，请安装 JBang 和 JDK。修改流格式行为时，使用 JVM 重新生成样本。

## 许可证

Apache-2.0。参见 [LICENSE](LICENSE)。

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
