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

**URL pattern**:
What a URL type describes its URLs with, once: the segments of their path, each a text or a parameter, and the parameters of their query.
_Avoid_: Template, path (the path is only the part before the query)

**Parameter**:
A piece of a URL that changes from one URL to another of the same type: a segment of its path, such as the doctor in `/doctors/7`, or a named value of its query, such as the page in `/doctors?page=2`. It has a type.
_Avoid_: Variable, capture

**Resource**:
What a URL locates, as a use case returns it: a read model, an aggregate, an entity.
_Avoid_: Model, data, props

**Canonical URL**:
The preferred one among the URLs a resource is found at, given by the resource.
_Avoid_: Self (the URL of the request), permalink

**Related URL**:
A URL that what a use case returned, a resource or a failure, or any part of it gives with a relation and only when its state allows it: the next page of what a search found, the doctor of an appointment.
_Avoid_: Action

**Relation**:
What a related URL is to what gives it, such as `next` or `up`. It is its name, the one a view writes in `rel`.
_Avoid_: Rel, link type

**Route**:
What an app gives the library for each URL type it answers: the type, at its path, with what answers each method there.
_Avoid_: Mapping, binding, registration

**Controller**:
What answers one method at one URL.
_Avoid_: Handler, action, endpoint

**Failure**:
What a use case gives when it fails, in the place of a resource: its error, whose kind gives the status of the answer, and its related URLs, given as a resource gives its own. It is found at no URL, so it is no resource.
_Avoid_: Error (what a failure holds), exception

**Presenter**:
What turns the resource a use case returned into an answer.
_Avoid_: Responder, renderer

**Answer**:
What a presenter gives for a request: a status, a `Location` when the status needs one, and a view when there is something to show.
_Avoid_: Outcome, result

**View**:
What draws resources as HTML, their state and their URLs, or a failure. It gives the title of the document when it is the innermost view drawn.
_Avoid_: Page (the one page is the failure page), screen, section, template. Layout: a layout is how a view arranges its space (columns, a grid, a collapsible panel), which is the app's own markup

**Outlet**:
The one place in a view where another view is drawn: the URL decides which, not the code that uses the view. The view says where it is, and what it draws there when no view is drawn inside it.
_Avoid_: Slot, frame, placeholder

**Failure page**:
The one page an app has for every failure: the view of the failure, and the whole document around it, with an outlet where that view is drawn.
_Avoid_: Error page, error view, fallback
