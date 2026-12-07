#![cfg(feature = "derive")]

use serde_java::*;
use std::io;

// ---- Reuses the real-ObjectOutputStream fixture from src/proto/mod.rs's tests ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Demo", serial_version_uid = 5151422842377556126)]
struct Demo {
    i: i32,
    message: String,
}

#[test]
fn test_derive_matches_demo_fixture() {
    let demo = Demo {
        i: 42,
        message: "helloWorld".to_string(),
    };

    assert_eq!(
        "aced000573720010636f6d2e6578616d706c652e44656d6f477d87c81fbf509e020002490001694c00076d6573736167657400124c6a6176612f6c616e672f537472696e673b78700000002a74000a68656c6c6f576f726c64",
        hex::encode(demo.to_bytes().unwrap())
    );
}

// ---- Nested objects, again against a known fixture ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Address", serial_version_uid = -4433675896693646393)]
struct Address {
    city: String,
}

#[derive(JavaSerialize)]
#[java(class = "com.example.Order", serial_version_uid = 2772851369020234932)]
struct Order {
    id: i32,
    address: Address,
}

#[test]
fn test_derive_matches_order_fixture() {
    let order = Order {
        id: 7,
        address: Address {
            city: "NY".to_string(),
        },
    };

    assert_eq!(
        "aced000573720011636f6d2e6578616d706c652e4f72646572267b25a101681cb402000249000269644c0007616464726573737400154c636f6d2f6578616d706c652f416464726573733b78700000000773720013636f6d2e6578616d706c652e41646472657373c2786b43385d1bc70200014c0004636974797400124c6a6176612f6c616e672f537472696e673b78707400024e59",
        hex::encode(order.to_bytes().unwrap())
    );
}

// ---- Ordering: declaration order is deliberately shuffled; assert the order in class() ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Shuffled", serial_version_uid = 1)]
struct Shuffled {
    zebra: String,
    beta: i32,
    alpha: Address,
    yak: i64,
}

#[test]
fn test_derive_field_order() {
    let class = Shuffled::class();
    let names: Vec<&str> = class.fields().iter().map(Field::name).collect();
    // Primitives first (beta:I, yak:J by name), then objects (alpha, zebra by name)
    assert_eq!(vec!["beta", "yak", "alpha", "zebra"], names);
}

#[test]
fn test_derive_all_scalar_types() {
    #[derive(JavaSerialize)]
    #[java(class = "com.example.Scalars", serial_version_uid = 2)]
    struct Scalars {
        a_bool: bool,
        b_i8: i8,
        c_u8: u8,
        d_u16: u16,
        e_i16: i16,
        f_i32: i32,
        g_i64: i64,
        h_f32: f32,
        i_f64: f64,
        j_string: String,
        k_char: char,
    }

    let sigs: Vec<String> = Scalars::class()
        .fields()
        .iter()
        .map(|f| f.kind().to_string())
        .collect();

    assert_eq!(
        vec![
            "Z",
            "B",
            "B",
            "S",
            "S",
            "I",
            "J",
            "F",
            "D",
            "C",
            "Ljava/lang/String;"
        ],
        sigs
    );

    let s = Scalars {
        a_bool: true,
        b_i8: -1,
        c_u8: 2,
        d_u16: 3,
        e_i16: 4,
        f_i32: 5,
        g_i64: 6,
        h_f32: 7.0,
        i_f64: 8.0,
        j_string: "x".to_string(),
        k_char: 'z',
    };
    // Only checks that it runs without panicking
    assert!(!s.to_bytes().unwrap().is_empty());
}

// ---- char ----
// Same class name, SUID and field name as `proto::tests::CharDemo` (the hand-written twin), so
// the fixture below is shared between the two.

#[derive(JavaSerialize)]
#[java(class = "com.example.CharDemo", serial_version_uid = -7957532738628518212)]
struct DerivedCharDemo {
    ch: char,
}

#[test]
fn test_derive_char_field_schema() {
    let sigs: Vec<String> = DerivedCharDemo::class()
        .fields()
        .iter()
        .map(|f| f.kind().to_string())
        .collect();
    assert_eq!(vec!["C"], sigs);
}

#[test]
fn test_derive_char_field_matches_fixture() {
    let d = DerivedCharDemo { ch: 'a' };
    assert_eq!(
        "aced000573720014636f6d2e6578616d706c652e4368617244656d6f91912a2291817ebc020001430002636878700061",
        hex::encode(d.to_bytes().unwrap())
    );
}

#[test]
fn test_derive_char_field_rejects_non_bmp() {
    let d = DerivedCharDemo { ch: '😀' };
    assert!(d.to_bytes().is_err());
}

// ---- rename ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Renamed", serial_version_uid = 3)]
struct Renamed {
    // Once renamed this sorts before "beta": the object group sorts by Java name, not Rust name
    #[java(rename = "aaa")]
    zzz: Address,
    beta: Address,
}

#[test]
fn test_derive_rename() {
    let class = Renamed::class();
    let names: Vec<&str> = class.fields().iter().map(Field::name).collect();
    assert_eq!(vec!["aaa", "beta"], names);
}

#[test]
fn test_derive_rename_affects_wire_field_name() {
    let r = Renamed {
        zzz: Address {
            city: "NY".to_string(),
        },
        beta: Address {
            city: "LA".to_string(),
        },
    };
    let hex = hex::encode(r.to_bytes().unwrap());
    // "aaa" in modified UTF-8 is 616161, with the length prefix 0003
    assert!(hex.contains("0003616161"), "missing renamed field: {hex}");
    // The Rust-side field name must not appear in the stream
    assert!(!hex.contains("7a7a7a"), "rust field name leaked: {hex}");
}

// ---- skip ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Skipped", serial_version_uid = 4)]
// the skipped fields are never read by design — that is what `skip` means
#[allow(dead_code)]
struct Skipped {
    kept: i32,
    #[java(skip)]
    ignored: std::collections::HashMap<String, String>,
    #[java(skip)]
    also_ignored: f64,
}

#[test]
fn test_derive_skip() {
    let class = Skipped::class();
    let names: Vec<&str> = class.fields().iter().map(Field::name).collect();
    assert_eq!(vec!["kept"], names);

    let s = Skipped {
        kept: 9,
        ignored: Default::default(),
        also_ignored: 1.5,
    };
    // The value side skips them too: the stream ends with the single int 9
    let hex = hex::encode(s.to_bytes().unwrap());
    assert!(hex.ends_with("00000009"), "unexpected tail: {hex}");
}

// ---- signature ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Declared", serial_version_uid = 5)]
struct Declared {
    // Declared as an interface type on the Java side; the object written is still com.example.Address
    #[java(signature = "Ljava/util/Map;")]
    lookup: Address,
    #[java(signature = "[Ljava/lang/Object;")]
    raw: Address,
}

#[test]
fn test_derive_signature_override() {
    // Schema side only. Declared is deliberately not serialized: `raw` declares the descriptor
    // [Ljava/lang/Object; while the value side still writes a com.example.Address object. That is
    // exactly what a Java field declared `Object[]` holding an `Address[]` looks like, but this
    // test only checks that `signature` lands in the descriptor verbatim.
    let class = Declared::class();
    let sigs: Vec<String> = class
        .fields()
        .iter()
        .map(|f| f.kind().to_string())
        .collect();
    // Order: both are in the object group, sorted by Java name -> lookup, raw
    assert_eq!(vec!["Ljava/util/Map;", "[Ljava/lang/Object;"], sigs);
}

// ---- Option ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Nullable", serial_version_uid = 6)]
struct Nullable {
    id: i32,
    note: Option<String>,
    home: Option<Address>,
}

#[test]
fn test_derive_option_schema_matches_inner() {
    let sigs: Vec<String> = Nullable::class()
        .fields()
        .iter()
        .map(|f| f.kind().to_string())
        .collect();
    // id is a primitive and comes first; home / note sort by Java name
    assert_eq!(
        vec!["I", "Lcom/example/Address;", "Ljava/lang/String;"],
        sigs
    );
}

#[test]
fn test_derive_option_none_writes_null() {
    let n = Nullable {
        id: 1,
        note: None,
        home: None,
    };
    let hex = hex::encode(n.to_bytes().unwrap());
    // The field-value section follows the classdesc: int 0x00000001, then two TC_NULL (0x70)
    assert!(hex.ends_with("000000017070"), "unexpected tail: {hex}");
}

#[test]
fn test_derive_option_some_writes_value() {
    let n = Nullable {
        id: 1,
        note: Some("hi".to_string()),
        home: Some(Address {
            city: "NY".to_string(),
        }),
    };
    let hex = hex::encode(n.to_bytes().unwrap());
    // "hi" -> TC_STRING(0x74) + len 0x0002 + bytes 6869
    assert!(hex.contains("7400026869"), "missing note: {hex}");
    assert!(!hex.ends_with("7070"), "should not be null: {hex}");
}

// ---- Primitive arrays ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Arrays", serial_version_uid = 7)]
struct Arrays {
    bytes: Vec<u8>,
    shorts: Vec<i16>,
    ints: Vec<i32>,
    longs: Vec<i64>,
    floats: Vec<f32>,
    doubles: Vec<f64>,
}

#[test]
fn test_derive_primitive_arrays() {
    let sigs: Vec<String> = Arrays::class()
        .fields()
        .iter()
        .map(|f| f.kind().to_string())
        .collect();
    // All in the object group (an array is not a primitive), sorted by Java name:
    // bytes, doubles, floats, ints, longs, shorts
    assert_eq!(vec!["[B", "[D", "[F", "[I", "[J", "[S"], sigs);

    let a = Arrays {
        bytes: vec![1, 2],
        shorts: vec![3],
        ints: vec![4],
        longs: vec![5],
        floats: vec![6.0],
        doubles: vec![7.0],
    };
    assert!(!a.to_bytes().unwrap().is_empty());
}

// ---- Object arrays: cross-checked against a hand-written impl ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Team", serial_version_uid = 8)]
struct DerivedTeam {
    size: i32,
    members: Vec<Address>,
}

// The hand-written equivalent: the Java class names and SUIDs must match DerivedTeam exactly, and
// the fields follow ObjectStreamField#compareTo (primitive size first, array members after).
struct HandTeam {
    size: i32,
    members: Vec<HandAddress>,
}

struct HandAddress {
    city: String,
}

impl JavaObject for HandAddress {
    fn class() -> Class {
        Class::builder("com.example.Address", -4433675896693646393)
            .field(Field::builder("city").string())
            .build()
    }
}

impl JavaSerializable for HandAddress {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        w.write(&self.city)?;
        Ok(())
    }
}

impl JavaObject for HandTeam {
    fn class() -> Class {
        Class::builder("com.example.Team", 8)
            .field(Field::builder("size").int())
            .field(Field::builder("members").array(HandAddress::class().signature()))
            .build()
    }
}

impl JavaSerializable for HandTeam {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        w.write(self.size)?;

        // Same magic number that used to be hard-coded in examples/example.rs
        w.begin_array(
            &Class::class_of_array(&HandAddress::class()),
            self.members.len(),
        )?;
        for m in &self.members {
            m.write_to(w)?;
        }

        Ok(())
    }
}

#[test]
fn test_derive_object_array_matches_handwritten() {
    let derived = DerivedTeam {
        size: 2,
        members: vec![
            Address {
                city: "Shanghai".to_string(),
            },
            Address {
                city: "Beijing".to_string(),
            },
        ],
    };
    let hand = HandTeam {
        size: 2,
        members: vec![
            HandAddress {
                city: "Shanghai".to_string(),
            },
            HandAddress {
                city: "Beijing".to_string(),
            },
        ],
    };

    assert_eq!(
        hex::encode(hand.to_bytes().unwrap()),
        hex::encode(derived.to_bytes().unwrap())
    );
}

#[test]
fn test_derive_object_array_is_empty_safe() {
    let derived = DerivedTeam {
        size: 0,
        members: vec![],
    };
    assert!(!derived.to_bytes().unwrap().is_empty());
}

// ---- Borrowed primitive slices ----

#[derive(JavaSerialize)]
#[java(class = "com.example.Borrowed", serial_version_uid = 9)]
struct Borrowed<'a> {
    name: &'a str,
    payload: &'a [u8],
}

#[test]
fn test_derive_borrowed_fields() {
    let sigs: Vec<String> = Borrowed::class()
        .fields()
        .iter()
        .map(|f| f.kind().to_string())
        .collect();
    assert_eq!(vec!["Ljava/lang/String;", "[B"], sigs);

    let b = Borrowed {
        name: "hi",
        payload: &[1, 2, 3],
    };
    assert!(!b.to_bytes().unwrap().is_empty());
}

// ---- Raw-identifier field names ----

#[derive(JavaSerialize)]
#[java(class = "com.example.RawIdent", serial_version_uid = 10)]
struct RawIdent {
    r#final: i32,
    r#type: i32,
}

#[test]
fn test_derive_raw_identifier_field_name() {
    let class = RawIdent::class();
    let names: Vec<&str> = class.fields().iter().map(Field::name).collect();
    // Sorted by Java name once the `r#` prefix is stripped: final, type (both primitives)
    assert_eq!(vec!["final", "type"], names);
}

// ---- with = "..." (custom field adapter) ----

struct StringArray;

impl CustomWriter for StringArray {
    type Target = Vec<String>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        input.write_to(w)
    }
}

impl CustomReader for StringArray {
    type Target = Vec<String>;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target> {
        r.read_all()
    }
}

#[derive(Clone, Debug, PartialEq, JavaSerialize, JavaDeserialize)]
#[java(class = "com.example.Tags", serial_version_uid = 11)]
struct DerivedTags {
    id: i32,
    #[java(signature = "[Ljava/lang/String;", with = "StringArray")]
    tags: Vec<String>,
}

// The hand-written twin: same class, same SUID, same field list.
struct HandTags {
    id: i32,
    tags: Vec<String>,
}

impl JavaObject for HandTags {
    fn class() -> Class {
        Class::builder("com.example.Tags", 11)
            .field(Field::builder("id").int())
            .field(Field::builder("tags").array("Ljava/lang/String;"))
            .build()
    }
}

impl JavaSerializable for HandTags {
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        w.write(self.id)?;
        self.tags.write_to(w)?;
        Ok(())
    }
}

#[test]
fn test_derive_with_adapter_matches_handwritten() {
    let tags = || vec!["a".to_string(), "b".to_string()];

    let derived = DerivedTags {
        id: 3,
        tags: tags(),
    };
    let hand = HandTags {
        id: 3,
        tags: tags(),
    };

    let bytes = hand.to_bytes().unwrap();
    assert_eq!(bytes, derived.to_bytes().unwrap());
    assert_eq!(derived, DerivedTags::from_bytes(&bytes).unwrap());
}

#[test]
fn test_derive_with_adapter_declares_signature() {
    let class = DerivedTags::class();
    let sigs: Vec<String> = class
        .fields()
        .iter()
        .map(|f| f.kind().to_string())
        .collect();
    // `with` fields are always in the object group, so the declared signature is what orders them
    assert_eq!(vec!["I", "[Ljava/lang/String;"], sigs);
}

struct StringArrayWriter;

impl CustomWriter for StringArrayWriter {
    type Target = Vec<String>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        input.write_to(w)
    }
}

struct StringArrayReader;

impl CustomReader for StringArrayReader {
    type Target = Vec<String>;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target> {
        r.read_all()
    }
}

#[test]
fn test_derive_with_directional_adapters() {
    #[derive(JavaSerialize)]
    #[java(class = "com.example.OptionalTags", serial_version_uid = 12)]
    struct WriteTags {
        #[java(signature = "[Ljava/lang/String;", ser_with = "StringArrayWriter")]
        tags: Option<Vec<String>>,
    }

    #[derive(Clone, JavaDeserialize)]
    #[java(class = "com.example.OptionalTags", serial_version_uid = 12)]
    struct ReadOnlyTags {
        #[java(signature = "[Ljava/lang/String;", de_with = "StringArrayReader")]
        tags: Option<Vec<String>>,
    }

    impl JavaObject for ReadOnlyTags {
        fn class() -> Class {
            WriteTags::class()
        }
    }

    for tags in [Some(vec!["a".to_owned()]), None] {
        let bytes = WriteTags { tags: tags.clone() }.to_bytes().unwrap();
        assert_eq!(tags, ReadOnlyTags::from_bytes(&bytes).unwrap().tags);
    }
}

#[test]
fn test_derive_directional_adapters_take_precedence_over_with() {
    #[derive(Clone, Debug, PartialEq, JavaSerialize, JavaDeserialize)]
    #[java(class = "com.example.SplitAdapters", serial_version_uid = 1)]
    struct SplitAdapters {
        #[java(
            signature = "[Ljava/lang/String;",
            ser_with = "StringArrayWriter",
            with = "StringArrayReader"
        )]
        custom_write: Vec<String>,
        #[java(
            signature = "[Ljava/lang/String;",
            with = "StringArrayWriter",
            de_with = "StringArrayReader"
        )]
        custom_read: Vec<String>,
        #[java(
            signature = "[Ljava/lang/String;",
            de_with = "StringArrayReader",
            with = "UnusedAdapter",
            ser_with = "StringArrayWriter"
        )]
        custom_both: Option<Vec<String>>,
    }

    let value = SplitAdapters {
        custom_write: vec!["write".to_owned()],
        custom_read: vec!["read".to_owned()],
        custom_both: Some(vec!["both".to_owned()]),
    };
    assert_eq!(
        value,
        SplitAdapters::from_bytes(&value.to_bytes().unwrap()).unwrap()
    );
}

// ---- with = "..." combined with Option<T> ----

#[derive(Clone, Debug, PartialEq, JavaSerialize, JavaDeserialize)]
#[java(class = "com.example.OptionalTags", serial_version_uid = 12)]
struct OptionalTags {
    id: i32,
    #[java(signature = "[Ljava/lang/String;", with = "StringArray")]
    tags: Option<Vec<String>>,
}

#[test]
fn test_derive_with_adapter_option_some_matches_handwritten() {
    let derived = OptionalTags {
        id: 3,
        tags: Some(vec!["a".to_string(), "b".to_string()]),
    };
    let hand = HandTags {
        id: 3,
        tags: vec!["a".to_string(), "b".to_string()],
    };

    // `OptionalTags` and `HandTags` are different classes, so only the shared value-side tail
    // (the `id` int followed by the string-array contents) is expected to match. `7870` is
    // `TC_ENDBLOCKDATA` (closes the classdesc's annotation block) followed by `TC_NULL` (there
    // is no superclass) — it appears exactly once, right where the field values begin.
    let bytes = derived.to_bytes().unwrap();
    assert_eq!(derived, OptionalTags::from_bytes(&bytes).unwrap());
    let derived_hex = hex::encode(bytes);
    let hand_hex = hex::encode(hand.to_bytes().unwrap());
    let derived_tail = &derived_hex[derived_hex.rfind("7870").unwrap()..];
    let hand_tail = &hand_hex[hand_hex.rfind("7870").unwrap()..];
    assert_eq!(hand_tail, derived_tail);
}

#[test]
fn test_derive_with_adapter_option_none_writes_null() {
    let derived = OptionalTags { id: 3, tags: None };
    let bytes = derived.to_bytes().unwrap();
    assert_eq!(derived, OptionalTags::from_bytes(&bytes).unwrap());
    let hex = hex::encode(bytes);
    // TC_NULL (0x70) in place of the array, right after the int field's 4 bytes.
    assert!(hex.ends_with("0000000370"), "unexpected tail: {hex}");
}
