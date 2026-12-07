use super::misc::{read_boxed, write_boxed};
use serde_java::__private::once_cell::sync::Lazy;
use serde_java::{
    Class, ClassFlags, CustomReader, CustomWriter, Field, JavaDeserializable,
    JavaFieldsDeserializable, JavaObject, JavaReadable, JavaSerializable, JavaWriteable,
    ObjectReader, ObjectWriter, Reader,
};
use std::collections::HashMap as StdHashMap;
use std::hash::Hash;
use std::io;
use std::ops::Deref;

const DEFAULT_LOAD_FACTOR: f32 = 0.75;
const DEFAULT_INIT_CAPACITY: usize = 16;
const MAXIMUM_CAPACITY: usize = 1 << 30;

static CLASS_OF_HASH_MAP: Lazy<Class> = Lazy::new(|| {
    Class::builder("java.util.HashMap", 362498820763181265)
        .flags(ClassFlags::SERIALIZABLE | ClassFlags::WRITE_METHOD)
        .field(Field::builder("loadFactor").float())
        .field(Field::builder("threshold").int())
        .build()
});

#[derive(Clone)]
pub struct HashMapOwned<K, V> {
    capacity: i32,
    load_factor: f32,
    threshold: i32,
    inner: StdHashMap<K, V>,
}

impl<K, V> HashMapOwned<K, V> {
    pub fn builder(origin: StdHashMap<K, V>) -> HashMapOwnedBuilder<K, V> {
        HashMapOwnedBuilder {
            load_factor: DEFAULT_LOAD_FACTOR,
            init_capacity: None,
            inner: origin,
        }
    }
}

impl<K, V> From<HashMapOwned<K, V>> for StdHashMap<K, V> {
    fn from(val: HashMapOwned<K, V>) -> Self {
        val.inner
    }
}

impl<K, V> Deref for HashMapOwned<K, V> {
    type Target = StdHashMap<K, V>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<K, V> From<StdHashMap<K, V>> for HashMapOwned<K, V> {
    fn from(value: StdHashMap<K, V>) -> Self {
        Self::builder(value).build()
    }
}

impl<K, V> JavaObject for HashMapOwned<K, V> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_HASH_MAP)
    }
}

impl<K, V> JavaSerializable for HashMapOwned<K, V>
where
    K: 'static + JavaWriteable + Eq + Hash,
    V: 'static + JavaWriteable,
{
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        self.load_factor.write_to(w)?;
        self.threshold.write_to(w)?;

        Ok(())
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        let buckets = self.capacity;
        let size = self.inner.len() as i32;

        self.default_write_object(w)?;

        buckets.write_to(w)?;
        size.write_to(w)?;

        for (k, v) in &self.inner {
            write_boxed(w, k)?;
            write_boxed(w, v)?;
        }

        Ok(())
    }
}

impl<K, V> JavaFieldsDeserializable for HashMapOwned<K, V> {
    type Fields = (f32, i32);

    fn read_fields<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Fields> {
        let load_factor = r.read()?;
        let threshold = r.read()?;
        Ok((load_factor, threshold))
    }
}

impl<K, V> JavaDeserializable for HashMapOwned<K, V>
where
    K: 'static + JavaReadable<Item = K> + Eq + Hash,
    V: 'static + JavaReadable<Item = V>,
{
    fn read_object<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self> {
        let (load_factor, threshold) = Self::default_read_object(r)?;
        let capacity = r.read()?;
        let size: i32 = r.read()?;
        if size < 0 || load_factor.is_nan() || load_factor <= 0.0 {
            return Err(io::ErrorKind::InvalidData.into());
        }

        let mut inner = StdHashMap::new();
        for _ in 0..size {
            let key = read_boxed(r)?;
            let value = read_boxed(r)?;
            inner.insert(key, value);
        }

        Ok(Self {
            capacity,
            load_factor,
            threshold,
            inner,
        })
    }
}

pub struct HashMapOwnedBuilder<K, V> {
    load_factor: f32,
    init_capacity: Option<usize>,
    inner: StdHashMap<K, V>,
}

impl<K, V> HashMapOwnedBuilder<K, V> {
    pub fn load_factory(mut self, load_factor: f32) -> Self {
        self.load_factor = load_factor;
        self
    }

    pub fn init_capacity(mut self, init_capacity: usize) -> Self {
        self.init_capacity = Some(init_capacity);
        self
    }

    #[inline]
    pub fn build(self) -> HashMapOwned<K, V> {
        let Self {
            load_factor,
            init_capacity,
            inner,
        } = self;

        let (threshold, capacity) = match init_capacity {
            None => {
                if inner.is_empty() {
                    (0i32, DEFAULT_INIT_CAPACITY)
                } else {
                    (
                        ((DEFAULT_INIT_CAPACITY as f32) * DEFAULT_LOAD_FACTOR) as i32,
                        DEFAULT_INIT_CAPACITY,
                    )
                }
            }
            Some(n) => {
                let capacity = n.min(MAXIMUM_CAPACITY);
                if inner.is_empty() {
                    (0, capacity)
                } else {
                    (table_size_for(capacity) as i32, capacity)
                }
            }
        };

        HashMapOwned {
            capacity: capacity as i32,
            load_factor,
            threshold,
            inner,
        }
    }
}

pub struct HashMap<'a, K, V> {
    load_factor: f32,
    threshold: i32,
    capacity: i32,
    inner: &'a StdHashMap<K, V>,
}

impl<'a, K, V> From<&'a StdHashMap<K, V>> for HashMap<'a, K, V> {
    fn from(value: &'a StdHashMap<K, V>) -> Self {
        Self::builder(value).build()
    }
}

impl<'a, K, V> Deref for HashMap<'a, K, V> {
    type Target = StdHashMap<K, V>;

    fn deref(&self) -> &Self::Target {
        self.inner
    }
}

pub struct HashMapBuilder<'a, K, V> {
    load_factor: f32,
    init_capacity: Option<usize>,
    inner: &'a StdHashMap<K, V>,
}

impl<'a, K, V> HashMapBuilder<'a, K, V> {
    pub fn load_factory(mut self, load_factor: f32) -> Self {
        self.load_factor = load_factor;
        self
    }

    pub fn init_capacity(mut self, init_capacity: usize) -> Self {
        self.init_capacity = Some(init_capacity);
        self
    }

    #[inline]
    pub fn build(self) -> HashMap<'a, K, V> {
        let Self {
            load_factor,
            init_capacity,
            inner,
        } = self;

        let (threshold, capacity) = match init_capacity {
            None => {
                if inner.is_empty() {
                    (0i32, DEFAULT_INIT_CAPACITY)
                } else {
                    (
                        ((DEFAULT_INIT_CAPACITY as f32) * DEFAULT_LOAD_FACTOR) as i32,
                        DEFAULT_INIT_CAPACITY,
                    )
                }
            }
            Some(n) => {
                let capacity = n.min(MAXIMUM_CAPACITY);
                if inner.is_empty() {
                    (0, capacity)
                } else {
                    (table_size_for(capacity) as i32, capacity)
                }
            }
        };

        HashMap {
            capacity: capacity as i32,
            load_factor,
            threshold,
            inner,
        }
    }
}

impl<'a, K, V> HashMap<'a, K, V> {
    #[inline]
    pub fn builder(origin: &'a StdHashMap<K, V>) -> HashMapBuilder<'a, K, V> {
        HashMapBuilder {
            load_factor: DEFAULT_LOAD_FACTOR,
            init_capacity: None,
            inner: origin,
        }
    }
}

impl<'a, K, V> JavaObject for HashMap<'a, K, V> {
    fn class() -> Class {
        Clone::clone(&CLASS_OF_HASH_MAP)
    }
}

impl<'a, K, V> JavaSerializable for HashMap<'a, K, V>
where
    K: 'static + JavaWriteable + Eq + Hash,
    V: 'static + JavaWriteable,
{
    fn write_fields(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        #[cfg(test)]
        {
            info!("load_factor: {:?}", self.load_factor);
            info!("threshold: {:?}", self.threshold);
        }

        self.load_factor.write_to(w)?;
        self.threshold.write_to(w)?;

        Ok(())
    }

    fn write_object(&self, w: &mut ObjectWriter<&mut dyn io::Write>) -> io::Result<()> {
        let buckets = self.capacity;
        let size = self.inner.len() as i32;

        self.default_write_object(w)?;

        buckets.write_to(w)?;
        size.write_to(w)?;

        #[cfg(test)]
        {
            info!("buckets: {:?}", buckets);
            info!("size: {:?}", size);
        }

        for (k, v) in self.inner {
            write_boxed(w, k)?;
            write_boxed(w, v)?;
        }

        Ok(())
    }
}

impl<'a, K, V> CustomWriter for HashMap<'a, K, V>
where
    K: 'static + JavaWriteable + Eq + Hash,
    V: 'static + JavaWriteable,
{
    type Target = StdHashMap<K, V>;

    fn serialize_with(
        input: &Self::Target,
        w: &mut ObjectWriter<&mut dyn io::Write>,
    ) -> io::Result<()> {
        HashMap::from(input).write_to(w)
    }
}

impl<'a, K, V> CustomReader for HashMap<'a, K, V>
where
    K: Clone + 'static + JavaReadable<Item = K> + Eq + Hash,
    V: Clone + 'static + JavaReadable<Item = V>,
{
    type Target = StdHashMap<K, V>;

    fn deserialize_from<R: io::Read>(r: &mut ObjectReader<R>) -> io::Result<Self::Target> {
        HashMapOwned::<K, V>::read_from(r).map(Into::into)
    }
}

#[inline]
fn table_size_for(capacity: usize) -> usize {
    let cap = capacity as i32;
    // Java's `>>>` uses only the low 5 bits of the shift distance for `int`.
    let shift = cap.wrapping_sub(1).leading_zeros() & 31;
    let n = ((-1i32 as u32) >> shift) as i32;
    if n < 0 {
        1
    } else if (n as usize) >= MAXIMUM_CAPACITY {
        MAXIMUM_CAPACITY
    } else {
        (n as usize) + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jdk::{Boolean, List};
    use crate::testkit::serialize as jser;
    use serde::Serialize;
    use serde_java::{JavaDeserialize, JavaReadableExt, JavaSerialize, JavaWriteableExt};

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_table() {
        assert_eq!(32, table_size_for(20));
        assert_eq!(16, table_size_for(16));
    }

    #[test]
    fn test_hashmap() -> anyhow::Result<()> {
        init();

        // empty
        {
            let empty = StdHashMap::<String, String>::new();

            let expect = { jser("java.util.HashMap", &[], "{}")? };
            let actual = HashMap::from(&empty).to_bytes()?;
            assert_eq!(expect, actual);
            assert!(HashMapOwned::<String, String>::from_bytes(&expect)?.is_empty());
        }

        {
            let origin = {
                let mut m = StdHashMap::<String, String>::new();
                m.insert("hello".to_string(), "world".to_string());
                m
            };

            let m = HashMap::builder(&origin).build();

            let expect = {
                let json = serde_json::to_string(&origin)?;
                jser("java.util.HashMap", &[], &json)?
            };

            let actual = m.to_bytes()?;

            assert_eq!(expect, actual);
            let decoded = HashMapOwned::<String, String>::from_bytes(&expect)?;
            assert_eq!(*decoded, origin);
            assert_eq!(decoded.to_bytes()?, expect);
        }

        Ok(())
    }

    #[derive(Clone, Debug, PartialEq, Serialize, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.HashMapDemo",serial_version_uid=-5707132217429457092)]
    struct HashMapDemo {
        #[java(signature = "Ljava/util/Map;", with = "crate::java::util::HashMap")]
        exts: Option<StdHashMap<String, String>>,
        #[java(signature = "Ljava/util/Map;", with = "crate::java::util::HashMap")]
        scores: StdHashMap<i32, f64>,
    }

    #[test]
    fn test_hashmap_in_fields() -> anyhow::Result<()> {
        init();

        let exts = {
            let mut m = StdHashMap::<String, String>::new();
            m.insert("hello".to_string(), "world".to_string());
            m
        };

        #[allow(clippy::approx_constant)]
        let scores = {
            let mut m = StdHashMap::<i32, f64>::new();
            m.insert(1, 3.14);
            m
        };

        let input = HashMapDemo {
            exts: Some(exts),
            scores,
        };

        info!("input: {:?}", input);

        let expect = {
            let json = serde_json::to_string(&input)?;
            jser(
                HashMapDemo::class().name(),
                &["testdata/HashMapDemo.java"],
                &json,
            )?
        };

        let actual = input.to_bytes()?;

        assert_eq!(expect, actual);
        assert_eq!(input, HashMapDemo::from_bytes(&expect)?);

        Ok(())
    }

    #[test]
    fn test_map_in_map() -> io::Result<()> {
        init();

        let origin = {
            let mut origin = StdHashMap::<String, HashMapOwned<String, i32>>::new();

            let mut a = StdHashMap::<String, i32>::new();
            a.insert("bar".to_owned(), 111);

            origin.insert("foo".to_owned(), HashMapOwned::from(a));

            origin
        };

        let m = HashMapOwned::from(origin);

        let raw = m.to_bytes()?;

        assert_eq!(
            "aced0005737200116a6176612e7574696c2e486173684d61700507dac1c31660d103000246000a6c6f6164466163746f724900097468726573686f6c6478703f4000000000000c77080000001000000001740003666f6f7371007e00003f4000000000000c77080000001000000001740003626172737200116a6176612e6c616e672e496e746567657212e2a0a4f781873802000149000576616c7565787200106a6176612e6c616e672e4e756d62657286ac951d0b94e08b02000078700000006f7878",
            hex::encode(&raw),
        );

        let decoded = HashMapOwned::<String, HashMapOwned<String, i32>>::from_bytes(&raw)?;
        assert_eq!(decoded["foo"]["bar"], 111);

        Ok(())
    }

    #[derive(Debug, Clone, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.MapListDemo",serial_version_uid=-4767938080447603164)]
    struct MapListDemo {
        #[java(signature = "Ljava/util/Map;", with = "crate::java::util::HashMap")]
        values: StdHashMap<String, List<i32>>,
    }

    #[test]
    fn test_lists_in_map() -> anyhow::Result<()> {
        init();
        let raw = hex::decode(
            "aced000573720017636f6d2e6578616d706c652e4d61704c69737444656d6fbdd4e193d3dcde240200014c000676616c75657374000f4c6a6176612f7574696c2f4d61703b7870737200116a6176612e7574696c2e486173684d61700507dac1c31660d103000246000a6c6f6164466163746f724900097468726573686f6c6478703f4000000000000c77080000001000000002740003626172737200146a6176612e7574696c2e4c696e6b65644c6973740c29535d4a6088220300007870770400000003737200116a6176612e6c616e672e496e746567657212e2a0a4f781873802000149000576616c7565787200106a6176612e6c616e672e4e756d62657286ac951d0b94e08b0200007870000000027371007e0008000000047371007e00080000000678740003666f6f737200136a6176612e7574696c2e41727261794c6973747881d21d99c7619d03000149000473697a657870000000037704000000037371007e0008000000017371007e0008000000037371007e0008000000057878",
        )?;

        let de = MapListDemo::from_bytes(&raw)?;
        info!("de: {:?}", de);

        assert_eq!(2, de.values.len());
        assert!(de.values.get("foo").is_some_and(|it| {
            assert_eq!([1, 3, 5], it.as_ref());
            true
        }));

        assert!(de.values.get("bar").is_some_and(|it| {
            assert_eq!([2, 4, 6], it.as_ref());
            true
        }));

        Ok(())
    }

    #[test]
    fn test_map_with_null_value() -> anyhow::Result<()> {
        init();

        let b = jser("java.util.HashMap", &[], r#"{"foo":true,"bar":null}"#)?;

        let de = HashMapOwned::<String, Option<Boolean>>::from_bytes(&b)?;
        assert_eq!(de.get("foo"), Some(&Some(Boolean(true))));
        assert_eq!(de.get("bar"), Some(&None));

        let de = HashMapOwned::<String, Option<bool>>::from_bytes(&b)?;
        assert_eq!(de.get("foo"), Some(&Some(true)));
        assert_eq!(de.get("bar"), Some(&None));

        Ok(())
    }
}
