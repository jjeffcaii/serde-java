![logo.png](./logo.png)

# serde-java

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Français](README.fr.md) · Deutsch

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

serde-java implementiert das [Java Object Serialization Stream Protocol][spec] in Rust. Dieses Byteformat wird von `java.io.ObjectOutputStream` geschrieben. Der Datenstrom beginnt mit `AC ED 00 05`.

Rust-Programme können Datenströme für `java.io.ObjectInputStream` schreiben und unterstützte Werte aus Datenströmen von `java.io.ObjectOutputStream` lesen. Zur Laufzeit sind weder JVM noch JNI erforderlich. Die Derive-Makros eignen sich für Klassen mit Standardserialisierung der Felder. Für Klassen mit einem eigenen Datenformat lassen sich die Traits direkt implementieren.

## Installation

| Crate | Workspace-Version |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.12 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.12 |

```toml
[dependencies]
serde-java = "0.0.12"

# optional: vorgefertigte JDK-Typen (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.12"
```

Die Rust-Toolchain muss die Edition 2024 unterstützen. `JavaSerialize` und `JavaDeserialize` gehören zum standardmäßig aktiven Feature `derive`. Für manuelle Trait-Implementierungen kann man `default-features = false` setzen.

## Schnellstart

Als Beispiel dient diese Java-Klasse.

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

Beschreibe die Klasse in Rust, schreibe eine Instanz und lies sie wieder ein. Der Adapter für `ArrayList` stammt aus `serde-java-ext`.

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

`signature` entspricht dem deklarierten Java-Feldtyp `List<String>`. Der Adapter `ArrayList` schreibt `names` als konkreten Typ `java.util.ArrayList` und liest den Wert als `Vec<String>` zurück. Der Adapter `Boolean` wandelt zwischen Rusts `bool` und dem Java-Objekttyp `java.lang.Boolean` um. Java kann `demo.ser` mit `ObjectInputStream` lesen. Siehe [Feldadapter](#feldadapter).

Beide Attribute der Struktur sind erforderlich. Die empfangende JVM ordnet die Klasse anhand ihres Namens zu. Der Java-Algorithmus berechnet die Standard-UID aus den Signaturen von Methoden und Konstruktoren. Übernimm `serial_version_uid` aus der Java-Klasse oder [berechne den Wert](#serialversionuid-berechnen).

Die Makros wenden bei der Expansion die [Feldreihenfolge in Java](#feldreihenfolge-in-java) an.

## Traits hinter den Makros

- `JavaObject::class()` beschreibt den Java-Klassennamen, die `serialVersionUID` und die geordnete Feldliste. Ein zwischengespeicherter `Class`-Wert lässt sich mit geringem Aufwand klonen.
- `JavaSerializable::write_fields()` schreibt die Werte in der Reihenfolge des Deskriptors. Standardmäßig ruft `write_object()` die Methode `default_write_object()` auf. Wenn die Java-Klasse ein eigenes `writeObject` verwendet, überschreibe `write_object()` und setze `ClassFlags::WRITE_METHOD`.
- `JavaWriteable::write_to()` schreibt einen Wert in einen bestehenden Datenstrom. Die allgemeine Objektimplementierung schreibt die Objektstruktur und die Klassendeskriptoren. `JavaWriteableExt` stellt `to_bytes()` und `to_file()` bereit.

Hier ist dieselbe Klasse `Demo` manuell implementiert. `once_cell` hält den Deskriptor im Cache.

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

Ein verschachteltes Objekt lässt sich mit `self.address.write_to(w)?` schreiben. Ein neues Objekt beginnt mit `TC_OBJECT`. Ist der Trait `Writer` im Gültigkeitsbereich, schreibt `w.write(())?` eine Nullreferenz.

Für ein beliebiges `io::Write`-Ziel erstelle einen `ObjectWriter`.

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // schreibt den Datenstromkopf
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn` reicht den von `write_to` erwarteten `ObjectWriter<&mut dyn io::Write>` mit demselben Schreibziel weiter. Der Zustand der Handle-Vergabe sowie die Tabellen für Rückverweise auf Zeichenketten und Klassen bleiben erhalten.

Mit `Extends::extends` kannst du einen Unterklassenwert mit seiner serialisierbaren Oberklasse verbinden. Halte bei einer manuellen Implementierung von `write_fields()` die in `class()` festgelegte Reihenfolge ein.

## Java-Datenströme lesen

Für einen Byte-Slice mit Datenstromkopf verwende `T::from_bytes(&bytes)` aus `JavaReadableExt`. Für einen bereits geöffneten Datenstrom verwende `JavaReadable::read_from`.

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize` implementiert `JavaFieldsDeserializable` und `JavaDeserializable`. Der `JavaObject`-Deskriptor stammt von `JavaSerialize` oder aus einer manuellen Implementierung. Das Makro liest eigene Skalarwerte, Zeichenketten, verschachtelte Objekte und unterstützte Arrays. Zeichenketten, Objekte und Arrays dürfen auch null sein. Umbenannte Felder werden in Java-Reihenfolge gelesen. Übersprungene Felder erhalten `Default::default()`.

Ein Feld mit `with` wird über den angegebenen Adapter gelesen. Siehe [Feldadapter](#feldadapter).

Für typisiertes Lesen in manuellen Implementierungen verwende `Reader::read` oder `ArrayReader::read_all`. Überschreibe `JavaDeserializable::read_object` für klassenspezifische Daten, wie es die JDK-Listenvarianten tun, denen ihre Elemente gehören. Siehe [Einschränkungen](#einschränkungen).

## Derive-Attribute und unterstützte Typen

Beide Makros benötigen `#[java(class = "...", serial_version_uid = ...)]`. Felder können folgende Attribute tragen.

- `#[java(rename = "...")]` ändert den Namen des Feldes in Java und seine Sortierposition.
- `#[java(skip)]` lässt das Feld im Deskriptor und Datenstrom aus. Beim Lesen initialisiert `Default` das Feld.
- `#[java(signature = "...")]` gibt den Deskriptor des deklarierten Objekt- oder Arraytyps an.
- `#[java(with = "path::to::Adapter")]` gibt den Standardadaptertyp an. Verwende `CustomWriter` zum Schreiben und `CustomReader` zum Lesen. Gib zusätzlich `signature` an. Solche Felder werden mit Objekt- und Arrayfeldern sortiert.

Beide Makros unterstützen Strukturen mit benannten Feldern. `JavaSerialize` erlaubt auch Lebenszeitparameter für geliehene Zeichenketten und unterstützte Array-Slices. Für `JavaDeserialize` muss die Struktur ihre Feldwerte besitzen und darf keine generischen Parameter haben. Siehe [Typzuordnung](#typzuordnung).

## Feldreihenfolge in Java

`ObjectStreamClass` ordnet **primitive Felder zuerst und Objekt- und Arrayfelder danach** an. Innerhalb jeder Gruppe wird nach Feldnamen sortiert. Halte diese Reihenfolge beim manuellen Erstellen von `Class` ein.

`#[derive(JavaSerialize)]` sortiert die Felder während der Expansion. Das generierte `class()` und `write_fields()` verwenden dieselbe sortierte Liste. Die Rust-Felder können in beliebiger Reihenfolge deklariert werden.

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

Für diese Klasse kommen die primitiven Felder `age` und `id` zuerst, gefolgt von `addresses`, `ext1`, `ext2` und `name`.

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

`write_fields()` und `read_fields()` verwenden diese Reihenfolge. Mit dem Derive-Makro kann die Deklarationsreihenfolge aus Java übernommen werden. Der Arraydeskriptor `[Lcom/example/Address;` wird automatisch bestimmt.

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

Unter `examples/` finden sich die manuelle und die abgeleitete Variante. Die zugehörigen Java-Klassen stehen in [`examples/java/`](examples/java/). Beide Beispiele prüfen ihre Ausgabe anhand von JVM-Testdaten.

```sh
cargo run --example example         # manuelle Implementierungen
cargo run --example example_derive  # derselbe Datenstrom per Derive
```

## serialVersionUID berechnen

Verwende für `serial_version_uid` den in der Java-Klasse deklarierten Wert. Falls Java die UID berechnet, führe `serialver -classpath path/to/classes com.example.Demo` für die Java-Klassen aus, mit denen dein Code zusammenarbeitet. Die Berechnung steht in der [Java-Serialisierungsspezifikation][suid-spec]. Die interne Implementierung befindet sich in [`src/suid.rs`](src/suid.rs).

## Typzuordnung

Die Zuordnung gilt für Felder ohne `with`-Adapter. Im Low-Level-API schreibt `Writer::write` Skalare und Zeichenketten. `ArrayWriter::write_all` schreibt unterstützte Slices.

| Rust-Feldtyp | Java-Feldtyp | Deskriptor |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str` (nur Schreiben) | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` mit passendem Lese- oder Schreib-Trait | Objekt | Aus `T::class()` |
| `Arc<T>`, `Rc<T>` für einen unterstützten Objekttyp | Gemeinsam genutztes Objekt | Aus `T::class()` |
| `Vec<T>` für einen unterstützten Objekttyp | Objektarray | Aus der Elementklasse |
| `Option<T>` für eine unterstützte Zeichenkette, ein Array oder ein Objekt | Nullfähige Referenz | Wie bei `T` |

`JavaSerialize` akzeptiert für Arrays aus Skalaren und Zeichenketten auch die entsprechenden geliehenen Slices. Java interpretiert die Bits von Ganzzahlen als vorzeichenbehaftete primitive Werte. Ein Rust-`char` muss in eine UTF-16-Codeeinheit passen. Bei manueller Implementierung akzeptiert `ArrayWriter::write_all` auch `&[char]`.

Die Makros unterstützen keine 128-Bit-Ganzzahlen, `Vec<char>`, nullfähigen primitiven Felder, Arrays von Arrays, Arrays mit `Option`-Elementen oder verschachtelten `Option`-Typen. Zeichenketten werden in Javas modifiziertem UTF-8 codiert.

### Vorgefertigte JDK-Typen

Importiere die JDK-Typen aus `serde_java_ext::java::lang` oder `serde_java_ext::java::util`.

| Java-Typ | Rust-Typ | Unterstützung |
| --- | --- | --- |
| `Boolean`, `Character` | `java::lang::{Boolean, Character}` | Lesen und Schreiben |
| `Byte`, `Short`, `Integer`, `Long`, `Float`, `Double` | Entsprechende Typen in `java::lang` | Lesen und Schreiben mit der Oberklasse `Number` |
| `java.util.Date` | `java::util::Date` | Lesen und Schreiben |
| `java.util.ArrayList`, `java.util.LinkedList` | `ArrayList`, `LinkedList`, `ArrayListOwned`, `LinkedListOwned` | Geliehene Wrapper schreiben. Besitzende Varianten lesen und schreiben. |
| `java.util.HashMap` | `HashMap`, `HashMapOwned` in `java::util` | Schreiben geliehener oder besitzender Maps |
| `Throwable`, `StackTraceElement`, `Exception`, `RuntimeException`, `Error` | Entsprechende Typen in `java::lang` | Schreiben. Siehe [Throwable](#throwable). |

### Wrapper für primitive Typen

Erzeuge Wrapper-Werte mit `From` und lies sie mit `JavaReadableExt` zurück.

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

Die sechs numerischen Wrapper erben von `java.lang.Number`. Der Datenstrom enthält automatisch den Deskriptor der Oberklasse.

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, 1 Feld
49 0005 76616c7565                             // int-Feld value
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // TC_CLASSDESC der Oberklasse, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // UID, keine Felder oder Oberklasse
01020304                                       // Feldwert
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

`ArrayList` und `LinkedList` leihen Slices oder Vektoren aus. Ihre besitzenden Varianten enthalten einen `Vec<T>` und lassen sich bei passendem konkretem Java-Deskriptor mit `JavaDeserialize` verwenden. `HashMap` leiht eine Rust-`HashMap` aus, während `HashMapOwned` sie übernimmt. Alle drei Java-Collections nutzen eine eigene Serialisierung.

### Feldadapter

Mit `with` lässt sich ein Rust-Feldtyp wie `Vec<String>` beibehalten, während eine JDK-Collection geschrieben und gelesen wird.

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

`signature` entspricht der Java-Felddeklaration `List<String>`. Werte, die nicht null sind, tragen im Datenstrom den konkreten Deskriptor `java.util.ArrayList`. Der Adapter schreibt einen geliehenen Wrapper und liest über `ArrayListOwned` wieder einen `Vec<String>` ein. Ist der konkrete Typ `java.util.LinkedList`, verwende den Adapter `LinkedList`.

Implementiere für den in `with` angegebenen Typ `serde_java::CustomWriter` zum Schreiben und `serde_java::CustomReader` zum Lesen. Setze den jeweiligen `Target` auf den Rust-Feldtyp, bei `Option<T>` auf `T`. `JavaSerialize` übergibt einen geliehenen Wert an `serialize_with`, und `JavaDeserialize` erhält den Wert von `deserialize_from`. Beide Methoden arbeiten am aktuellen Datenstrom. Für optionale Felder verarbeiten die Makros Java-`null` und rufen den Adapter nur bei vorhandenen Werten auf.

Die Methodensignaturen stehen in den [Adapter-Traits](src/custom.rs).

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

`Throwable` schreibt Meldung, Ursache und Stacktrace. Für unterdrückte Ausnahmen schreibt es eine leere Liste. `set_cause(Some(Cause::This))` codiert eine nicht angegebene Ursache als Java-Selbstreferenz. `set_cause(Some(Cause::Other(cause)))` setzt eine explizite Ursache. Die Builder für `Exception`, `RuntimeException` und `Error` geben einen `Arc` zurück und setzen standardmäßig die Selbstreferenz. Mit `build_with_cause(&cause)` lässt sich eine andere Ausnahme angeben.

### Objektidentität

Gewöhnliche Objekte erhalten bei jedem Schreiben ein neues Handle. Klone einen `Arc<T>` oder `Rc<T>`, damit mehrere Felder auf dieselbe Allokation zeigen. Beim erneuten Schreiben erzeugt der Writer einen Java-Rückverweis. Auch Handles für wiederholte Zeichenketten und Klassendeskriptoren werden wiederverwendet.

In diesem Beispiel teilen sich beide Felder denselben Spieler. Das gleiche Muster funktioniert mit `Rc<T>`.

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

Das Lesen eines Objekts als Wert erfordert `Clone + 'static`. Der Reader speichert einen Klon jedes decodierten Objekts und klont den Cache-Wert, wenn ein Rückverweis als derselbe Rust-Typ gelesen wird. `Arc<T>` und `Rc<T>` implementieren `Clone`, auch wenn `T` es nicht implementiert. Ein gemeinsam genutztes Wurzelobjekt lässt sich mit `Arc::<T>::from_bytes(&bytes)` oder `Rc::<T>::from_bytes(&bytes)` lesen. `Arc::ptr_eq` und `Rc::ptr_eq` prüfen die Identität. Ein als `T` decodiertes Handle muss als `T` gelesen werden, und ein als `Arc<T>` decodiertes Handle als `Arc<T>`.

Rückverweise auf Objekte, die noch decodiert werden, führen zu `InvalidData`. Das betrifft Selbstreferenzen und Zyklen zwischen Objekten. Erstelle und verwende jeden `ObjectReader` im selben Thread. Sein Handle-Cache kann `Rc`-Werte enthalten. Der Reader implementiert daher weder `Send` noch `Sync`.

### Einen Typ hinzufügen

Neue JDK-Implementierungen gehören nach `ext/`. Lege wie bei der [manuellen Trait-Implementierung](#traits-hinter-den-makros) den tatsächlichen Klassennamen, die `serialVersionUID` und die sortierten Felder in einem `static Lazy<Class>` ab. Implementiere `JavaObject`, `JavaSerializable` und für lesbare Typen auch die Deserialisierungs-Traits. Vergleiche die Ausgabe mit Bytes aus einem echten `ObjectOutputStream`.

```sh
cargo test -p serde-java-ext
```

## Einschränkungen

- Zum Lesen eines Objekts muss der Klassendeskriptor übereinstimmen. Polymorphe Felder und Änderungen am Java-Schema werden nicht unterstützt.
- Die Derive-Makros decken die Standardserialisierung der Felder ab. Oberklassenketten und eigene `writeObject`- oder `readObject`-Methoden benötigen manuelle Implementierungen.

## Entwicklung

```sh
cargo build
cargo test --workspace                 # Tests für Kern, Derive und Erweiterungen
cargo test --lib test_serialize_nested # ein einzelner Test
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # Integrationstests für Derive
bash derive/verify-compile-errors.sh   # Tests für Derive-Kompilierfehler
cargo test -p serde-java-ext           # Tests der vorgefertigten JDK-Typen
```

Die prozeduralen Makros befinden sich in `derive/`. Beide lesen die Attribute in `attr.rs` und bestimmen die Feldtypen in `ty.rs`. `expand.rs` erzeugt den Serialisierungscode, `deserialize.rs` den Deserialisierungscode.

Die Tests vergleichen die Ausgabe mit Referenzdaten aus einem echten `ObjectOutputStream`. Tests, die JVM-Referenzdaten erzeugen, benötigen JBang und ein JDK. Erzeuge bei Änderungen am Datenstromformat die Referenzdaten mit einer JVM neu.

## Lizenz

Apache-2.0. Siehe [LICENSE](LICENSE).

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
