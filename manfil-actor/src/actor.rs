use anyhow::Result;
use manfil_core::Ctx;
use manfil_parser::spark::SparkKind;
use manfil_shared::data::Data;

pub trait Actor {
	type Form;

	const NAME: &str;

	fn act(cx: &mut Ctx, form: Self::Form) -> Result<Data>;

	fn hook(_cx: &Ctx, _form: &Self::Form) -> Option<SparkKind> { None }
}
