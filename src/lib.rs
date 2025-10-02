pub mod site;

#[cfg(feature = "server")]
pub mod server;

#[cfg(feature = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
	use crate::site::Root;
	console_error_panic_hook::set_once();
	leptos::mount::hydrate_body(Root);
}
