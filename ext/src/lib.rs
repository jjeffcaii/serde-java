//! Pre-built `JavaObject`/`JavaSerializable` implementations for common JDK types.

#[cfg(test)]
#[macro_use]
extern crate log;

mod jdk;

#[cfg(test)]
pub(crate) mod testkit;

#[doc(hidden)]
pub mod __private {
    pub use crate::jdk::*;
}

pub mod java;

#[cfg(test)]
mod tests {
    use serde_java::{
        JavaDeserialize, JavaObject, JavaReadableExt, JavaSerialize, JavaWriteableExt,
    };
    use serde_json::json;
    use std::rc::Rc;
    use std::sync::Arc;

    use crate::testkit::serialize as jser;

    #[derive(Debug, Clone, PartialEq, Eq, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.Player", serial_version_uid=-1084286067797892277)]
    struct Player {
        id: i64,
        name: String,
    }

    impl Player {
        fn new(id: i64, name: impl Into<String>) -> Self {
            Self {
                id,
                name: name.into(),
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.Message", serial_version_uid=-4356186667466042836)]
    struct Message {
        id: i64,
        text: String,
        #[java(
            rename = "createdAt",
            signature = "Ljava/util/Date;",
            with = "crate::java::util::Date"
        )]
        created_at: u64,
        sender: Option<Player>,
        receiver: Option<Player>,
    }

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_derive_with_reference() -> anyhow::Result<()> {
        init();
        let b = {
            let j = r#"{"createdAt":1796128764000,"id":1,"receiver":{"id":1,"name":"Foobar"},"sender":{"$ref":"$.receiver"},"text":"hello"}"#;
            jser(
                Message::class().name(),
                &["testdata/Message.java", "testdata/Player.java"],
                j,
            )?
        };

        let msg = Message::from_bytes(&b)?;
        assert_eq!(1, msg.id);
        assert_eq!(1796128764000, msg.created_at);
        assert_eq!("hello", msg.text);

        assert!(msg.receiver.as_ref().is_some_and(|it| {
            assert_eq!(1, it.id);
            assert_eq!("Foobar", it.name);
            true
        }));

        assert_eq!(msg.receiver, msg.sender);

        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.Message", serial_version_uid=-4356186667466042836)]
    struct MessageWithArc {
        id: i64,
        text: String,
        #[java(
            rename = "createdAt",
            signature = "Ljava/util/Date;",
            with = "crate::java::util::Date"
        )]
        created_at: u64,
        sender: Option<Arc<Player>>,
        receiver: Option<Arc<Player>>,
    }

    #[test]
    fn test_derive_serialize_arc_fields() -> anyhow::Result<()> {
        let player = Arc::new(Player::new(1, "Foobar"));
        let msg = MessageWithArc {
            id: 1,
            text: "hello".into(),
            created_at: 1796128764000,
            sender: Some(Clone::clone(&player)),
            receiver: Some(Clone::clone(&player)),
        };

        let expect = {
            // compute the real java serialization bytes by fastjson in JBang:
            let s = json!({
                "createdAt": msg.created_at,
                "id": msg.id,
                "text": &msg.text,
                "receiver": {"id": player.id,"name": &player.name},
                "sender": { "$ref": "$.receiver" }
            })
            .to_string();

            crate::testkit::serialize(
                Message::class().name(),
                &["testdata/Message.java", "testdata/Player.java"],
                s,
            )?
        };

        let actual = msg.to_bytes()?;
        assert_eq!(expect, actual);

        let decoded = MessageWithArc::from_bytes(&msg.to_bytes()?)?;
        assert_eq!(decoded, msg);

        let MessageWithArc {
            receiver, sender, ..
        } = decoded;

        let ptr = |next: Option<Arc<Player>>| {
            next.map(|it| std::ptr::addr_of!(*it) as usize)
                .unwrap_or_default()
        };

        assert_eq!(ptr(receiver), ptr(sender));

        Ok(())
    }

    #[derive(Debug, Clone, PartialEq, Eq, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.Message", serial_version_uid=-4356186667466042836)]
    struct MessageWithRc {
        id: i64,
        text: String,
        #[java(
            rename = "createdAt",
            signature = "Ljava/util/Date;",
            with = "crate::java::util::Date"
        )]
        created_at: u64,
        sender: Option<Rc<Player>>,
        receiver: Option<Rc<Player>>,
    }

    #[test]
    fn test_derive_serialize_rc_field() -> anyhow::Result<()> {
        let player = Rc::new(Player::new(1, "Foobar"));

        let msg = MessageWithRc {
            id: 1234,
            text: "world".into(),
            created_at: 1796128764000,
            sender: Some(Clone::clone(&player)),
            receiver: Some(Clone::clone(&player)),
        };

        let expect = {
            // compute the real java serialization bytes by fastjson in JBang:
            let j = json!({
                "createdAt": msg.created_at,
                "id": msg.id,
                "text": &msg.text,
                "receiver": {"id": player.id,"name": &player.name},
                "sender": { "$ref": "$.receiver" }
            })
            .to_string();

            jser(
                Message::class().name(),
                &["testdata/Message.java", "testdata/Player.java"],
                j,
            )?
        };

        let actual = msg.to_bytes()?;
        assert_eq!(expect, actual);

        let decoded = MessageWithRc::from_bytes(&msg.to_bytes()?)?;
        assert_eq!(decoded, msg);

        let MessageWithRc {
            receiver, sender, ..
        } = decoded;

        let ptr = |next: Option<Rc<Player>>| {
            next.map(|it| std::ptr::addr_of!(*it) as usize)
                .unwrap_or_default()
        };

        assert_eq!(ptr(receiver), ptr(sender));

        Ok(())
    }
}
