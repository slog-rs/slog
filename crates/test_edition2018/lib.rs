#![allow(
    // part of the tests
    named_arguments_used_positionally,
    // don't want to modify old code
    deprecated,
)]

#[cfg(test)]
mod tests {
    #[test]
    fn test_slog_record_alias() {
        let message = format_args!("message");
        let record =
            slog::slog_record!(slog::Level::Info, "tag", &message, slog::b!(),);
        assert_eq!(record.level(), slog::Level::Info);
        assert_eq!(record.tag(), "tag");
        assert_eq!(record.msg().to_string(), "message");
    }

    #[test]
    fn test_key_values() {
        // checks if the built-in macros are correctly resolved.

        let _ = slog::kv!("a" => "A");
        let _ = slog::kv!("a" => %"A");
        let _ = slog::kv!("a" => ?"A");

        let _ = slog::kv!("a" => "A");
        let _ = slog::kv!("a" => %"A");
        let _ = slog::kv!("a" => ?"A");

        // checks if `local_inner_macros` works correctly.
        let _ = slog::o!("a" => "A");
        let _ = slog::b!("a" => "A");
        let _ = slog::o!("a" => "A");
        let _ = slog::b!("a" => "A");
    }

    #[test]
    fn test_log() {
        let logger = slog::Logger::root(slog::Discard, slog::o!());

        // checks if the built-in macros are correctly resolved.
        slog::log!(logger, slog::Level::Info, "", "logger message");
        slog::log!(logger, slog::Level::Info, "", "{}", 42);
        slog::log!(logger, slog::Level::Info, "", "{}{}", a = "A", b = "B");
        slog::log!(logger, slog::Level::Info, "", "{}", a="A"; "id" => 42);

        slog::log!(logger, slog::Level::Info, "", "logger message");
        slog::log!(logger, slog::Level::Info, "", "{}", 42);
        slog::log!(logger, slog::Level::Info, "", "{}{}", a = "A", b = "B");
        slog::log!(logger, slog::Level::Info, "", "{}", a="A"; "id" => 42);

        // checks if `local_inner_macros` works correctly.

        slog::trace!(logger, "message");
        slog::debug!(logger, "message");
        slog::info!(logger, "message");
        slog::warn!(logger, "message");
        slog::error!(logger, "message");
        slog::crit!(logger, "message");

        slog::trace!(logger, "message");
        slog::debug!(logger, "message");
        slog::info!(logger, "message");
        slog::warn!(logger, "message");
        slog::error!(logger, "message");
        slog::crit!(logger, "message");
    }
}
