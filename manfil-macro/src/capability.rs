#[macro_export]
macro_rules! capability {
	(write) => {
		|c: ::manfil_fs::engine::Capabilities| c.open
	};
	(reroute) => {
		|c: ::manfil_fs::engine::Capabilities| c.reroute != 0
	};
	($method:ident) => {
		|c: ::manfil_fs::engine::Capabilities| c.$method
	};
}
