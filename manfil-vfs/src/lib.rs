#[macro_use]
mod macros;

manfil_macro::mod_pub!(engine remover);

manfil_macro::mod_flat!(stat completer entries file fns http identity stamp);

pub fn init() { engine::init(); }
