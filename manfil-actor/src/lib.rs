extern crate self as manfil_actor;

mod macros;

#[doc(hidden)]
pub use {anyhow, paste, manfil_parser};

manfil_macro::mod_pub!(app cmp confirm core help input lives mgr notify pick spot tasks which);

manfil_macro::mod_flat!(actor);
