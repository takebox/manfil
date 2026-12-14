manfil_macro::mod_flat!(handle lua machine_id reader tty writer);

manfil_macro::mod_pub!(sequence);

pub static TTY: manfil_shim::cell::RoCell<Tty> = manfil_shim::cell::RoCell::new();

pub fn init() { TTY.with(<_>::default); }
