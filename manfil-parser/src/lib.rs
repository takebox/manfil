mod macros;

#[doc(hidden)]
pub use paste;

manfil_macro::mod_pub!(app cmp confirm help input mgr notify pick spark spot tasks which);

manfil_macro::mod_flat!(arrow void);
