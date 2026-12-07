![logo.png](./logo.png)

# serde-java

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · Français · [Deutsch](README.de.md)

![GitHub Actions Workflow Status](https://img.shields.io/github/actions/workflow/status/jjeffcaii/serde-java/rust.yml)
[![Codecov](https://img.shields.io/codecov/c/github/jjeffcaii/serde-java)](https://app.codecov.io/gh/jjeffcaii/serde-java)
[![Crates.io Version](https://img.shields.io/crates/v/serde-java)](https://crates.io/crates/serde-java)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/serde-java)](https://crates.io/crates/serde-java)
![GitHub Tag](https://img.shields.io/github/v/tag/jjeffcaii/serde-java)
![GitHub License](https://img.shields.io/github/license/jjeffcaii/serde-java)

serde-java est une implémentation en Rust du [protocole de flux de sérialisation des objets Java][spec]. Ce format est celui que produit `java.io.ObjectOutputStream`. Le flux commence par `AC ED 00 05`.

Un programme Rust peut écrire des flux lisibles par `java.io.ObjectInputStream` et lire les valeurs prises en charge dans les flux de `java.io.ObjectOutputStream`. La bibliothèque fonctionne sans JVM ni JNI. Utilisez les macros de dérivation pour la sérialisation standard des champs. Pour les classes dont le flux suit un format personnalisé, implémentez directement les traits.

## Installation

| Crate | Version dans le workspace |
| --- | --- |
| [`serde-java`](https://crates.io/crates/serde-java) | 0.0.12 |
| [`serde-java-ext`](https://crates.io/crates/serde-java-ext) | 0.0.12 |

```toml
[dependencies]
serde-java = "0.0.12"

# facultatif : types JDK prédéfinis (java.lang.Integer, java.util.ArrayList, …)
serde-java-ext = "0.0.12"
```

La chaîne d’outils doit prendre en charge l’édition 2024 de Rust. `JavaSerialize` et `JavaDeserialize` sont disponibles via la fonctionnalité `derive`, activée par défaut. Pour implémenter les traits à la main, vous pouvez spécifier `default-features = false`.

## Démarrage rapide

Prenons la classe Java suivante.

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

Décrivez la classe en Rust, puis écrivez et relisez une instance. Cet exemple utilise `serde-java-ext` pour l’adaptateur `ArrayList`.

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

`signature` correspond au type déclaré du champ Java, `List<String>`. L’adaptateur `ArrayList` écrit `names` sous forme de `java.util.ArrayList` et le relit dans un `Vec<String>`. L’adaptateur `Boolean` convertit entre le `bool` Rust et le type objet `java.lang.Boolean`. Java peut lire `demo.ser` avec `ObjectInputStream`. Voir [Adaptateurs de champs](#adaptateurs-de-champs).

Les deux attributs de la structure sont obligatoires. La JVM destinataire recherche la classe par son nom. L’algorithme Java hache les signatures des méthodes et des constructeurs pour obtenir l’UID par défaut. Reprenez `serial_version_uid` dans la classe Java ou [calculez-le](#calcul-de-serialversionuid).

Les macros appliquent [l’ordre des champs Java](#ordre-des-champs-java) lors de leur expansion.

## Traits utilisés par les macros

- `JavaObject::class()` décrit le nom de classe Java, le `serialVersionUID` et la liste ordonnée des champs. Un `Class` mis en cache se clone à faible coût.
- `JavaSerializable::write_fields()` écrit les valeurs dans l’ordre du descripteur. Par défaut, `write_object()` appelle `default_write_object()`. Pour une classe qui personnalise `writeObject` en Java, redéfinissez `write_object()` et activez `ClassFlags::WRITE_METHOD`.
- `JavaWriteable::write_to()` écrit une valeur dans un flux existant. L’implémentation générique pour les objets écrit leur encadrement et les descripteurs de classe. `JavaWriteableExt` fournit `to_bytes()` et `to_file()`.

Voici le même `Demo` implémenté à la main, avec `once_cell` pour mettre le descripteur en cache.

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

Pour un objet imbriqué, appelez `self.address.write_to(w)?`. Un nouvel objet commence par `TC_OBJECT`. Avec le trait `Writer` en portée, `w.write(())?` écrit une référence nulle.

Pour écrire dans une destination `io::Write` quelconque, créez un `ObjectWriter`.

```rust
let mut w = ObjectWriter::new(&mut sink)?;  // écrit l’en-tête du flux
w.with_dyn(|w| demo.write_to(w))?;
```

`with_dyn` fournit à `write_to` le `ObjectWriter<&mut dyn io::Write>` attendu, avec la même destination. Il conserve l’état d’attribution des identifiants et les tables de références arrière des chaînes et des classes.

Utilisez `Extends::extends` pour associer une valeur de sous-classe à sa superclasse sérialisable. Respectez l’ordre de `class()` dans les implémentations manuelles de `write_fields()`.

## Lecture des flux Java

Pour une tranche d’octets contenant l’en-tête, appelez `T::from_bytes(&bytes)` avec `JavaReadableExt`. Pour un flux déjà ouvert, utilisez `JavaReadable::read_from`.

```rust
use serde_java::{JavaReadable, ObjectReader};

let mut reader = ObjectReader::new(std::fs::File::open("demo.ser")?)?;
let demo = Demo::read_from(&mut reader)?;
```

`JavaDeserialize` implémente `JavaFieldsDeserializable` et `JavaDeserializable`. Le descripteur `JavaObject` provient de `JavaSerialize` ou d’une implémentation manuelle. La macro lit des scalaires, chaînes, objets imbriqués et tableaux pris en charge dont la structure possède les valeurs. Les chaînes, objets et tableaux peuvent être nullables. Les champs renommés suivent l’ordre Java et les champs ignorés sont initialisés avec `Default::default()`.

Un champ marqué par `with` est lu via l’adaptateur indiqué. Voir [Adaptateurs de champs](#adaptateurs-de-champs).

Dans une implémentation manuelle, utilisez `Reader::read` ou `ArrayReader::read_all` selon le type. Redéfinissez `JavaDeserializable::read_object` pour les données propres à la classe, comme dans les variantes de listes JDK qui possèdent leurs éléments. Voir [Limites](#limites).

## Attributs de dérivation et types pris en charge

Les deux macros exigent `#[java(class = "...", serial_version_uid = ...)]`. Les champs acceptent les attributs suivants.

- `#[java(rename = "...")]` modifie le nom du champ en Java et sa position dans le tri.
- `#[java(skip)]` omet le champ du descripteur et du flux. À la lecture, il reçoit la valeur produite par `Default`.
- `#[java(signature = "...")]` indique le descripteur Java déclaré pour un champ objet ou tableau.
- `#[java(with = "path::to::Adapter")]` désigne le type d’adaptateur par défaut. Utilisez `CustomWriter` pour l’écriture et `CustomReader` pour la lecture. Indiquez aussi `signature`. Les champs adaptés sont triés avec les objets et tableaux.

Les deux macros acceptent les structures à champs nommés. `JavaSerialize` accepte aussi les paramètres de durée de vie pour les chaînes et tranches empruntées prises en charge. Avec `JavaDeserialize`, la structure doit posséder ses champs et ne peut pas avoir de paramètres génériques. Voir [Correspondance des types](#correspondance-des-types).

## Ordre des champs Java

`ObjectStreamClass` place **les champs primitifs en premier, puis les objets et tableaux**. Chaque groupe est trié par nom de champ. Respectez cet ordre lorsque vous construisez un `Class` à la main.

`#[derive(JavaSerialize)]` effectue ce tri à l’expansion. Les fonctions `class()` et `write_fields()` générées utilisent la même liste triée. L’ordre de déclaration en Rust reste libre.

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

Dans cet exemple, les primitifs sont `age` et `id`. Les objets et tableaux suivent dans l’ordre `addresses`, `ext1`, `ext2`, `name`.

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

`write_fields()` et `read_fields()` suivent cet ordre. Avec la dérivation, on peut garder l’ordre du code Java. Le descripteur de tableau `[Lcom/example/Address;` est calculé automatiquement.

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

`examples/` contient les versions manuelle et dérivée. Les classes Java correspondantes se trouvent dans [`examples/java/`](examples/java/). Les deux exemples vérifient leur sortie avec des données produites par une JVM.

```sh
cargo run --example example         # implémentations manuelles
cargo run --example example_derive  # le même flux par dérivation
```

## Calcul de serialVersionUID

Attribuez à `serial_version_uid` la valeur déclarée dans la classe Java. Si Java calcule l’UID, exécutez `serialver -classpath path/to/classes com.example.Demo` avec les classes Java avec lesquelles votre code doit interagir. La [spécification de sérialisation Java][suid-spec] décrit le calcul. L’implémentation interne se trouve dans [`src/suid.rs`](src/suid.rs).

## Correspondance des types

Ce tableau s’applique aux champs sans adaptateur `with`. Dans l’API bas niveau, utilisez `Writer::write` pour les scalaires et chaînes, et `ArrayWriter::write_all` pour les tranches prises en charge.

| Type du champ Rust | Type du champ Java | Descripteur |
| --- | --- | --- |
| `bool` | `boolean` | `Z` |
| `char` | `char` | `C` |
| `i8`, `u8` | `byte` | `B` |
| `i16`, `u16` | `short` | `S` |
| `i32`, `u32` | `int` | `I` |
| `i64`, `u64`, `isize`, `usize` | `long` | `J` |
| `f32`, `f64` | `float`, `double` | `F`, `D` |
| `String`, `&str` (écriture seule) | `String` | `Ljava/lang/String;` |
| `Vec<bool>` | `boolean[]` | `[Z` |
| `Vec<i8>`, `Vec<u8>` | `byte[]` | `[B` |
| `Vec<i16>`, `Vec<u16>` | `short[]` | `[S` |
| `Vec<i32>`, `Vec<u32>` | `int[]` | `[I` |
| `Vec<i64>`, `Vec<u64>`, `Vec<isize>`, `Vec<usize>` | `long[]` | `[J` |
| `Vec<f32>`, `Vec<f64>` | `float[]`, `double[]` | `[F`, `[D` |
| `Vec<String>` | `String[]` | `[Ljava/lang/String;` |
| `T: JavaObject` avec le trait de lecture ou d’écriture correspondant | Objet | D’après `T::class()` |
| `Arc<T>`, `Rc<T>` pour un type objet pris en charge | Objet partagé | D’après `T::class()` |
| `Vec<T>` pour un type objet pris en charge | Tableau d’objets | D’après la classe des éléments |
| `Option<T>` pour une chaîne, un tableau ou un objet pris en charge | Référence nullable | Identique à `T` |

`JavaSerialize` accepte aussi les tranches empruntées correspondant aux tableaux de scalaires et de chaînes. Java interprète les bits des entiers selon ses types primitifs signés. Un `char` Rust doit tenir dans une unité de code UTF-16. Un appel direct à `ArrayWriter::write_all` prend en charge `&[char]`.

Les macros excluent les entiers sur 128 bits, `Vec<char>`, les primitifs nullables, les tableaux de tableaux, les tableaux d’éléments `Option` et les `Option` imbriqués. Les chaînes utilisent l’UTF-8 modifié de Java.

### Types JDK prédéfinis

Importez les types depuis `serde_java_ext::java::lang` ou `serde_java_ext::java::util`.

| Type Java | Type Rust | Prise en charge |
| --- | --- | --- |
| `Boolean`, `Character` | `java::lang::{Boolean, Character}` | Lecture et écriture |
| `Byte`, `Short`, `Integer`, `Long`, `Float`, `Double` | Types correspondants dans `java::lang` | Lecture et écriture avec la superclasse `Number` |
| `java.util.Date` | `java::util::Date` | Lecture et écriture |
| `java.util.ArrayList`, `java.util.LinkedList` | `ArrayList`, `LinkedList`, `ArrayListOwned`, `LinkedListOwned` | Les variantes empruntées écrivent. Les variantes propriétaires lisent et écrivent. |
| `java.util.HashMap` | `HashMap`, `HashMapOwned` dans `java::util` | Écriture des variantes empruntées ou propriétaires |
| `Throwable`, `StackTraceElement`, `Exception`, `RuntimeException`, `Error` | Types correspondants dans `java::lang` | Écriture. Voir [Throwable](#throwable). |

### Primitifs encapsulés

Construisez les valeurs avec `From` et relisez-les avec `JavaReadableExt`.

```rust
use serde_java::{JavaReadableExt, JavaWriteableExt};
use serde_java_ext::java::lang::{Boolean, Double, Integer};

let bytes = Integer::from(0x01020304).to_bytes()?;
let n: i32 = Integer::from_bytes(&bytes)?.into();
assert_eq!(n, 0x01020304);

Double::from(std::f64::consts::PI).to_file("pi.ser")?;
Boolean::from(true).to_bytes()?;
```

Les six classes numériques héritent de `java.lang.Number`. Le flux contient automatiquement le descripteur de la superclasse.

```
aced0005
73 72 0011 6a6176612e6c616e672e496e7465676572  // TC_OBJECT, TC_CLASSDESC, "java.lang.Integer"
12e2a0a4f7818738 02 0001                       // serialVersionUID, SC_SERIALIZABLE, 1 champ
49 0005 76616c7565                             // champ value de type int
78                                             // TC_ENDBLOCKDATA
72 0010 6a6176612e6c616e672e4e756d626572        // TC_CLASSDESC de la superclasse, "java.lang.Number"
86ac951d0b94e08b 02 0000 78 70                 // UID, aucun champ ni superclasse
01020304                                       // valeur du champ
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

`ArrayList` et `LinkedList` empruntent des tranches ou des vecteurs. Leurs variantes propriétaires contiennent un `Vec<T>` et sont utilisables avec `JavaDeserialize` si le champ porte le descripteur Java concret correspondant. `HashMap` emprunte une table de hachage Rust et `HashMapOwned` en prend possession. Ces trois collections Java utilisent une sérialisation personnalisée.

### Adaptateurs de champs

`with` permet de lire et d’écrire une collection JDK tout en gardant un type de champ Rust tel que `Vec<String>`.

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

`signature` correspond à la déclaration Java `List<String>`. Les valeurs non nulles portent le descripteur concret de `java.util.ArrayList`. L’adaptateur écrit la variante empruntée et lit avec `ArrayListOwned` pour renvoyer un `Vec<String>`. Si la valeur concrète est une `java.util.LinkedList`, utilisez l’adaptateur `LinkedList`.

Pour un adaptateur personnalisé, implémentez `serde_java::CustomWriter` pour l’écriture et `serde_java::CustomReader` pour la lecture sur le type indiqué par `with`. Donnez au `Target` de chaque trait le type du champ Rust, ou `T` pour un champ `Option<T>`. `JavaSerialize` transmet la valeur empruntée à `serialize_with`, tandis que `JavaDeserialize` reçoit la valeur de `deserialize_from`. Les deux méthodes opèrent sur le flux courant. Pour les champs facultatifs, les macros traitent le `null` Java et appellent l’adaptateur si une valeur est présente.

Consultez les [traits d’adaptation](src/custom.rs) pour les signatures.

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

`Throwable` écrit le message, la cause et la trace de pile. Il écrit une liste vide pour les exceptions supprimées. Utilisez `set_cause(Some(Cause::This))` pour représenter une cause non renseignée par une autoréférence Java, ou `set_cause(Some(Cause::Other(cause)))` pour spécifier une cause. Les builders d’`Exception`, `RuntimeException` et `Error` renvoient un `Arc` et configurent l’autoréférence par défaut. `build_with_cause(&cause)` accepte une autre exception.

### Identité des objets

À chaque écriture d’un objet ordinaire, un nouvel identifiant est attribué. Clonez un `Arc<T>` ou un `Rc<T>` pour écrire la même allocation dans plusieurs champs. Les écritures suivantes génèrent une référence arrière Java. Les identifiants des chaînes et des descripteurs de classe répétés sont également réutilisés.

Dans cet exemple, les deux champs partagent le même joueur. Le principe est identique avec `Rc<T>`.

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

La lecture par valeur exige `Clone + 'static`. Le lecteur met en cache un clone de chaque objet décodé et clone cette valeur lorsqu’une référence arrière est lue avec le même type Rust. `Arc<T>` et `Rc<T>` fournissent `Clone` sans l’exiger sur `T`. Pour lire une racine partagée, utilisez `Arc::<T>::from_bytes(&bytes)` ou `Rc::<T>::from_bytes(&bytes)`. Pour vérifier l’identité, utilisez `Arc::ptr_eq` ou `Rc::ptr_eq`. Un identifiant décodé en `T` se relit en `T`, et un identifiant décodé en `Arc<T>` se relit en `Arc<T>`.

Une référence arrière vers un objet en cours de décodage renvoie `InvalidData`. Cela couvre les autoréférences et les cycles entre objets. Créez et utilisez chaque `ObjectReader` dans le même thread. Son cache peut contenir des `Rc`. Le lecteur n’implémente donc ni `Send` ni `Sync`.

### Ajouter un type

Ajoutez les types du JDK dans `ext/`. Comme dans [l’implémentation manuelle des traits](#traits-utilisés-par-les-macros), placez le nom de classe, le `serialVersionUID` et les champs triés dans un `static Lazy<Class>`. Implémentez `JavaObject` et `JavaSerializable`, ainsi que les traits de désérialisation pour les types lisibles. Comparez la sortie aux octets d’un véritable `ObjectOutputStream`.

```sh
cargo test -p serde-java-ext
```

## Limites

- Un objet ne peut être lu que si le descripteur de classe correspond. Les champs polymorphes et les changements de schéma Java ne sont pas pris en charge.
- Les macros couvrent la sérialisation standard des champs. Les chaînes de superclasses et les méthodes personnalisées `writeObject` ou `readObject` nécessitent une implémentation manuelle.

## Développement

```sh
cargo build
cargo test --workspace                 # tests du cœur, des macros et des extensions
cargo test --lib test_serialize_nested # un seul test
RUST_LOG=debug cargo test --lib -- --nocapture

cargo test --test derive               # tests d’intégration des macros
bash derive/verify-compile-errors.sh   # tests d’erreurs de compilation des macros
cargo test -p serde-java-ext           # tests des types JDK prédéfinis
```

Les macros procédurales se trouvent dans `derive/`. Toutes deux utilisent `attr.rs` pour analyser les attributs et `ty.rs` pour résoudre les types des champs. `expand.rs` génère le code de sérialisation et `deserialize.rs` génère celui de désérialisation.

Les tests comparent la sortie à des données obtenues avec un véritable `ObjectOutputStream`. Installez JBang et un JDK pour les tests qui génèrent des données JVM. Lors d’une modification du format du flux, régénérez ces données avec une JVM.

## Licence

Apache-2.0. Voir [LICENSE](LICENSE).

[spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/protocol.html
[suid-spec]: https://docs.oracle.com/javase/8/docs/platform/serialization/spec/class.html#a4100
