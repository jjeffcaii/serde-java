![logo.png](./logo.png)

# serde-java

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · 日本語 · [한국어](README.ko.md) · [Русский](README.ru.md) · [Français](README.fr.md) · [Deutsch](README.de.md)

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

serde-java は、[Java オブジェクトシリアライズストリームプロトコル][spec]の Rust 実装です。`java.io.ObjectOutputStream` が出力するバイト形式を扱い、ストリームは `AC ED 00 05` で始まります。

Rust から `java.io.ObjectInputStream` が読めるストリームを書き出し、`java.io.ObjectOutputStream` が生成したストリームから対応する値を読み取れます。実行時に JVM や JNI は不要です。既定のフィールド処理を使うクラスには derive マクロを、独自の処理があるクラスにはトレイトの手動実装を使用します。

## インストール

| Crate | ワークスペースのバージョン |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.12 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.12 |

```toml
[dependencies]
serde-java = "0.0.12"

# オプション：組み込みの JDK 型 (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.12"
```

Rust 2024 エディションに対応するツールチェーンが必要です。`JavaSerialize` と `JavaDeserialize` は既定で有効な `derive` フィーチャーに含まれます。トレイトを手動実装する場合は `default-features = false` を指定できます。

## クイックスタート

次の Java クラスを使用します。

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

Rust 側で同じクラスを定義し、インスタンスを書き出して読み戻します。この例の `ArrayList` アダプターには `serde-java-ext` が必要です。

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

`signature` には Java フィールドの宣言型 `List<String>` に対応する記述子を指定します。`ArrayList` アダプターは `names` を具体型の `java.util.ArrayList` として書き出し、`Vec<String>` として読み戻します。`Boolean` アダプターは Rust の `bool` とボックス化された `java.lang.Boolean` を相互に変換します。Java では `ObjectInputStream` で `demo.ser` を読み取れます。[フィールドでアダプターを使う](#フィールドでアダプターを使う)を参照してください。

構造体の属性にはクラス名と `serial_version_uid` の両方が必要です。受信側の JVM はクラス名で照合します。Java の既定の UID はメソッドやコンストラクターのシグネチャをハッシュして算出するため、Java 側の値を確認してください。[serialVersionUID の計算](#serialversionuid-の計算)を参照してください。

derive マクロは展開時に [Java のフィールド順序](#java-のフィールド順序)を適用します。

## derive が使用するトレイト

- `JavaObject::class()` は Java のクラス名、`serialVersionUID`、順序付きのフィールド一覧を記述します。キャッシュした `Class` は低コストで複製できます。
- `JavaSerializable::write_fields()` は記述子の順にフィールドを書き出します。既定の `write_object()` は `default_write_object()` に処理を委譲します。Java 側で独自の `writeObject` を使う場合は上書きし、`ClassFlags::WRITE_METHOD` を設定します。
- `JavaWriteable::write_to()` は既存のストリームに値を書き込みます。オブジェクト向けの汎用実装がオブジェクトの境界とクラス記述子を処理します。`JavaWriteableExt` は `to_bytes()` と `to_file()` を提供します。

同じ `Demo` を手動で実装し、クラス記述子を `once_cell` でキャッシュします。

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

ネストしたオブジェクトは `self.address.write_to(w)?` で書き出します。新規オブジェクトには `TC_OBJECT` が付きます。`Writer` トレイトをスコープに入れ、`w.write(())?` で null 参照を書き出せます。

任意の `io::Write` に出力する場合は `ObjectWriter` を作成します。

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // ストリームヘッダーを書き込む
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn` は同じ出力先を使い、`write_to` が受け取る `ObjectWriter<&mut dyn io::Write>` を渡します。ハンドルの割り当て状態と文字列・クラスの参照テーブルは引き継がれます。

`Extends::extends` で子クラスの値とシリアライズ可能な親クラスを組み合わせます。手書きの `write_fields()` は `class()` に記述した順序に従います。

## Java ストリームの読み取り

ストリームヘッダーを含むバイトスライスには、`JavaReadableExt` の `T::from_bytes(&bytes)` を使用します。既存のストリームからは `JavaReadable::read_from` を使用します。

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize` は `JavaFieldsDeserializable` と `JavaDeserializable` を実装します。`JavaObject` の記述子は `JavaSerialize` または手動実装から取得します。所有されたスカラー値、文字列、ネストしたオブジェクト、対応する配列、null 許容の文字列・オブジェクト・配列を読み取れます。名前を変更したフィールドは Java 側の順序で読み取り、省略したフィールドは `Default::default()` で初期化します。

`with` を指定したフィールドは、指定先のアダプターで読み取ります。[フィールドでアダプターを使う](#フィールドでアダプターを使う)を参照してください。

手動実装では型に応じて `Reader::read` または `ArrayReader::read_all` を使用します。所有型の JDK リストと同様に、クラス固有のデータには `JavaDeserializable::read_object` を上書きします。対応範囲は[制限事項](#制限事項)を参照してください。

## derive 属性と対応型

両方の derive マクロに `#[java(class = "...", serial_version_uid = ...)]` が必要です。

- `#[java(rename = "...")]` は Java 側のフィールド名と並び順を変更します。
- `#[java(skip)]` は記述子とストリームからフィールドを省き、読み取り時に `Default` で初期化します。
- `#[java(signature = "...")]` はオブジェクトまたは配列フィールドの宣言型の記述子を指定します。
- `#[java(with = "path::to::Adapter")]` は既定のアダプター型を指定します。書き込みには `CustomWriter`、読み込みには `CustomReader` を使います。`signature` も明示します。アダプター付きのフィールドはオブジェクトや配列と同じグループで並べ替えます。

両方とも名前付きフィールドを持つ構造体に対応します。`JavaSerialize` は借用文字列や対応するスライスに使うライフタイムパラメーターにも対応します。`JavaDeserialize` の構造体には所有型のフィールドが必要で、ジェネリックパラメーターは使用できません。[型の対応表](#型の対応表)を参照してください。

## Java のフィールド順序

`ObjectStreamClass` は**プリミティブ型を先に、オブジェクトと配列を後に**配置します。各グループ内はフィールド名の辞書順です。`Class` を手動で組み立てる場合はこの順序に従います。

`#[derive(JavaSerialize)]` は展開時に並べ替え、生成する `class()` と `write_fields()` に同じ順序を使います。Rust 側の宣言順は自由です。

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

この例のプリミティブ型は `age`、`id` の順で、オブジェクトと配列は `addresses`、`ext1`、`ext2`、`name` の順です。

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

`write_fields()` と `read_fields()` の両方がこの順に従います。derive を使えば Java の宣言順をそのまま使え、配列クラスの `[Lcom/example/Address;` も自動で求まります。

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

`examples/` には手動実装版と derive 版があります。対応する Java クラスは [`examples/java/`](examples/java/) にあり、どちらの例も JVM で生成したデータと出力を比較します。

```sh
cargo run --example example         # 手動実装
cargo run --example example_derive  # derive で同じストリームを生成
```

## serialVersionUID の計算

Java クラスが宣言している値を `serial_version_uid` に設定します。Java が値を計算する場合は、連携する Java のビルド成果物に対して `serialver -classpath path/to/classes com.example.Demo` を実行してください。計算方法は [Java シリアライズ仕様][suid-spec]に記載されており、リポジトリ内の実装は [`src/suid.rs`](src/suid.rs) にあります。

## 型の対応表

次の表は `with` アダプターを指定しない場合に適用されます。低レベル API では、スカラー値と文字列に `Writer::write`、対応するスライスに `ArrayWriter::write_all` を使います。

| Rust のフィールド型 | Java のフィールド型 | 記述子 |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str` （書き込み専用） | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` と対応する読み書き用トレイトを実装 | オブジェクト | `T::class()` から取得 |
| `Arc<T>`, `Rc<T>` （対応するオブジェクト型） | 共有オブジェクト | `T::class()` から取得 |
| `Vec<T>` （対応するオブジェクト型） | オブジェクト配列 | 要素のクラスから取得 |
| `Option<T>` （対応する文字列、配列、オブジェクト型） | null 許容の参照 | `T` と同じ |

`JavaSerialize` はスカラー型や文字列の配列に対応する借用スライスも受け取れます。整数のビット列は Java で符号付きプリミティブ型として解釈されます。Rust の `char` は UTF-16 のコード単位一つに収まる必要があります。`&[char]` は `ArrayWriter::write_all` を直接使用して書き込めます。

derive マクロでは 128 ビット整数、`Vec<char>`、null 許容のプリミティブ型、配列の配列、要素が `Option` の配列、ネストした `Option` は扱えません。文字列には Java の修正 UTF-8 を使います。

### 組み込みの JDK 型（`serde-java-ext`）

JDK 型は `serde_java_ext::java::lang` または `serde_java_ext::java::util` からインポートします。

| Java 型 | Rust 型 | 対応範囲 |
| --- | --- | --- |
| `Boolean`, `Character` | `java::lang::{Boolean, Character}` | 読み書き |
| `Byte`, `Short`, `Integer`, `Long`, `Float`, `Double` | `java::lang` の対応型 | 読み書き。親クラスは `Number` |
| `java.util.Date` | `java::util::Date` | 読み書き |
| `java.util.ArrayList`, `java.util.LinkedList` | `ArrayList`, `LinkedList`, `ArrayListOwned`, `LinkedListOwned` | 借用型は書き込み、所有型は読み書き |
| `java.util.HashMap` | `HashMap`, `HashMapOwned` （`java::util`） | 借用型と所有型の両方で書き込み |
| `Throwable`, `StackTraceElement`, `Exception`, `RuntimeException`, `Error` | `java::lang` の対応型 | 書き込み。[Throwable](#throwable)を参照。 |

### ボックス化されたプリミティブ型

`From` で値を作成し、`JavaReadableExt` で読み戻します。

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

6 種類の数値ラッパーは `java.lang.Number` のサブクラスです。出力には親クラスの記述子が含まれます。

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, フィールド 1 個
49 0005 76616c7565                             // int 型の value フィールド
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // 親クラスの TC_CLASSDESC, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // 親クラスの UID、フィールドなし、さらに親クラスなし
01020304                                       // フィールド値
```

### コレクション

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

`ArrayList` と `LinkedList` はスライスやベクターを借用します。所有型は `Vec<T>` を所有し、フィールドに対応する具体型の Java 記述子を指定すれば `JavaDeserialize` と併用できます。`HashMap` は Rust の `HashMap` を借用し、`HashMapOwned` は所有権を取得します。これら三つの Java コレクションは独自のシリアライズ処理を使います。

### フィールドでアダプターを使う

`with` を使うと、`Vec<String>` などの Rust フィールド型のまま JDK コレクションを読み書きできます。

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

`signature` は Java の宣言型 `List<String>` に対応します。null 以外の値には `java.util.ArrayList` の具体型の記述子が付きます。アダプターは借用ラッパーを書き込み、`ArrayListOwned` で読み取って `Vec<String>` を返します。具体型が `java.util.LinkedList` の場合は `LinkedList` アダプターを使います。

独自のアダプターでは、`with` が指す型に書き込み用の `serde_java::CustomWriter` と読み込み用の `serde_java::CustomReader` を実装します。各トレイトの `Target` は Rust フィールド型に設定し、`Option<T>` なら `T` を設定します。`JavaSerialize` は値を借用して `serialize_with` を呼び、`JavaDeserialize` は `deserialize_from` から値を受け取ります。両メソッドは現在のストリームを処理します。null 許容のフィールドでは derive マクロが `null` を処理し、値がある場合にアダプターを呼び出します。

メソッドのシグネチャは[アダプタートレイト](src/custom.rs)を参照してください。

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

`Throwable` はメッセージ、原因、スタックトレースを書き出し、抑制された例外には空リストを使います。原因が未指定であることを Java の自己参照として表すには `set_cause(Some(Cause::This))` を、明示的に指定するには `set_cause(Some(Cause::Other(cause)))` を使います。`Exception`、`RuntimeException`、`Error` のビルダーは `Arc` を返し、既定では自己参照を設定します。別の例外は `build_with_cause(&cause)` で指定できます。

### オブジェクトの同一性

通常のオブジェクトは書き込むたびに新しいハンドルを取得します。`Arc<T>` または `Rc<T>` を複製して同じ割り当てを複数のフィールドに渡すと、2 回目以降の書き込みでは Java の後方参照が生成されます。重複する文字列とクラス記述子のハンドルも再利用されます。

この例では、二つのフィールドが同じプレーヤーを共有します。`Rc<T>` でも同様です。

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

値として読み取るオブジェクトには `Clone + 'static` が必要です。リーダーは読み取った値の複製をキャッシュし、同じ Rust 型で後方参照を読み取るとキャッシュから複製します。`Arc<T>` と `Rc<T>` は `T` に `Clone` がなくても複製できます。共有ルートは `Arc::<T>::from_bytes(&bytes)` や `Rc::<T>::from_bytes(&bytes)` で読み取り、同一性は `Arc::ptr_eq` や `Rc::ptr_eq` で確認します。`T` として読み取ったハンドルは `T`、`Arc<T>` として読み取ったハンドルは `Arc<T>` として参照します。

自分自身や循環する別のオブジェクトなど、デコード中のオブジェクトへの後方参照は `InvalidData` を返します。`ObjectReader` は同じスレッドで作成して使います。ハンドルのキャッシュに `Rc` が入るため、`Send` と `Sync` は実装していません。

### 型を追加する

JDK 型を追加する場合は `ext/` で実装します。[derive が使用するトレイト](#derive-が使用するトレイト)の手動実装と同様に、`static Lazy<Class>` に実際のクラス名、`serialVersionUID`、並べ替え済みのフィールドを設定し、`JavaObject` と `JavaSerializable` を実装します。読み取りにも対応する場合はデシリアライズ用トレイトを実装します。実際の `ObjectOutputStream` で生成したデータと比較して検証します。

```sh
cargo test -p serde-java-ext
```

## 制限事項

- オブジェクトの読み取りには一致するクラス記述子が必要です。ポリモーフィックなフィールドと Java スキーマの進化には対応していません。
- derive マクロは既定のフィールドシリアライズに対応します。親クラスの連鎖や独自の `writeObject`、`readObject` は手動実装が必要です。

## 開発

```sh
cargo build
cargo test --workspace                 # コア、derive、拡張のテスト
cargo test --lib test_serialize_nested # テストを 1 件実行
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # derive マクロの統合テスト
bash derive/verify-compile-errors.sh   # derive のコンパイルエラーテスト
cargo test -p serde-java-ext           # 組み込み JDK 型のテスト
```

手続きマクロは `derive/` にあります。どちらも `attr.rs` で属性を解析し、`ty.rs` でフィールド型を解決します。`expand.rs` はシリアライズコードを、`deserialize.rs` はデシリアライズコードを生成します。

テストでは、実際の `ObjectOutputStream` から得たデータと出力を比較します。JVM データを生成するワークスペースのテストには JBang と JDK が必要です。ストリーム形式の動作を変更したら、JVM でテストデータを再生成します。

## ライセンス

Apache-2.0。[LICENSE](LICENSE)を参照してください。

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
