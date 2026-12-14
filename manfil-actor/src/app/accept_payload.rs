use anyhow::Result;
use mlua::IntoLua;
use manfil_actor::lives::Lives;
use manfil_binding::runtime_scope;
use manfil_core::Ctx;
use manfil_dds::{Payload, Pubsub, Subscription};
use manfil_macro::{log_if_err, succ};
use manfil_plugin::LUA;
use manfil_shared::data::Data;

use crate::Actor;

pub struct AcceptPayload;

impl Actor for AcceptPayload {
	type Form = Payload<'static>;

	const NAME: &str = "accept_payload";

	fn act(cx: &mut Ctx, payload: Payload) -> Result<Data> {
		let kind = payload.body.kind();
		let scope = cx.scope.for_tab(payload.tab());

		let subscriptions =
			Pubsub::subscriptions(kind, payload.receiver.is_zero() || payload.receiver != payload.sender);
		if subscriptions.is_empty() {
			succ!();
		}

		let kind = kind.to_owned();
		succ!(Lives::scope(cx, |_| {
			let body = payload.body.into_lua(&LUA)?;
			for Subscription { plugin, callback, .. } in subscriptions {
				log_if_err!(
					runtime_scope!(scope, &plugin, callback.call::<()>(body.clone())),
					"`{kind}` event handler in `{plugin}` plugin",
				);
			}
			Ok(())
		})?);
	}
}
