use crate::console::CONSOLE;
use core::fmt::Write;
use crate::Serial;

pub fn _print(args: core::fmt::Arguments) {
    let _ = Serial.write_fmt(args);
}
#[macro_export]
macro_rules! sprint {
    ($($arg:tt)*) => { $crate::macros::print::_print(format_args!($($arg)*)) };
}

#[macro_export]
macro_rules! sprintln {
    ($($arg:tt)*) => { $crate::macros::print::_print(format_args!("{}\n", format_args!($($arg)*))) };
}

pub fn _kprint(args: core::fmt::Arguments) {
    let _ = CONSOLE.lock().write_fmt(args);
}

#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => { $crate::macros::print::_kprint(format_args!("{}", format_args!($($arg)*))) };
}