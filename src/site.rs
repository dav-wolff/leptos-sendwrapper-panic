use leptos::prelude::*;
use leptos_router::{components::{Route, Router, Routes}, path};
use reactive_stores::Store;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize, Store, Debug)]
pub struct Foo {
	pub a: String,
	pub b: String,
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
	view! {
		<!DOCTYPE html>
		<html lang="en">
			<head>
				<meta charset="utf-8" />
				<meta name="viewport" content="width=device-width, initial-scale=1" />
				<meta name="color-scheme" content="light dark" />
				<AutoReload options=options.clone() />
				<HydrationScripts options />
			</head>
			<body>
				<Root />
			</body>
		</html>
	}
}

#[component]
pub fn Root() -> impl IntoView {
	view! {
		<Router>
			<Routes fallback=|| ()>
				<Route path=path!("/") view=move || view! {
					<h1>"Root"</h1>
					<Await
						future=std::future::ready("Suspense1".to_owned())
						let:text
					>
						<h1>{text.clone()}</h1>
						<Component />
					</Await>
				} />
			</Routes>
		</Router>
	}
}

#[component]
pub fn Component() -> impl IntoView {
	let on_input = |_| ();
	
	view! {
		<Await
			future=std::future::ready("Suspense2".to_owned())
			let:text
		>
			<h1>{text.clone()}</h1>
			<input on:input=on_input />
		</Await>
	}
}
