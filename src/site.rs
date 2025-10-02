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
	let resource = Resource::new(
		|| (),
		move |()| std::future::ready(())
	);
	
	view! {
		<Router>
			<Routes fallback=|| ()>
				<Route path=path!("/") view=move || view! {
					<h1>"Root"</h1>
					<Suspense>
						{Suspend::new(async move { match resource.await {
							() => view! {
								<h1>"Suspense1"</h1>
								<Login />
							},
						}})}
					</Suspense>
				} />
			</Routes>
		</Router>
	}
}

#[component]
pub fn Login() -> impl IntoView {
	let foo = Resource::new(
		|| (),
		move |()| std::future::ready(<Foo>::default())
	);
	
	let on_input = |_| ();
	
	view! {
		<Suspense>{Suspend::new(async move {
			let foo = Store::new(foo.await);
			let a = foo.a();
			let b = foo.b();
			view! {
				<h1>"Suspense2"</h1>
				<input on:input=on_input />
				<p>{a}</p>
				<input on:input=on_input />
				<p>{b}</p>
			}
		})}</Suspense>
	}
}
