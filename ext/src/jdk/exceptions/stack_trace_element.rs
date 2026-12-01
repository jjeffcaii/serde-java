use serde_java::__private::bitflags::bitflags;
use serde_java::{JavaDeserialize, JavaSerialize};

bitflags! {
    #[derive(Default,Clone,Copy)]
    pub struct FormatFlags: u8 {
        const BUILTIN_CLASS_LOADER = 0x01;
        const JDK_NON_UPGRADEABLE_MODULE = 0x01 << 1;
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash, JavaSerialize, JavaDeserialize)]
#[java(
    class = "java.lang.StackTraceElement",
    serial_version_uid = 6992337162326171013
)]
pub struct StackTraceElement {
    #[java(rename = "classLoaderName")]
    pub class_loader_name: Option<String>,
    #[java(rename = "moduleName")]
    pub module_name: Option<String>,
    #[java(rename = "moduleVersion")]
    pub module_version: Option<String>,
    #[java(rename = "declaringClass")]
    pub declaring_class: String,
    #[java(rename = "methodName")]
    pub method_name: String,
    #[java(rename = "fileName")]
    pub file_name: String,
    #[java(rename = "lineNumber")]
    pub line_number: i32,
    #[java(rename = "format")]
    pub format: u8,
}

pub struct StackTraceElementBuilder<'a> {
    class_loader_name: Option<&'a str>,
    module_name: Option<&'a str>,
    module_version: Option<&'a str>,

    declaring_class: &'a str,
    method_name: &'a str,
    file_name: &'a str,
    line_number: i32,
    format: FormatFlags,
}

impl<'a> StackTraceElementBuilder<'a> {
    pub fn format(mut self, format: FormatFlags) -> Self {
        self.format = format;
        self
    }

    pub fn class_loader_name(mut self, class_loader_name: &'a str) -> Self {
        self.class_loader_name.replace(class_loader_name);
        self
    }

    pub fn build(self) -> StackTraceElement {
        let Self {
            class_loader_name,
            module_name,
            module_version,
            declaring_class,
            method_name,
            file_name,
            line_number,
            format,
        } = self;
        StackTraceElement {
            class_loader_name: class_loader_name.map(|s| s.to_owned()),
            module_name: module_name.map(|s| s.to_owned()),
            module_version: module_version.map(|s| s.to_owned()),
            declaring_class: declaring_class.to_owned(),
            method_name: method_name.to_owned(),
            file_name: file_name.to_owned(),
            line_number,
            format: format.bits(),
        }
    }
}

impl<'a> From<StackTraceElementBuilder<'a>> for StackTraceElement {
    fn from(val: StackTraceElementBuilder<'a>) -> Self {
        val.build()
    }
}

impl StackTraceElement {
    pub fn builder<'a>(
        declaring_class: &'a str,
        method_name: &'a str,
        file_name: &'a str,
        line_number: i32,
    ) -> StackTraceElementBuilder<'a> {
        StackTraceElementBuilder {
            class_loader_name: None,
            module_name: None,
            module_version: None,
            declaring_class,
            method_name,
            file_name,
            line_number,
            format: Default::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use serde_java::{JavaReadableExt, JavaWriteableExt};

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_java_lang_stack_trace_element() -> anyhow::Result<()> {
        init();

        let st = StackTraceElement::builder(
            "fakeDeclaringClass",
            "fakeMethodName",
            "fakeFileName.java",
            123,
        )
        .build();

        info!("stack: {:?}", st);

        let raw = st.to_bytes()?;

        assert_eq!(
            "aced00057372001b6a6176612e6c616e672e537461636b5472616365456c656d656e746109c59a2636dd85020008420006666f726d617449000a6c696e654e756d6265724c000f636c6173734c6f616465724e616d657400124c6a6176612f6c616e672f537472696e673b4c000e6465636c6172696e67436c61737371007e00014c000866696c654e616d6571007e00014c000a6d6574686f644e616d6571007e00014c000a6d6f64756c654e616d6571007e00014c000d6d6f64756c6556657273696f6e71007e00017870000000007b7074001266616b654465636c6172696e67436c61737374001166616b6546696c654e616d652e6a61766174000e66616b654d6574686f644e616d657070",
            hex::encode(&raw)
        );

        let deserialized = StackTraceElement::from_bytes(&raw)?;
        info!("deserialized: {:?}", &deserialized);

        assert_eq!(st, deserialized);

        Ok(())
    }
}
