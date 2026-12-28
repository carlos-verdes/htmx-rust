# A failure is drawn in the one failure page of the app

A use case that fails gives a failure: its error, the `Error` of [`actionable-error`](https://docs.rs/actionable-error), with no error type for each resource. The kind of the error gives the status of the answer, in the library: `InvalidInput` `400`, `Unauthorized` `401`, `Forbidden` `403`, `NotFound` `404`, `Conflict` `409`, `BusinessRuleViolation` `422`, `RateLimited` `429`, `Internal` `500`, `Unavailable` and `Busy` `503`. A new kind does not compile until it has a status.

The library draws the failure in the one failure page the app gives its routes: the view of the failure, in the outlet of the whole document around it, with the title of that view. An app that gives none does not compile, and the library has none of its own ([ADR 3](0003-the-core-emits-no-markup.md)). The failure page is pure, as a view is ([ADR 7](0007-a-controller-a-presenter-and-a-view-each-do-one-thing.md)): it calls no use case, so it is drawn when none of them answers. A document that does not hold what the view of the failure drew answers `500`.

The first failure ends the request: no other use case is called, and what was drawn before it is not sent ([ADR 8](0008-the-library-draws-views-inside-one-another.md)).

A user is shown of an error what it displays (`Display`), which holds nothing of an internal error. What it prints for a developer (`Debug`, `message()`) reaches no user.

HTTP requires a `WWW-Authenticate` header of a `401` ([RFC 9110, section 15.5.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-15.5.2)). The layer of the app that signs in adds it: sign-in is the app's ([ADR 5](0005-forms-use-get-and-post-with-http-semantics.md)).

A redirect is not drawn: it is sent to the browser. An empty result is not a failure: it answers 200 and the view draws it as ordinary content, such as "nothing found" for a search or a filter that matches nothing.

## Considered Options

- **A type and a view for each way a resource can fail** (`DoctorNotFound`), drawn by its presenter where the view of the resource would have been: a lot of work that says no more than the kind and the message of an error.
- **A failure page of the library, for an app that gives none**: a new app would work sooner, but the core would write HTML ([ADR 3](0003-the-core-emits-no-markup.md)).
- **A `401` without `WWW-Authenticate` refused or reported by the library**: a layer adds the header after the library answered, so the library cannot see it.
- **`204 No Content` for a search that finds nothing**: a 204 has no body (RFC 9110), so the browser keeps the page it was on and htmx swaps nothing: the reader would go on seeing the results of the search before. The answer has content to show, the search form and "nothing found", so it is a 200.
- **A view that can fail**: it would have to load what it draws, so it could not be a pure function of what it receives ([ADR 7](0007-a-controller-a-presenter-and-a-view-each-do-one-thing.md)).
