use core::fmt::Arguments;

use conquer_once::spin::OnceCell;

static PRINTER: OnceCell<fn(Arguments<'_>)> = OnceCell::uninit();

pub fn init(printer: fn(Arguments<'_>)) {
    PRINTER
        .try_init_once(|| printer)
        .expect("console already initialized");
}

pub fn print(args: Arguments<'_>) {
    let printer = PRINTER.try_get().expect("console not initialized");

    printer(args);
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::logger::print(core::format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };

    ($($arg:tt)*) => {
        $crate::print!("{}\n", core::format_args!($($arg)*))
    };
}

#[macro_export]
macro_rules! dbg {
    () => {
        $crate::println!("[{}:{}:{}]", ::core::file!(), ::core::line!(), ::core::column!())
    };
    ($val:expr $(,)?) => {
        match $val {
            tmp => {
                $crate::println!("[{}:{}:{}] {} = {:#?}",
                    ::core::file!(),
                    ::core::line!(),
                    ::core::column!(),
                    ::core::stringify!($val),
                    &&tmp as &dyn ::core::fmt::Debug,
                );
                tmp
            }
        }
    };
    ($($val:expr),+ $(,)?) => {
        ($($crate::dbg!($val)),+,)
    };
}
