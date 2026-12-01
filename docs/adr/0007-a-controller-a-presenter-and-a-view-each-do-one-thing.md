# A controller, a presenter and a view each do one thing

A request is a URL and a method. A controller answers one method at one URL: it receives the whole request, calls one use case and is the only piece that waits. GET returns the current state of a resource and POST acts on it. A presenter turns what the use case returned, an error included, into a status, a `Location` and a view when there is something to show; it cannot fail and writes no URL by hand. A view receives only resources and draws their state and their URLs; it is pure: it does not wait, cannot fail, and sees neither the request nor the application's state.

## Considered Options

- **A view that loads what it draws**: it waits, can fail and needs the application's state, so it is not a function of the resources it receives.
- **The result of the use case handed straight to a view**: enough when one view draws one resource, but something must still choose the status and choose between a redirect and a view.
- **Handler functions** as in plain axum: one function reads the request, loads, chooses the status and draws, and none of the four can be held to its own rule.
