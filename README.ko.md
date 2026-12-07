![logo.png](./logo.png)

# serde-java

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · 한국어 · [Русский](README.ru.md) · [Français](README.fr.md) · [Deutsch](README.de.md)

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

serde-java는 [Java 객체 직렬화 스트림 프로토콜][spec]의 Rust 구현입니다. `java.io.ObjectOutputStream`이 생성하는 바이트 형식을 처리하며, 스트림은 `AC ED 00 05`로 시작합니다.

Rust에서 `java.io.ObjectInputStream`으로 읽을 수 있는 스트림을 쓰고, `java.io.ObjectOutputStream`이 생성한 스트림에서 지원되는 값을 읽을 수 있습니다. 실행 시 JVM이나 JNI는 필요하지 않습니다. 기본 필드 직렬화를 사용하는 클래스에는 derive 매크로를 사용하고, 스트림을 별도로 처리하는 클래스에는 트레이트를 직접 구현합니다.

## 설치

| Crate | 워크스페이스 버전 |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.12 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.12 |

```toml
[dependencies]
serde-java = "0.0.12"

# 선택 사항: 내장 JDK 타입 (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.12"
```

Rust 2024 에디션을 지원하는 툴체인이 필요합니다. `JavaSerialize`와 `JavaDeserialize`는 기본으로 활성화되는 `derive` 기능에서 제공합니다. 트레이트를 직접 구현할 때는 `default-features = false`를 지정할 수 있습니다.

## 빠른 시작

다음 Java 클래스가 있다고 가정합니다.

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

Rust에서 같은 클래스를 정의하고 인스턴스를 직렬화한 뒤 다시 읽습니다. 이 예제의 `ArrayList` 어댑터에는 `serde-java-ext`가 필요합니다.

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

`signature`는 Java 필드에 선언된 타입 `List<String>`의 디스크립터입니다. `ArrayList` 어댑터는 `names`를 구체 타입인 `java.util.ArrayList`로 쓰고 `Vec<String>`으로 읽습니다. `Boolean` 어댑터는 Rust의 `bool`과 박싱된 `java.lang.Boolean`을 서로 변환합니다. Java에서는 `ObjectInputStream`으로 `demo.ser`를 읽을 수 있습니다. 자세한 내용은 [필드에 어댑터 사용하기](#필드에-어댑터-사용하기)를 참고하세요.

구조체에는 클래스 이름과 `serial_version_uid`를 모두 지정해야 합니다. 수신 JVM은 클래스 이름으로 대상을 찾습니다. Java는 기본 UID를 계산할 때 메서드와 생성자의 시그니처를 해시하므로 Java 쪽에서 값을 확인해야 합니다. [serialVersionUID 계산](#serialversionuid-계산)을 참고하세요.

derive 매크로는 확장 시 [Java 필드 순서](#java-필드-순서)를 적용합니다.

## derive가 사용하는 트레이트

- `JavaObject::class()`는 Java 클래스 이름, `serialVersionUID`, 정렬된 필드 목록을 기술합니다. 캐시된 `Class`는 적은 비용으로 복제할 수 있습니다.
- `JavaSerializable::write_fields()`는 디스크립터 순서대로 필드 값을 씁니다. 기본 `write_object()`는 `default_write_object()`에 위임합니다. Java 클래스가 자체 `writeObject`를 사용하면 이 메서드를 재정의하고 `ClassFlags::WRITE_METHOD`를 설정합니다.
- `JavaWriteable::write_to()`는 기존 스트림에 값을 씁니다. 객체의 공통 구현은 객체 경계와 클래스 디스크립터를 처리합니다. `JavaWriteableExt`는 `to_bytes()`와 `to_file()`을 제공합니다.

같은 `Demo`를 직접 구현하고, 클래스 디스크립터를 `once_cell`로 캐시할 수 있습니다.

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

중첩 객체는 `self.address.write_to(w)?`로 씁니다. 새 객체에는 `TC_OBJECT`가 기록됩니다. `Writer` 트레이트를 스코프에 가져오면 `w.write(())?`로 null 참조를 쓸 수 있습니다.

임의의 `io::Write`에 출력하려면 `ObjectWriter`를 생성합니다.

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // 스트림 헤더 쓰기
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn`은 같은 출력 대상을 사용하면서 `write_to`에 필요한 `ObjectWriter<&mut dyn io::Write>`를 전달합니다. 핸들 할당 상태와 문자열 및 클래스의 참조 테이블은 유지됩니다.

`Extends::extends`로 하위 클래스 값과 직렬화 가능한 상위 클래스를 조합합니다. 직접 구현한 `write_fields()`는 `class()`의 필드 순서를 따라야 합니다.

## Java 스트림 읽기

스트림 헤더가 포함된 바이트 슬라이스는 `JavaReadableExt`의 `T::from_bytes(&bytes)`로 읽습니다. 이미 열린 스트림에는 `JavaReadable::read_from`을 사용합니다.

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize`는 `JavaFieldsDeserializable`과 `JavaDeserializable`을 구현합니다. `JavaObject` 디스크립터는 `JavaSerialize` 또는 직접 작성한 구현에서 가져옵니다. 소유된 스칼라 값, 문자열, 중첩 객체, 지원되는 배열과 null을 허용하는 문자열·객체·배열을 읽을 수 있습니다. 이름을 바꾼 필드는 Java 순서로 읽고, 생략한 필드는 `Default::default()`로 초기화합니다.

`with`를 지정한 필드는 해당 어댑터로 읽습니다. [필드에 어댑터 사용하기](#필드에-어댑터-사용하기)를 참고하세요.

직접 구현할 때는 타입에 따라 `Reader::read` 또는 `ArrayReader::read_all`을 사용합니다. 소유형 JDK 리스트처럼 클래스 고유 데이터를 처리하려면 `JavaDeserializable::read_object`를 재정의합니다. 디스크립터와 참조의 지원 범위는 [제한 사항](#제한-사항)을 참고하세요.

## derive 속성과 지원 타입

두 derive 매크로 모두 `#[java(class = "...", serial_version_uid = ...)]`가 필요합니다.

- `#[java(rename = "...")]`는 Java 쪽 필드 이름과 정렬 위치를 바꿉니다.
- `#[java(skip)]`은 디스크립터와 스트림에서 필드를 생략합니다. 읽을 때는 `Default`로 초기화합니다.
- `#[java(signature = "...")]`는 객체나 배열 필드에 선언된 Java 타입의 디스크립터를 지정합니다.
- `#[java(with = "path::to::Adapter")]`는 기본 어댑터 타입을 지정합니다. 쓰기에는 `CustomWriter`를, 읽기에는 `CustomReader`를 사용합니다. `signature`도 명시해야 합니다. 어댑터를 쓰는 필드는 객체 및 배열 필드와 같은 그룹에서 정렬합니다.

두 매크로 모두 이름이 있는 필드를 가진 구조체를 지원합니다. `JavaSerialize`는 빌린 문자열과 지원되는 배열 슬라이스에 수명 매개변수를 사용할 수 있습니다. `JavaDeserialize`는 소유된 필드가 필요하며 구조체에 제네릭 매개변수를 허용하지 않습니다. 기본 필드 타입은 [타입 대응표](#타입-대응표)를 참고하세요.

## Java 필드 순서

`ObjectStreamClass`는 **기본 타입 필드를 먼저, 객체와 배열 필드를 나중에** 배치합니다. 각 그룹은 필드 이름의 사전순으로 정렬합니다. `Class`를 직접 구성할 때도 이 순서를 따릅니다.

`#[derive(JavaSerialize)]`는 확장 시 필드를 정렬하고 같은 순서를 `class()`와 `write_fields()`에 적용합니다. Rust 필드 자체는 원하는 순서로 선언할 수 있습니다.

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

이 예제에서 기본 타입은 `age`, `id` 순서이고, 객체와 배열은 `addresses`, `ext1`, `ext2`, `name` 순서입니다.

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

`write_fields()`와 `read_fields()` 모두 이 순서를 따릅니다. derive 매크로를 사용하면 Java 소스의 필드 순서를 그대로 사용할 수 있으며 배열 클래스 디스크립터 `[Lcom/example/Address;`도 자동으로 구합니다.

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

`examples/`에는 직접 구현한 예제와 derive 예제가 모두 있습니다. 대응하는 Java 클래스는 [`examples/java/`](examples/java/)에 있으며 두 예제 모두 JVM에서 생성한 데이터와 출력을 비교합니다.

```sh
cargo run --example example         # 직접 구현
cargo run --example example_derive  # derive로 같은 스트림 생성
```

## serialVersionUID 계산

`serial_version_uid`에는 Java 클래스가 선언한 값을 사용합니다. Java가 UID를 계산하는 경우 연동 대상 빌드 결과물에 대해 `serialver -classpath path/to/classes com.example.Demo`를 실행합니다. 계산 방식은 [Java 직렬화 명세][suid-spec]에 설명되어 있으며, 저장소 내부 구현은 [`src/suid.rs`](src/suid.rs)에 있습니다.

## 타입 대응표

다음 표는 `with` 어댑터를 지정하지 않은 필드에 적용됩니다. 저수준 API에서는 스칼라 값과 문자열에 `Writer::write`를, 지원되는 슬라이스에는 `ArrayWriter::write_all`을 사용합니다.

| Rust 필드 타입 | Java 필드 타입 | 디스크립터 |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str` (쓰기 전용) | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` 과 해당 읽기 또는 쓰기 트레이트 구현 | 객체 | `T::class()`로 결정 |
| `Arc<T>`, `Rc<T>` (지원되는 객체 타입) | 공유 객체 | `T::class()`로 결정 |
| `Vec<T>` (지원되는 객체 타입) | 객체 배열 | 원소 클래스에서 결정 |
| `Option<T>` (지원되는 문자열, 배열 또는 객체) | null 허용 참조 | `T`와 같음 |

`JavaSerialize`는 스칼라 및 문자열 배열에 대응하는 빌린 슬라이스도 지원합니다. Java는 정수의 비트열을 부호 있는 기본 타입으로 해석합니다. Rust의 `char`는 UTF-16 코드 단위 하나에 들어가야 합니다. 직접 구현할 때는 `ArrayWriter::write_all`로 `&[char]`를 쓸 수 있습니다.

derive 매크로는 128비트 정수, `Vec<char>`, null을 허용하는 기본 타입, 배열의 배열, 원소가 `Option`인 배열, 중첩된 `Option`을 지원하지 않습니다. 문자열은 Java의 수정 UTF-8을 사용합니다.

### 내장 JDK 타입(`serde-java-ext`)

JDK 타입은 `serde_java_ext::java::lang` 또는 `serde_java_ext::java::util`에서 가져옵니다.

| Java 타입 | Rust 타입 | 지원 범위 |
| --- | --- | --- |
| `Boolean`, `Character` | `java::lang::{Boolean, Character}` | 읽기 및 쓰기 |
| `Byte`, `Short`, `Integer`, `Long`, `Float`, `Double` | `java::lang`의 대응 타입 | 읽기 및 쓰기. 상위 클래스는 `Number` |
| `java.util.Date` | `java::util::Date` | 읽기 및 쓰기 |
| `java.util.ArrayList`, `java.util.LinkedList` | `ArrayList`, `LinkedList`, `ArrayListOwned`, `LinkedListOwned` | 빌린 래퍼는 쓰기, 소유형은 읽기 및 쓰기 |
| `java.util.HashMap` | `HashMap`, `HashMapOwned` (`java::util`) | 빌린 맵과 소유한 맵 모두 쓰기 지원 |
| `Throwable`, `StackTraceElement`, `Exception`, `RuntimeException`, `Error` | `java::lang`의 대응 타입 | 쓰기. [Throwable](#throwable) 참고. |

### 박싱된 기본 타입

`From`으로 값을 생성하고 `JavaReadableExt`로 다시 읽습니다.

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

숫자 래퍼 여섯 종류는 `java.lang.Number`를 상속합니다. 직렬화할 때 상위 클래스 디스크립터도 기록됩니다.

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, 필드 1개
49 0005 76616c7565                             // int 타입의 value 필드
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // 상위 클래스의 TC_CLASSDESC, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // 상위 클래스의 UID, 필드와 상위 클래스 없음
01020304                                       // 필드 값
```

### 컬렉션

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

`ArrayList`와 `LinkedList`는 슬라이스나 벡터를 빌립니다. 소유형은 `Vec<T>`를 소유하며 필드에 일치하는 구체 Java 타입 디스크립터를 지정하면 `JavaDeserialize`와 함께 쓸 수 있습니다. `HashMap`은 Rust의 `HashMap`을 빌리고, `HashMapOwned`는 맵의 소유권을 가져옵니다. 이 세 Java 컬렉션은 자체 직렬화 방식을 사용합니다.

### 필드에 어댑터 사용하기

`with`를 사용하면 `Vec<String>`과 같은 Rust 필드 타입으로 JDK 컬렉션을 읽고 쓸 수 있습니다.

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

`signature`는 Java 필드에 선언된 `List<String>`에 대응합니다. 스트림에서 null이 아닌 값에는 구체 타입인 `java.util.ArrayList`의 디스크립터가 붙습니다. 어댑터는 빌린 래퍼를 쓰고 `ArrayListOwned`로 읽어 `Vec<String>`을 반환합니다. 구체 값이 `java.util.LinkedList`라면 `LinkedList` 어댑터를 사용합니다.

사용자 정의 어댑터는 `with`가 지정하는 타입에 쓰기용 `serde_java::CustomWriter`와 읽기용 `serde_java::CustomReader`를 구현합니다. 각 트레이트의 `Target`은 Rust 필드 타입으로 지정하고, `Option<T>` 필드라면 `T`로 지정합니다. `JavaSerialize`는 빌린 값을 `serialize_with`에 전달하고, `JavaDeserialize`는 `deserialize_from`에서 값을 받습니다. 두 메서드 모두 현재 스트림을 처리합니다. null을 허용하는 필드의 Java `null`은 derive 매크로가 처리하며, 값이 있을 때 어댑터를 호출합니다.

메서드 시그니처는 [어댑터 트레이트](src/custom.rs)를 참고하세요.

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

`Throwable`은 메시지, 원인, 스택 트레이스를 쓰고 억제된 예외는 빈 리스트로 기록합니다. 지정되지 않은 원인을 Java의 자기 참조로 기록하려면 `set_cause(Some(Cause::This))`를, 원인을 명시하려면 `set_cause(Some(Cause::Other(cause)))`를 사용합니다. `Exception`, `RuntimeException`, `Error` 빌더는 `Arc`를 반환하며 기본으로 자기 참조를 설정합니다. `build_with_cause(&cause)`로 다른 예외를 지정할 수 있습니다.

### 객체 동일성

일반 객체는 쓸 때마다 새 핸들을 얻습니다. `Arc<T>`나 `Rc<T>`를 복제하면 여러 필드가 같은 할당을 가리킵니다. 이후 같은 객체를 쓰면 Java 역참조를 기록합니다. 반복되는 문자열과 클래스 디스크립터의 핸들도 재사용합니다.

다음 예제는 두 필드가 같은 플레이어를 공유하도록 합니다. `Rc<T>`에도 같은 방식을 적용할 수 있습니다.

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

객체를 값으로 읽으려면 `Clone + 'static`이 필요합니다. 리더는 디코딩된 각 객체의 복제본을 캐시하고, 같은 Rust 타입으로 역참조를 읽을 때 캐시의 값을 복제합니다. `Arc<T>`와 `Rc<T>`는 `T`에 `Clone` 구현이 없어도 복제할 수 있습니다. 공유 루트는 `Arc::<T>::from_bytes(&bytes)`나 `Rc::<T>::from_bytes(&bytes)`로 읽고, 동일성은 `Arc::ptr_eq`나 `Rc::ptr_eq`로 비교합니다. `T`로 디코딩한 핸들은 `T`로, `Arc<T>`로 디코딩한 핸들은 `Arc<T>`로 읽어야 합니다.

자기 참조나 객체 간 순환처럼 아직 디코딩 중인 객체를 가리키는 역참조는 `InvalidData`를 반환합니다. 각 `ObjectReader`는 같은 스레드에서 생성하고 사용합니다. 핸들 캐시에 `Rc`가 들어갈 수 있으므로 `Send`와 `Sync`를 구현하지 않습니다.

### 타입 추가하기

JDK 타입은 `ext/`에 추가합니다. [derive가 사용하는 트레이트](#derive가-사용하는-트레이트)의 직접 구현 예제처럼 실제 클래스 이름, `serialVersionUID`, 정렬된 필드 목록을 `static Lazy<Class>`에 저장하고 `JavaObject`와 `JavaSerializable`을 구현합니다. 읽기를 지원하려면 역직렬화 트레이트도 구현합니다. 실제 `ObjectOutputStream`에서 얻은 바이트와 출력을 비교합니다.

```sh
cargo test -p serde-java-ext
```

## 제한 사항

- 객체를 읽으려면 일치하는 클래스 디스크립터가 필요합니다. 다형적 필드와 Java 스키마 변경은 지원 범위에 포함되지 않습니다.
- derive 매크로는 기본 필드 직렬화를 처리합니다. 상속 계층과 사용자 정의 `writeObject` 및 `readObject`는 직접 구현해야 합니다.

## 개발

```sh
cargo build
cargo test --workspace                 # 코어, derive, 확장 테스트
cargo test --lib test_serialize_nested # 테스트 하나 실행
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # derive 매크로 통합 테스트
bash derive/verify-compile-errors.sh   # derive 컴파일 오류 테스트
cargo test -p serde-java-ext           # 내장 JDK 타입 테스트
```

절차적 매크로는 `derive/`에 있습니다. 두 매크로 모두 `attr.rs`로 속성을 파싱하고 `ty.rs`로 필드 타입을 해석합니다. `expand.rs`는 직렬화 코드를, `deserialize.rs`는 역직렬화 코드를 생성합니다.

테스트는 실제 `ObjectOutputStream`에서 얻은 데이터와 출력을 비교합니다. JVM 테스트 데이터를 생성하는 워크스페이스 테스트를 실행하려면 JBang과 JDK가 필요합니다. 스트림 동작을 변경할 때는 JVM에서 테스트 데이터를 다시 생성합니다.

## 라이선스

Apache-2.0. [LICENSE](LICENSE)를 참고하세요.

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
