use std::env;

fn main() {
	println!("cargo:rerun-if-changed=build.rs");

	check();
}

fn check() {
	let dir = env::var("OUT_DIR").unwrap();

	// cargo build
	//   C:\Users\Ika\Desktop\manfil\target\release\build\manfil-fm-cfc94820f71daa30\out
	// cargo install
	//   C:\Users\Ika\AppData\Local\Temp\cargo-installTFU8cj\release\build\
	// manfil-fm-45dffef2500eecd0\out

	if dir.contains(r"\release\build\manfil-fm-") {
		panic!(
			"Unwinding must be enabled for Windows. Please use `cargo build --profile release-windows --locked` instead to build Manfil."
		);
	}

	let manifest = env::var_os("CARGO_MANIFEST_DIR").unwrap().to_string_lossy().replace(r"\", "/");
	if manifest.contains("/git/checkouts/manfil-")
		|| manifest.contains("/registry/src/index.crates.io-")
	{
		panic!(
			"Due to Cargo's limitations, Manfil on crates.io must be built with `cargo install --force manfil-build`"
		);
	}
}
