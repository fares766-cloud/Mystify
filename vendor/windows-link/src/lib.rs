#![doc = include_str!("../readme.md")]
#![no_std]

/// Defines an external function to import.
#[cfg(all(windows, target_arch = "x86"))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim", import_name_type = "undecorated")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
#[cfg(all(windows, not(target_arch = "x86")))]
#[macro_export]
macro_rules! link {
    // Changed for Mystify: Windows 7 has no combase.dll. These two live in ole32.dll there.
    ("combase.dll" $abi:literal fn CoTaskMemFree $($rest:tt)*) => (
        #[cfg_attr(target_vendor = "win7", link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim"))]
        #[cfg_attr(not(target_vendor = "win7"), link(name = "combase.dll", kind = "raw-dylib", modifiers = "+verbatim"))]
        extern $abi {
            pub fn CoTaskMemFree $($rest)*;
        }
    );
    ("combase.dll" $abi:literal fn CoCreateFreeThreadedMarshaler $($rest:tt)*) => (
        #[cfg_attr(target_vendor = "win7", link(name = "ole32.dll", kind = "raw-dylib", modifiers = "+verbatim"))]
        #[cfg_attr(not(target_vendor = "win7"), link(name = "combase.dll", kind = "raw-dylib", modifiers = "+verbatim"))]
        extern $abi {
            pub fn CoCreateFreeThreadedMarshaler $($rest)*;
        }
    );
    // Windows 8 added this one, so on Windows 7 it only reports that it is not there.
    ("combase.dll" $abi:literal fn CoIncrementMTAUsage($arg:ident : $type:ty) -> $ret:ty) => (
        #[cfg(target_vendor = "win7")]
        #[allow(non_snake_case)]
        pub unsafe fn CoIncrementMTAUsage(_: $type) -> $ret {
            unsafe { core::mem::transmute(0x8000_4001_u32) } // E_NOTIMPL
        }
        #[cfg(not(target_vendor = "win7"))]
        #[link(name = "combase.dll", kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            pub fn CoIncrementMTAUsage($arg: $type) -> $ret;
        }
    );
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        #[link(name = $library, kind = "raw-dylib", modifiers = "+verbatim")]
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}

/// Defines an external function to import.
#[cfg(not(windows))]
#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        extern $abi {
            pub fn $($function)*;
        }
    )
}
