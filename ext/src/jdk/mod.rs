mod boolean;
mod character;
mod date;
mod exceptions;
mod list;
mod map;
mod misc;
mod number;

pub use boolean::*;
pub use character::*;
pub use date::*;
pub use exceptions::*;
pub use list::*;
pub use map::*;
pub use number::*;

#[cfg(test)]
mod tests {
    use serde_java::{JavaDeserialize, JavaObject, JavaReadableExt, JavaSerialize};

    #[derive(Debug, Clone, PartialEq, Eq, JavaSerialize, JavaDeserialize)]
    #[java(class="com.example.Player", serial_version_uid=-1084286067797892277)]
    struct Player {
        id: i64,
        name: String,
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
            crate::testkit::serialize(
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
}
