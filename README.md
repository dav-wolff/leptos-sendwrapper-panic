# leptos SendWrapper panic

Minimal reproduction of SendWrapper panic in leptos SSR.

Run `cargo leptos watch` or `cargo leptos serve` and refresh the page until a panic occurs.
Usually this cuts the page off after Suspense1 but I've also observed the whole page failing to load a few times.

It's possible to simplify the example a bit more, for example the nested Suspense isn't entirely necessary.
However, if simplified further the panic occurs less often.
What seems to be most important is the `on:input` inside a Suspense.
