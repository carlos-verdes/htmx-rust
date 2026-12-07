# htmx-rust

A library for server-rendered Rust web apps enhanced with htmx, built on HTTP and REST: a request is a URL and a method, and the answer is HTML.

The rules each word is held to, and the reasons for them, are in the [decision records](docs/adr).

## Language

**URL**:
Where a resource is found: it locates a resource and does not identify it.
_Avoid_: Identifier, identity

**URN**:
What identifies a resource, wherever it is found.
_Avoid_: Id, key

**Parameter**:
A segment of a path that changes from one URL to another of the same type, such as the doctor in `/doctors/7`. It has a type.
_Avoid_: Variable, capture

**Resource**:
What a URL locates, as a use case returns it: a read model, an aggregate, an entity.
_Avoid_: Model, data, props

**Canonical URL**:
The preferred one among the URLs a resource is found at, given by the resource.
_Avoid_: Self (the URL of the request), permalink

**Related URL**:
A URL a resource gives beside its canonical one, only when its state allows it: the next page of what a search found, the doctor of an appointment.
_Avoid_: Link (what a view draws from a URL), action

**Relation**:
What a related URL is to the resource that gives it, such as `next` or `up`. It is a type.
_Avoid_: Rel, link type

**Route**:
What an app gives the library for each URL type it answers: the type, at its path, with what answers each method there.
_Avoid_: Mapping, binding, registration

**Controller**:
What answers one method at one URL.
_Avoid_: Handler, action, endpoint

**Presenter**:
What turns the result of a use case, an error included, into an answer.
_Avoid_: Responder, renderer

**Answer**:
What a presenter gives for a request: a status, a `Location` when the status needs one, and a view when there is something to show.
_Avoid_: Outcome, result

**View**:
What draws resources as HTML: their state and their URLs.
_Avoid_: Page, screen, section, template. Layout: a layout is how a view arranges its space (columns, a grid, a collapsible panel), which is the app's own markup

**Outlet**:
The one place in a view where another view is drawn: the URL decides which, not the code that uses the view.
_Avoid_: Slot, frame, placeholder
