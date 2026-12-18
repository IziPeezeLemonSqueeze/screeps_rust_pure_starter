//! Logging from Rust without calling JS: lines are buffered here and JS prints
//! them after each tick (`takeLog`). Works the same under `cargo test`.
//!
//! ```ignore
//! log!("spawn {} has {} energy", spawn.name, spawn.energy_available);
//! ```

use std::{cell::RefCell, panic::PanicHookInfo};

thread_local! {
    static LINES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Buffers one line for the game console. Use the `log!` macro instead.
pub fn write(line: String) {
    LINES.with(|l| l.borrow_mut().push(line));
}

/// Takes every buffered line.
pub fn take() -> Vec<String> {
    LINES.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

/// `format!`-style logging to the game console. Lines are printed after the tick.
#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => {
        $crate::engine_not_touch::log::write(::std::format!($($arg)*))
    };
}

/// What the panic hook prints: the panic, then the lines logged before it in this tick
/// (they would be lost otherwise: JS never gets to call `takeLog`).
pub fn panic_report(info: &PanicHookInfo<'_>) -> String {
    // try_borrow: the panic may have happened while the buffer was borrowed
    let earlier = LINES
        .with(|l| l.try_borrow_mut().map(|mut l| std::mem::take(&mut *l)))
        .unwrap_or_default();

    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("(no message)");
    let place = info
        .location()
        .map(|l| format!(" at {}:{}:{}", l.file(), l.line(), l.column()))
        .unwrap_or_default();

    let mut out = format!("Rust panic{place}:\n{message}");
    if !earlier.is_empty() {
        out.push_str("\nlog! lines before the panic:");
        for line in earlier {
            out.push_str("\n  ");
            out.push_str(&line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_taken_once() {
        take();
        log!("a {}", 1);
        log!("b");
        assert_eq!(take(), vec!["a 1", "b"]);
        assert!(take().is_empty());
    }
}
