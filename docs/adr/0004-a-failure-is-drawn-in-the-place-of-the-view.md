# A failure is drawn in the place of the view

A view cannot fail. When a use case fails (the catalog does not exist), the presenter turns the error into a status code and a view of the failure, drawn where the view of that URL would have been: the views around it stay on a full load, and htmx 4 swaps it into the same outlet on a click. When views are drawn inside one another, the first answer that is not `200` is drawn in its place and nothing is drawn inside it. A redirect is not drawn: it is sent to the browser.

An empty result is not a failure: it answers 200 and the view draws it as ordinary content, such as "nothing found" for a search or a filter that matches nothing.

## Considered Options

- **`204 No Content` for a search that finds nothing**: a 204 has no body (RFC 9110), so the browser keeps the page it was on and htmx swaps nothing: the reader would go on seeing the results of the search before. The answer has content to show, the search form and "nothing found", so it is a 200.
- **A generic error page**: loses the navigation around the failure, and shows a different thing on a click than on a refresh.
- **A view that can fail**: it would have to load what it draws, so it could not be a pure function of the resources it receives ([ADR 7](0007-a-controller-a-presenter-and-a-view-each-do-one-thing.md)).
