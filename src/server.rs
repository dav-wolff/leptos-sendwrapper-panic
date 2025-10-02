use leptos_axum::LeptosRoutes;
use tokio::net::TcpListener;
use axum::{body::Body, extract::{FromRef, State}, http::{Request, Response, Uri}, Router};
use leptos::config::LeptosOptions;

use crate::site;

#[derive(Clone, FromRef)]
struct AppState {
	leptos_options: LeptosOptions,
}

pub async fn serve() {
	let leptos_config = leptos::config::get_configuration(None).unwrap();
	let address = leptos_config.leptos_options.site_addr;
	let leptos_options = leptos_config.leptos_options;
	
	let routes = leptos_axum::generate_route_list(site::Root);
	
	let state = AppState {
		leptos_options: leptos_options.clone(),
	};
	
	let app = Router::new()
		.leptos_routes_with_handler(routes, leptos_route)
		.fallback(leptos_axum::file_and_error_handler::<AppState, _>(site::shell))
		.with_state(state);
	
	let listener = TcpListener::bind(address).await.unwrap();
	axum::serve(listener, app).await.unwrap();
}

async fn leptos_route(
	State(leptos_options): State<LeptosOptions>,
	uri: Uri,
) -> Response<Body> {
	let handler = leptos_axum::render_app_to_stream_in_order_with_context(move || {
	}, move || {
		site::shell(leptos_options.clone())
	});
	
	let request = Request::get(uri).body(Body::empty()).expect("valid request");
	handler(request).await
}
