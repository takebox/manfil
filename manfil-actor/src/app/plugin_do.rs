use anyhow::Result;
use mlua::ObjectLike;
use manfil_binding::{runtime::RuntimeSeed, runtime_mut};
use manfil_core::{Ctx, app::{PluginMethod, PluginMode}};
use manfil_macro::{defer, log_if_err, succ, warn};
use manfil_parser::app::PluginDoForm;
use manfil_plugin::LUA;
use manfil_runner::{entry::EntryJob, loader::{LOADER, Loader}};
use manfil_scheduler::NotifyProxy;
use manfil_shared::{data::Data, sendable::Sendable};

use crate::{Actor, lives::Lives};

pub struct PluginDo;

impl Actor for PluginDo {
	type Form = PluginDoForm;

	const NAME: &str = "plugin_do";

	fn act(cx: &mut Ctx, Self::Form { opt }: Self::Form) -> Result<Data> {
		if opt.scope.is_cancelled() {
			succ!();
		}

		let loader = LOADER.read();
		let Some(chunk) = loader.get(&*opt.name) else {
			succ!(warn!("plugin `{}` not found", opt.name));
		};

		if let Err(e) = Loader::compatible_or_error(&opt.name, chunk) {
			succ!(NotifyProxy::push_error("Incompatible plugin", e.to_string()));
		}

		if opt.effective_mode(chunk) != PluginMode::Sync {
			succ!(cx.core.tasks.scheduler.plugin_entry(opt.into()));
		}

		runtime_mut!(LUA)?.enter(RuntimeSeed::new(&*opt.name, &opt.scope), true);
		defer! { _ = runtime_mut!(LUA).map(|mut r| r.leave()) }

		let plugin = match LOADER.load_chunk(&LUA, &opt.name, chunk) {
			Ok(t) => t,
			Err(e) => succ!(warn!("{e}")),
		};
		drop(loader);

		let result = Lives::scope(cx, |_| {
			if let Some(cb) = opt.callback {
				cb(&LUA, plugin)
			} else if opt.method == PluginMethod::Entry {
				plugin.call_method("entry", EntryJob {
					args: opt.args,
					scope: opt.scope,
					..Default::default()
				})
			} else {
				plugin.call_method(opt.method.into(), Sendable::args_to_table(&LUA, opt.args)?)
			}
		});

		log_if_err!(&result, "Sync plugin `{}`", opt.name);
		succ!(result?);
	}
}
