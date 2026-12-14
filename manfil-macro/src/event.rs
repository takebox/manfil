#[macro_export]
macro_rules! emit {
	(Call($action:expr)) => {
		manfil_shared::event::Event::Call(manfil_shared::event::ActionCow::from($action)).emit()
	};
	(Seq($actions:expr)) => {
		manfil_shared::event::Event::Seq($actions).emit()
	};
	($event:ident) => {
		manfil_shared::event::Event::$event.emit()
	};
}

#[macro_export]
macro_rules! relay {
	($layer:ident : $name:ident) => {
		manfil_shared::event::Action::new_relay(concat!(stringify!($layer), ":", stringify!($name)))
	};
	($layer:ident : $name:ident, $args:expr) => {
		manfil_shared::event::Action::new_relay_args(
			concat!(stringify!($layer), ":", stringify!($name)),
			$args,
		)
	};
}

#[macro_export]
macro_rules! succ {
	($data:expr) => {
		return Ok(manfil_shared::data::Data::from($data))
	};
	() => {
		return Ok(manfil_shared::data::Data::Nil)
	};
}
