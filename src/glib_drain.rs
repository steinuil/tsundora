//! Redirect slog to glib log.

use slog::KV as _;

pub struct GlibDrain {
    domain: String,
    message_key: &'static glib::GStr,
    code_file_key: &'static glib::GStr,
    code_line_key: &'static glib::GStr,
    code_func_key: &'static glib::GStr,
    glib_domain_key: &'static glib::GStr,
}

impl GlibDrain {
    pub fn new(domain: &str) -> Self {
        Self {
            domain: domain.to_string(),
            message_key: glib::GStr::intern_from_str("MESSAGE"),
            code_file_key: glib::GStr::intern_from_str("CODE_FILE"),
            code_line_key: glib::GStr::intern_from_str("CODE_LINE"),
            code_func_key: glib::GStr::intern_from_str("CODE_FUNC"),
            glib_domain_key: glib::GStr::intern_from_str("GLIB_DOMAIN"),
        }
    }
}

struct MessageKeys {
    message: String,
}

impl MessageKeys {
    fn new(message: String) -> Self {
        Self { message }
    }
}

impl slog::Serializer for MessageKeys {
    fn emit_arguments(&mut self, key: slog::Key, val: &core::fmt::Arguments<'_>) -> slog::Result {
        self.message.push_str(&format!(", {}={}", key, val));
        Ok(())
    }
}

impl slog::Drain for GlibDrain {
    type Ok = ();

    type Err = std::convert::Infallible;

    fn log(
        &self,
        record: &slog::Record<'_>,
        values: &slog::OwnedKVList,
    ) -> Result<Self::Ok, Self::Err> {
        let level = match record.level() {
            slog::Level::Critical => glib::LogLevel::Critical,
            slog::Level::Error => glib::LogLevel::Error,
            slog::Level::Warning => glib::LogLevel::Warning,
            slog::Level::Info => glib::LogLevel::Message,
            slog::Level::Debug => glib::LogLevel::Info,
            slog::Level::Trace => glib::LogLevel::Debug,
        };

        let mut keys_serializer = MessageKeys::new(record.msg().to_string());
        values
            .serialize(record, &mut keys_serializer)
            .expect("serializer can't fail");

        let fields = vec![
            glib::LogField::new(self.glib_domain_key, self.domain.as_bytes()),
            glib::LogField::new(self.message_key, keys_serializer.message.as_bytes()),
            glib::LogField::new(self.code_file_key, record.file().as_bytes()),
            glib::LogField::new(self.code_line_key, record.line().to_string().as_bytes()),
            glib::LogField::new(self.code_func_key, record.function().as_bytes()),
        ];

        glib::log_structured_array(level, &fields);

        Ok(())
    }
}
