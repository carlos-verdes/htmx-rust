# htmx-rust

A library for server-rendered Rust web apps enhanced with htmx, built on HTTP and REST: a request is a URL and a method, and the answer is HTML.

## Language

**URL**:
Where a resource is found. A URL locates a resource and does not identify it: one resource may be found at several URLs. Each kind of URL is a type that holds everything it needs to print itself.
_Avoid_: Identifier, identity, route

**URN**:
What identifies a resource, wherever it is found. It belongs to the app: one per resource is recommended, and the library does not require it.
_Avoid_: Id, key

**Resource**:
What a URL locates and a URN identifies, as a use case returns it: a read model, an aggregate, an entity. It is located: it always gives its canonical URL, the preferred one among those it is found at, and it gives its related URLs, each with a relation (`next`, `cancel`), only when its state allows them.
_Avoid_: Model, data, props

**Controller**:
What answers one method at one URL. It receives the whole request, calls one use case and is the only piece that waits.
_Avoid_: Handler, action, endpoint

**Presenter**:
What turns the result of a use case, an error included, into a status, a `Location` and a view when there is something to show. It cannot fail.
_Avoid_: Responder, renderer

**View**:
What draws resources as HTML: their state and their URLs. It receives only resources and is pure: it does not wait, cannot fail, and sees neither the request nor the application's state. It draws only what goes inside the outlet it is drawn in and knows nothing of what is around it.
_Avoid_: Page, screen, section, template. Layout: a layout is how a view arranges its space (columns, a grid, a collapsible panel), which is the app's own markup

**Outlet**:
The one place in a view where another view is drawn. The URL decides what fills it, not the code that uses the view, which is what sets it apart from a slot.
_Avoid_: Slot, frame, placeholder
