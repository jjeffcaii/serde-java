![logo.png](./logo.png)

# serde-java

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · Русский · [Français](README.fr.md) · [Deutsch](README.de.md)

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

serde-java реализует на Rust [протокол потоковой сериализации объектов Java][spec]. Это байтовый формат, который записывает `java.io.ObjectOutputStream`. Поток начинается с `AC ED 00 05`.

Программы на Rust могут записывать потоки для `java.io.ObjectInputStream` и читать поддерживаемые значения из потоков `java.io.ObjectOutputStream`. Для работы библиотеки JVM и JNI не нужны. Макросы derive подходят для стандартной сериализации полей. Если класс использует особый формат данных, реализуйте соответствующие трейты вручную.

## Установка

| Crate | Версия в рабочей области |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.11 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.11 |

```toml
[dependencies]
serde-java = "0.0.11"

# необязательно: готовые типы JDK (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.11"
```

Нужен набор инструментов Rust с поддержкой редакции 2024. Макросы `JavaSerialize` и `JavaDeserialize` доступны через возможность `derive`, включённую по умолчанию. Для ручной реализации трейтов можно задать `default-features = false`.

## Быстрый старт

Возьмём следующий класс Java.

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

Опишем этот класс в Rust, запишем экземпляр и прочитаем его обратно. Для адаптера `ArrayList` нужна зависимость `serde-java-ext`.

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

`signature` соответствует объявленному в Java типу поля `List<String>`. Адаптер `ArrayList` записывает `names` как конкретный `java.util.ArrayList`, а при чтении возвращает `Vec<String>`. Адаптер `Boolean` преобразует Rust-тип `bool` в объект `java.lang.Boolean` и обратно. В Java файл `demo.ser` можно прочитать через `ObjectInputStream`. См. [Адаптеры для полей](#адаптеры-для-полей).

Оба атрибута структуры обязательны. JVM на стороне чтения ищет класс по имени. Алгоритм Java вычисляет UID по сигнатурам методов и конструкторов, поэтому `serial_version_uid` нужно взять из Java-класса или [вычислить для него](#вычисление-serialversionuid).

При раскрытии макросов используется [порядок полей Java](#порядок-полей-java).

## Трейты, которые реализуют макросы

- `JavaObject::class()` задаёт имя Java-класса, `serialVersionUID` и упорядоченный список полей. Клонирование закэшированного `Class` обходится дёшево.
- `JavaSerializable::write_fields()` записывает значения в порядке дескриптора. По умолчанию `write_object()` вызывает `default_write_object()`. Для класса с собственным Java-методом `writeObject` переопределите `write_object()` и установите `ClassFlags::WRITE_METHOD`.
- `JavaWriteable::write_to()` записывает значение в существующий поток. Общая реализация для объектов записывает служебные данные объекта и дескрипторы классов. `JavaWriteableExt` предоставляет `to_bytes()` и `to_file()`.

Ниже тот же `Demo` реализован вручную. Дескриптор кэшируется через `once_cell`.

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

Вложенный объект можно записать вызовом `self.address.write_to(w)?`. Новый объект записывается с маркером `TC_OBJECT`. Чтобы записать null-ссылку через `w.write(())?`, импортируйте трейт `Writer`.

Для записи в произвольный `io::Write` создайте `ObjectWriter`.

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // записывает заголовок потока
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn` передаёт в `write_to` ожидаемый `ObjectWriter<&mut dyn io::Write>` с тем же приёмником. Состояние выделения идентификаторов и таблицы обратных ссылок на строки и классы сохраняются.

`Extends::extends` объединяет значение подкласса с его сериализуемым суперклассом. Ручная реализация `write_fields()` должна соблюдать порядок, заданный в `class()`.

## Чтение потоков Java

Для среза байтов с заголовком потока вызовите `T::from_bytes(&bytes)` из `JavaReadableExt`. Для чтения из уже открытого потока используйте `JavaReadable::read_from`.

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize` реализует `JavaFieldsDeserializable` и `JavaDeserializable`. Дескриптор `JavaObject` предоставляет `JavaSerialize` или ручная реализация. Поддерживаются собственные скалярные значения, строки, вложенные объекты, поддерживаемые массивы и допускающие null строки, объекты и массивы. Переименованные поля читаются в порядке Java, а пропущенные инициализируются через `Default::default()`.

Поля с `with` читает указанный адаптер. См. [Адаптеры для полей](#адаптеры-для-полей).

В ручных реализациях используйте `Reader::read` и `ArrayReader::read_all` для типизированного чтения. Для данных, специфичных для класса, переопределите `JavaDeserializable::read_object`, как это сделано в списках JDK, владеющих данными. См. [Ограничения](#ограничения).

## Атрибуты derive и поддерживаемые типы

Оба макроса требуют `#[java(class = "...", serial_version_uid = ...)]`. У полей доступны следующие атрибуты.

- `#[java(rename = "...")]` меняет имя поля в Java и его позицию при сортировке.
- `#[java(skip)]` исключает поле из дескриптора и потока. При чтении используется `Default`.
- `#[java(signature = "...")]` задаёт дескриптор объявленного типа объекта или массива.
- `#[java(with = "path::to::Adapter")]` указывает тип адаптера по умолчанию. Для записи используется `CustomWriter`, для чтения — `CustomReader`. Укажите также `signature`. Поле сортируется вместе с объектами и массивами.

Оба макроса работают со структурами с именованными полями. `JavaSerialize` также допускает параметры времени жизни для заимствованных строк и поддерживаемых срезов. `JavaDeserialize` требует полей, владеющих данными, и структуры без обобщённых параметров. См. [Соответствие типов](#соответствие-типов).

## Порядок полей Java

`ObjectStreamClass` размещает **сначала примитивные поля, затем объекты и массивы**. Внутри каждой группы поля отсортированы по имени. Соблюдайте этот порядок при ручном построении `Class`.

`#[derive(JavaSerialize)]` сортирует поля при раскрытии макроса. Сгенерированные `class()` и `write_fields()` используют один и тот же порядок, а поля Rust можно объявлять в любом порядке.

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

Для этого класса порядок примитивных полей — `age`, `id`. Для объектов и массивов порядок — `addresses`, `ext1`, `ext2`, `name`.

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

`write_fields()` и `read_fields()` соблюдают этот порядок. При использовании derive можно сохранить порядок объявления Java. Макрос также сам определит дескриптор массива `[Lcom/example/Address;`.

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

В `examples/` есть ручной вариант и вариант с derive, а соответствующие классы Java находятся в [`examples/java/`](examples/java/). Оба примера сравнивают вывод с данными JVM.

```sh
cargo run --example example         # ручные реализации
cargo run --example example_derive  # тот же поток с derive
```

## Вычисление serialVersionUID

Укажите в `serial_version_uid` значение из Java-класса. Для автоматически вычисляемого UID выполните `serialver -classpath path/to/classes com.example.Demo` для той сборки Java, с которой нужно взаимодействовать. Алгоритм описан в [спецификации сериализации Java][suid-spec]. Внутренняя реализация находится в [`src/suid.rs`](src/suid.rs).

## Соответствие типов

Таблица относится к полям без адаптера `with`. Низкоуровневый API использует `Writer::write` для скалярных значений и строк, а `ArrayWriter::write_all` для поддерживаемых срезов.

| Тип поля Rust | Тип поля Java | Дескриптор |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str` (только запись) | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` с соответствующим трейтом чтения или записи | Объект | Из `T::class()` |
| `Arc<T>`, `Rc<T>` для поддерживаемого объектного типа | Общий объект | Из `T::class()` |
| `Vec<T>` для поддерживаемого объектного типа | Массив объектов | Из класса элемента |
| `Option<T>` для поддерживаемой строки, массива или объекта | Ссылка, допускающая null | Как у `T` |

`JavaSerialize` принимает заимствованные аналоги срезов скалярных значений и строк. Java интерпретирует биты целых чисел как знаковые примитивы. Rust-значение `char` должно помещаться в одну кодовую единицу UTF-16. Ручной вызов `ArrayWriter::write_all` поддерживает `&[char]`.

Макросы не поддерживают 128-битные целые, `Vec<char>`, допускающие null примитивы, массивы массивов, массивы элементов `Option` и вложенные `Option`. Строки используют модифицированный UTF-8 Java.

### Готовые типы JDK

Импортируйте типы из `serde_java_ext::java::lang` или `serde_java_ext::java::util`.

| Тип Java | Тип Rust | Поддержка |
| --- | --- | --- |
| `Boolean`, `Character` | `java::lang::{Boolean, Character}` | Чтение и запись |
| `Byte`, `Short`, `Integer`, `Long`, `Float`, `Double` | Соответствующие типы из `java::lang` | Чтение и запись с суперклассом `Number` |
| `java.util.Date` | `java::util::Date` | Чтение и запись |
| `java.util.ArrayList`, `java.util.LinkedList` | `ArrayList`, `LinkedList`, `ArrayListOwned`, `LinkedListOwned` | Заимствующие версии записываются, владеющие версии читаются и записываются |
| `java.util.HashMap` | `HashMap`, `HashMapOwned` из `java::util` | Запись для заимствующих и владеющих версий |
| `Throwable`, `StackTraceElement`, `Exception`, `RuntimeException`, `Error` | Соответствующие типы из `java::lang` | Запись. См. [Throwable](#throwable). |

### Объектные оболочки примитивов

Создавайте значения через `From` и читайте их обратно через `JavaReadableExt`.

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

Шесть числовых классов наследуют `java.lang.Number`. При записи добавляется дескриптор суперкласса.

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, 1 поле
49 0005 76616c7565                             // поле value типа int
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // TC_CLASSDESC суперкласса, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // UID, без полей и без суперкласса
01020304                                       // значение поля
```

### Коллекции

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

`ArrayList` и `LinkedList` заимствуют срезы или векторы. Владеющие варианты содержат `Vec<T>` и подходят для `JavaDeserialize`, если поле имеет подходящий дескриптор конкретного Java-типа. `HashMap` заимствует Rust-таблицу, а `HashMapOwned` владеет ею. Все три коллекции Java используют особую сериализацию.

### Адаптеры для полей

`with` позволяет читать и записывать коллекцию JDK из поля с обычным типом Rust, например `Vec<String>`.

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

`signature` соответствует объявлению Java `List<String>`. Ненулевые значения записываются с конкретным дескриптором `java.util.ArrayList`. Адаптер записывает заимствованную оболочку и читает через `ArrayListOwned`, возвращая `Vec<String>`. Если фактический тип — `java.util.LinkedList`, используйте адаптер `LinkedList`.

Для типа, указанного в `with`, реализуйте `serde_java::CustomWriter` для записи и `serde_java::CustomReader` для чтения. Задайте `Target` каждого трейта как тип поля Rust или как `T` для поля `Option<T>`. `JavaSerialize` передаёт заимствованное значение в `serialize_with`, а `JavaDeserialize` получает значение из `deserialize_from`. Оба метода работают с текущим потоком. Для необязательных полей макросы обрабатывают Java `null` и вызывают адаптер только при наличии значения.

Сигнатуры методов приведены в [трейтах адаптеров](src/custom.rs).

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

`Throwable` записывает сообщение, причину и стек вызовов. Для подавленных исключений записывается пустой список. `set_cause(Some(Cause::This))` кодирует неуказанную причину как Java-ссылку на себя, а `set_cause(Some(Cause::Other(cause)))` задаёт явную причину. Построители `Exception`, `RuntimeException` и `Error` возвращают `Arc` и по умолчанию задают ссылку на себя. Метод `build_with_cause(&cause)` принимает другое исключение.

### Идентичность объектов

Для обычного объекта при каждой записи выделяется новый идентификатор. Клонируйте `Arc<T>` или `Rc<T>`, чтобы несколько полей указывали на один объект. При повторной записи создаётся обратная ссылка Java. Для повторяющихся строк и дескрипторов классов идентификаторы также используются повторно.

В примере оба поля указывают на одного игрока. Для `Rc<T>` схема такая же.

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

Чтение объекта по значению требует `Clone + 'static`. Читатель кэширует копию каждого декодированного объекта и клонирует её при чтении обратной ссылки с тем же Rust-типом. Оболочки `Arc<T>` и `Rc<T>` реализуют `Clone` без требования `Clone` к `T`. Для чтения общего корневого объекта используйте `Arc::<T>::from_bytes(&bytes)` или `Rc::<T>::from_bytes(&bytes)`, а для проверки идентичности — `Arc::ptr_eq` или `Rc::ptr_eq`. Идентификатор, прочитанный как `T`, снова читается как `T`, а прочитанный как `Arc<T>` — как `Arc<T>`.

Обратная ссылка на объект, который ещё декодируется, возвращает `InvalidData`. Это относится к ссылкам на себя и циклам между объектами. Создавайте и используйте `ObjectReader` в одном потоке выполнения. В кэше могут храниться `Rc`, поэтому читатель не реализует `Send` и `Sync`.

### Добавление типа

Добавляйте реализации JDK в `ext/`. Как в [ручной реализации трейтов](#трейты-которые-реализуют-макросы), сохраните имя Java-класса, `serialVersionUID` и отсортированные поля в `static Lazy<Class>`. Реализуйте `JavaObject` и `JavaSerializable`, а для читаемых типов — трейты десериализации. Сравните вывод с байтами, записанными настоящим `ObjectOutputStream`.

```sh
cargo test -p serde-java-ext
```

## Ограничения

- Для чтения нужен совпадающий дескриптор класса. Полиморфные поля и эволюция схемы Java не поддерживаются.
- Макросы derive обрабатывают стандартную сериализацию полей. Цепочки суперклассов и пользовательские `writeObject` или `readObject` требуют ручной реализации.

## Разработка

```sh
cargo build
cargo test --workspace                 # тесты ядра, derive и расширений
cargo test --lib test_serialize_nested # один тест
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # интеграционные тесты макросов
bash derive/verify-compile-errors.sh   # проверка ошибок компиляции макросов
cargo test -p serde-java-ext           # тесты готовых типов JDK
```

Процедурные макросы находятся в `derive/`. Оба разбирают атрибуты в `attr.rs` и определяют типы полей в `ty.rs`. `expand.rs` генерирует код сериализации, а `deserialize.rs` — код десериализации.

Тесты сравнивают вывод с данными настоящего `ObjectOutputStream`. Для тестов, генерирующих данные JVM, нужны JBang и JDK. При изменении формата потока заново создавайте эталонные данные с помощью JVM.

## Лицензия

Apache-2.0. См. [LICENSE](LICENSE).

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
