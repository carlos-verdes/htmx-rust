# Decision records

One decision per record, as it stands today. A new record takes the next number.

| # | Decision | Rule a change must keep | Status |
| --- | --- | --- | --- |
| 0001 | [The server cuts the response by the outlet the request names](0001-server-cuts-the-response-by-outlet.md) | A request that names an outlet (`HX-Target`) gets only what goes inside it; any other gets the whole document. Plain `<a href>` links, `Vary`, htmx 4 only. | accepted |
| 0002 | [A URL is a type that locates a resource](0002-a-url-is-a-type-that-locates-a-resource.md) | A URL locates a resource; each kind is a type that describes its path once, with typed parameters. A segment is never empty, `.` or `..`, and a URL type whose path holds such a text does not compile. A feature only adds types a parameter can have. The library builds the `axum::Router` and leaves precedence and exclusivity between routes to the framework; another spelling of a URL that reaches its type answers `308` to the printed one, before the controller. A resource gives its canonical and related URLs. | accepted |
| 0003 | [The core emits no markup and passes HTML as `Html`](0003-the-core-emits-no-markup.md) | The core writes no HTML and never puts data into HTML; what a view draws is `Html`. | accepted |
| 0004 | [A failure is drawn in the place of the view](0004-a-failure-is-drawn-in-the-place-of-the-view.md) | A failure is drawn where the view would have been; the first answer that is not `200` is drawn with nothing inside it. A redirect is sent; an empty result is a `200`. | accepted |
| 0005 | [Forms use GET and POST, and answer as HTTP says](0005-forms-use-get-and-post-with-http-semantics.md) | Forms use only GET (safe) and POST (unsafe). A POST answers `201`, `303` or `422`, drawn in the place of the form's view; forged posts and sign-in are the app's. | accepted |
| 0006 | [Production code does not panic](0006-production-code-does-not-panic.md) | Production code, the demo included, does not panic or end the process: what can fail returns an error. What the compiler alone evaluates is a build error, not a panic. The list clippy refuses is kept once. | accepted |
| 0007 | [A controller, a presenter and a view each do one thing](0007-a-controller-a-presenter-and-a-view-each-do-one-thing.md) | A controller calls one use case and alone waits; a presenter cannot fail; a view is pure and receives only resources. Controller and presenter are one trait on the URL type. | accepted |
| 0008 | [The library draws views inside one another, following the `up` link](0008-the-library-draws-views-inside-one-another.md) | The library draws a view in the outlet of the view at its `up` link, to any depth. `up` is given by what the use case returned, an error included, never by a URL. | accepted |
