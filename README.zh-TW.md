![logo.png](./logo.png)

# serde-java

[English](README.md) · [简体中文](README.zh-CN.md) · 繁體中文 · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Français](README.fr.md) · [Deutsch](README.de.md)

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

serde-java 是用 Rust 實作的 [Java 物件序列化串流協定][spec]，支援 `java.io.ObjectOutputStream` 產生的位元組格式，串流標頭的魔術數字和版本為 `AC ED 00 05`。

Rust 程式可以寫出供 `java.io.ObjectInputStream` 讀取的串流，也可以從 `java.io.ObjectOutputStream` 產生的串流中讀取受支援的值。函式庫執行時無需 JVM 或 JNI。使用預設欄位序列化的類別可以使用衍生巨集。需要自訂串流格式的類別可以手動實作相應的 trait。

## 安裝

| Crate | 工作區版本 |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.12 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.12 |

```toml
[dependencies]
serde-java = "0.0.12"

# 可選：內建 JDK 型別 (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.12"
```

需要支援 Rust 2024 edition 的工具鏈。

預設啟用的 `derive` 功能提供 `JavaSerialize` 和 `JavaDeserialize`。如果只使用手寫的 trait 實作，可以設定 `default-features = false`。

## 快速上手

假設有以下 Java 類別。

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

在 Rust 中描述這個類，並對實例執行一次序列化和反序列化。這個示例使用 `serde-java-ext` 中的 `ArrayList` 轉接器。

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

`signature` 對應 Java 欄位宣告的型別 `List<String>`。`ArrayList` 轉接器將 `names` 寫成具體的 `java.util.ArrayList`，讀取時還原為 `Vec<String>`。`Boolean` 轉接器負責在 Rust 的 `bool` 與裝箱型別 `java.lang.Boolean` 之間轉換。Java 可以用 `ObjectInputStream` 讀取 `demo.ser`。參見[在欄位中使用轉接器](#在欄位中使用轉接器)。

兩個結構體屬性都是必填項。接收端 JVM 按類別名稱比對。Java 的預設 UID 演算法會對方法和建構函式的簽名做雜湊，因此需要從 Java 類別取得或計算 `serial_version_uid`。參見[計算 serialVersionUID](#計算-serialversionuid)。

衍生巨集在展開時採用 Java 的欄位順序。參見 [Java 欄位順序](#java-欄位順序)。

## 衍生巨集使用的 trait

- `JavaObject::class()` 描述 Java 類別別名稱、`serialVersionUID` 和有序欄位清單。快取後的 `Class` 可以低成本複製。
- `JavaSerializable::write_fields()` 按類別描述元中的順序寫入欄位值。預設的 `write_object()` 委託給 `default_write_object()`。如果 Java 類別自訂了 `writeObject`，請覆寫該方法並設定 `ClassFlags::WRITE_METHOD`。
- `JavaWriteable::write_to()` 將值寫入既有的串流。物件的通用實作負責寫入物件邊界和類別描述元。`JavaWriteableExt` 提供 `to_bytes()` 和 `to_file()`。

下面手動實作同一個 `Demo`，並用 `once_cell` 快取類別描述元。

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

使用 `self.address.write_to(w)?` 寫入巢狀物件。首次寫入會帶有完整的 `TC_OBJECT` 物件記錄。讓 `Writer` trait 進入作用域後，可以用 `w.write(())?` 寫入空值。

要寫入任意 `io::Write`，請建立 `ObjectWriter`。

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // 寫入串流標頭
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn` 將底層輸出包裝成 `write_to` 所需的 `ObjectWriter<&mut dyn io::Write>`，並沿用目前的串流的控制代碼配置狀態及字串和類別描述元的反向參照表。

使用 `Extends::extends` 將子類別值與可序列化的父類別組合起來。手寫的 `write_fields()` 應遵循 `class()` 中的欄位順序。

## 讀取 Java 序列化串流

從包含串流標頭的位元組切片讀取時，透過 `JavaReadableExt` 調用 `T::from_bytes(&bytes)`。從已經打開的串流讀取時，使用 `JavaReadable::read_from`。

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize` 實作 `JavaFieldsDeserializable` 和 `JavaDeserializable`，使用由 `JavaSerialize` 或手寫實作提供的 `JavaObject` 描述元。它支援讀取擁有所有權的純量、字串、巢狀物件、受支援的陣列，以及可為空的字串、物件和陣列。重新命名後的欄位按 Java 欄位順序讀取，跳過的欄位用 `Default::default()` 初始化。

標記了 `with` 的欄位由指定轉接器讀取。參見[在欄位中使用轉接器](#在欄位中使用轉接器)。

在手寫實作中，使用 `Reader::read` 和 `ArrayReader::read_all` 按型別讀取。可以像擁有所有權的 JDK 清單型別一樣，覆寫 `JavaDeserializable::read_object` 來處理類別自訂的資料。類別描述元和參照讀取的範圍見[限制](#限制)。

## 衍生屬性和支援的型別

兩個衍生巨集都要求填寫 `#[java(class = "...", serial_version_uid = ...)]`。欄位支援以下屬性。

- `#[java(rename = "...")]` 更改 Java 端的欄位名，也會影響其排序位置。
- `#[java(skip)]` 從描述元和串流中省略該欄位。讀取時使用 `Default` 初始化。
- `#[java(signature = "...")]` 指定物件或陣列欄位的 Java 型別描述元。
- `#[java(with = "path::to::Adapter")]` 指定預設轉接器型別，寫入使用 `CustomWriter`，讀取使用 `CustomReader`。需要同時指定 `signature`。使用轉接器的欄位與物件和陣列欄位一起排序。參見[在欄位中使用轉接器](#在欄位中使用轉接器)。

兩個衍生巨集都接受帶命名欄位的結構體。對於借用的字串和受支援的陣列切片，`JavaSerialize` 也接受生命週期參數。`JavaDeserialize` 要求欄位擁有所有權，且結構體沒有泛型參數。內建的欄位型別見[型別對應](#型別對應)。

## Java 欄位順序

`ObjectStreamClass` 按 JVM 規則排列欄位。**基本型別欄位在前，物件和陣列欄位在後。每組分別按欄位名字母順序排列。** 手動建構 `Class` 時應遵循此順序。

`#[derive(JavaSerialize)]` 會在展開時完成排序，產生的 `class()` 和 `write_fields()` 使用同一個排序結果。Rust 欄位可以按 Java 原始碼中的順序宣告。

以下 Java 類別可以手寫為排序後的 Rust 描述元。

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

基本型別欄位依次為 `age`、`id`，物件和陣列欄位依次為 `addresses`、`ext1`、`ext2`、`name`。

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

`write_fields()` 和 `read_fields()` 都需要遵循這個順序。

使用衍生巨集時，可以沿用 Java 原始碼的欄位順序，宏會推導出陣列類別描述元 `[Lcom/example/Address;`。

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

`examples/` 中有手寫版和派生版示例，對應的 Java 類別位於 [`examples/java/`](examples/java/)。兩個示例都用 JVM 產生的位元組驗證輸出。

```sh
cargo run --example example         # 手寫實作
cargo run --example example_derive  # 透過衍生巨集產生相同的串流
```

## 計算 serialVersionUID

將 `serial_version_uid` 設定為 Java 類別宣告的值。如果 UID 由 Java 自動計算，請對需要互操作的 Java 建置產物執行 `serialver -classpath path/to/classes com.example.Demo`。[Java 序列化規範][suid-spec]說明瞭預設 UID 的計算方法。倉庫內部的實作在 [`src/suid.rs`](src/suid.rs)。

## 型別對應

以下對應適用於沒有指定 `with` 轉接器的欄位。使用底層 API 時，可以用 `Writer::write` 寫純量和字串，用 `ArrayWriter::write_all` 寫受支援的切片。

| Rust 欄位型別 | Java 欄位型別 | 描述元 |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str`（僅寫入） | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` 並實作對應的讀寫 trait | 物件 | 由 `T::class()` 決定 |
| `Arc<T>`, `Rc<T>`，其中 `T` 為受支援的物件型別 | 共享物件 | 由 `T::class()` 決定 |
| `Vec<T>`，其中 `T` 為受支援的物件型別 | 物件陣列 | 由元素型別的類別描述元決定 |
| `Option<T>`，其中 `T` 為受支援的字串、陣列或物件 | 可空值 | 與 `T` 相同 |

`JavaSerialize` 也接受純量陣列和字串陣列對應的借用切片。Java 按帶正負號的基本型別解釋整數的位元模式。Rust 的 `char` 必須能用一個 UTF-16 碼元表示。手寫實作可以用 `ArrayWriter::write_all` 寫入 `&[char]`。

內建衍生對應的範圍排除 128 位元整數、`Vec<char>`、可為空的基本型別、多維度陣列、元素為 `Option` 的陣列以及巢狀的 `Option`。字串使用 Java 的修訂版 UTF-8。

### 內建 JDK 型別（`serde-java-ext`）

從 `serde_java_ext::java::lang` 或 `serde_java_ext::java::util` 導入 JDK 型別。

| Java 型別 | Rust 型別 | 支援情況 |
| --- | --- | --- |
| `Boolean`、`Character` | `java::lang::{Boolean, Character}` | 讀寫 |
| `Byte`、`Short`、`Integer`、`Long`、`Float`、`Double` | `java::lang` 中的對應型別 | 讀寫，包含 `Number` 父類別 |
| `java.util.Date` | `java::util::Date` | 讀寫 |
| `java.util.ArrayList`、`java.util.LinkedList` | `ArrayList`、`LinkedList`、`ArrayListOwned`、`LinkedListOwned` | 借用版支援寫入，擁有所有權的版本支援讀寫 |
| `java.util.HashMap` | `java::util` 中的 `HashMap`、`HashMapOwned` | 兩個版本均支援寫入 |
| `Throwable`、`StackTraceElement`、`Exception`、`RuntimeException`、`Error` | `java::lang` 中的對應型別 | 寫入。參見 [Throwable](#throwable)。 |

### 裝箱基本型別

用 `From` 建構裝箱值，用 `JavaReadableExt` 讀取。

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

六種數值裝箱型別繼承自 `java.lang.Number`。序列化時會寫入父類別別描述元。

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, 1 個欄位
49 0005 76616c7565                             // int 型別的 value 欄位
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // 父類別的 TC_CLASSDESC, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // 父類別的 UID，零個欄位，無更上層的父類別
01020304                                       // 欄位值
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

`ArrayList` 和 `LinkedList` 借用切片或向量。擁有所有權的版本持有 `Vec<T>`，可在欄位使用比對的具體 Java 描述元時與 `JavaDeserialize` 配合使用。`HashMap` 借用 Rust 的 `HashMap`，`HashMapOwned` 則取得其所有權。這三種 Java 集合都使用自訂序列化。

### 在欄位中使用轉接器

使用 `with` 可以保留 `Vec<String>` 等 Rust 欄位型別，同時讀寫 JDK 集合。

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

`signature` 對應 Java 欄位宣告的型別 `List<String>`。串流中的非空值帶有具體的 `java.util.ArrayList` 描述元。轉接器寫入借用版封裝，並透過 `ArrayListOwned` 讀取並傳回 `Vec<String>`。實際值為 `java.util.LinkedList` 時，使用 `LinkedList` 轉接器。

要自訂轉接器，請為 `with` 指定的型別實作寫入所需的 `serde_java::CustomWriter` 和讀取所需的 `serde_java::CustomReader`。將各 trait 的 `Target` 設為 Rust 欄位型別。如果欄位型別為 `Option<T>`，則設成 `T`。`JavaSerialize` 將借用的值傳給 `serialize_with`，`JavaDeserialize` 調用 `deserialize_from` 取得值。兩個方法都直接操作目前的串流。對於可為空的欄位，衍生巨集會處理 Java `null`，只對非空值調用轉接器。

方法簽名見[轉接器 trait](src/custom.rs)。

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

`Throwable` 寫入異常消息、原因和堆疊追蹤，並將 suppressed exceptions 寫成空清單。使用 `set_cause(Some(Cause::This))` 將未指定的原因編碼為 Java 自參照，或使用 `set_cause(Some(Cause::Other(cause)))` 指定原因。`Exception`、`RuntimeException` 和 `Error` 的建構器傳回 `Arc`，預設使用自參照作為原因。可以透過 `build_with_cause(&cause)` 提供另一個異常。

### 物件識別

普通物件每次寫入都會配置新控制代碼。複製 `Arc<T>` 或 `Rc<T>` 可以讓多個欄位指向同一次配置的物件。再次寫入該物件時，writer 會產生 Java 反向參照。重復的字串和類別描述元也會復用控制代碼。

以下示例讓兩個欄位共享一個玩家物件。同樣的方法也適用於 `Rc<T>`。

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

按值讀取物件要求 `Clone + 'static`。reader 會快取每個已解碼物件的複本。反向參照以相同的 Rust 型別讀取時，reader 會複製快取中的值。`Arc<T>` 和 `Rc<T>` 的 `Clone` 實作無需 `T` 實作 `Clone`。使用 `Arc::<T>::from_bytes(&bytes)` 或 `Rc::<T>::from_bytes(&bytes)` 讀取共享的根物件，使用 `Arc::ptr_eq` 或 `Rc::ptr_eq` 比較物件識別。以 `T` 解碼的控制代碼必須以 `T` 讀取，以 `Arc<T>` 解碼的控制代碼必須以 `Arc<T>` 讀取。

指向仍在解碼的物件的反向參照會傳回 `InvalidData`，包括自參照和物件之間的循環參照。請在同一執行緒中建立和使用每個 `ObjectReader`。它的控制代碼快取可以保存 `Rc`，因此它既非 `Send`，也非 `Sync`。

### 新增型別

新的 JDK 型別實作在 `ext/` 中。每個檔案可以採用[衍生巨集使用的 trait](#衍生巨集使用的-trait)一節中的手寫方式。使用 `static Lazy<Class>` 保存實際類別名稱、`serialVersionUID` 和排序後的欄位清單，再實作 `JavaObject` 和 `JavaSerializable`。可讀取的型別還需實作反序列化 trait。用真實的 `ObjectOutputStream` 產生位元組，並據此驗證輸出。

```sh
cargo test -p serde-java-ext
```

## 限制

- 讀取物件要求類別描述元比對。多型欄位和 Java 序列化類別結構的演進超出 reader 的支援範圍。
- 衍生巨集處理預設欄位序列化。父類別鏈及自訂 `writeObject` 或 `readObject` 需手動實作。

## 開發

```sh
cargo build
cargo test --workspace                 # 核心函式庫、衍生巨集和擴充函式庫測試
cargo test --lib test_serialize_nested # 執行單一測試
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # 衍生巨集整合測試
bash derive/verify-compile-errors.sh   # 衍生巨集的編譯失敗測試
cargo test -p serde-java-ext           # 內建 JDK 型別測試
```

程序巨集位於 `derive/`。兩個宏都使用 `attr.rs` 解析屬性，用 `ty.rs` 解析欄位型別。`expand.rs` 產生序列化程式碼，`deserialize.rs` 產生反序列化程式碼。

測試將輸出與真實 `ObjectOutputStream` 產生的樣本比較。執行需要產生 JVM 樣本的工作區測試前，請安裝 JBang 和 JDK。修改串流格式行為時，使用 JVM 重新產生樣本。

## 授權條款

Apache-2.0。參見 [LICENSE](LICENSE)。

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
