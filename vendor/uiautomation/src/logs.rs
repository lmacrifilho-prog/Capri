// Capri vendor patch: logging output suppressed in the read-only UIA adapter.
macro_rules! log_debug {
    ($($arg:tt)*) => {{ let _ = format_args!($($arg)*); }};
}
