# The server cuts the response by the outlet the request names

One URL must show the same thing on a click and on a refresh. Every in-app link is a plain `<a href>`; with htmx the request names the outlet it will fill (`HX-Target`), and the server answers with only what goes inside that outlet. Without that header (a full load, a refresh, back and forward, no JavaScript) it answers with the whole document. Every response carries `Vary: HX-Request, HX-Target`, because the same URL has more than one body. Only htmx 4 is supported.

After a failure, a click and a refresh show the same failure. Its surroundings differ when it is drawn in the app's failure page ([ADR 4](0004-a-failure-is-drawn-where-the-form-was-at-its-up-or-in-the-failure-page-of-the-app.md)): a refresh draws that page around it, and a click puts it in the outlet of the document the browser holds.

## Considered Options

- **The browser cuts** (`hx-select` on a full document): simpler, but every click renders and sends what is thrown away.
- **The server compares the current URL with the requested one** and picks the swap itself (`HX-Current-URL`, `HX-Retarget`): links need no attributes, but the library must match two URLs per request and shared caches cannot store the answers. htmx 4's inherited attributes give attribute-free links more cheaply: the view that is the whole document sets the default target once.
- **htmx 2 as well**: doubles the header logic; `HX-Target` as `tag#id` and `HX-Request-Type` exist only in 4.

## Consequences

- By default a link fills the outlet of the view that is the whole document. A view that links to what is shown inside it, such as tabs, names its own outlet on those links.
- An outlet needs an id, or the server cannot tell which one was named.
- What is sent for an outlet is exactly what the views inside it draw, and nothing of the views around it.
