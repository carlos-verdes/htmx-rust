# Forms use GET and POST, and answer as HTTP says

A form is the hypermedia control for everything a link cannot do. GET is for safe requests: a search or filter form is a link whose query string comes from its fields. POST is for everything unsafe, sent to a URL like any other ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)), where a controller answers it. The answer has HTTP's own meanings: `201 Created` with a `Location` header and a body that links to the new resource, `303 See Other` to a URL, or `422` with the form and what is wrong with it. Whatever HTML it answers with is drawn in the place of the view that holds the form, so the result is the same with and without JavaScript.

That `422` is a rejected form, one of the two things a failure is ([ADR 4](0004-a-failure-is-drawn-where-the-form-was-at-its-up-or-in-the-failure-page-of-the-app.md)): it says what is wrong with each field and with the form as a whole, and is drawn with what was typed. A form the user can correct must come back with what was typed, which a failure page cannot show, so a rejected form is never drawn in the failure page and never at an `up`. A GET rejects its form as a POST does, with the same answer: the fields of a search form are the query of its URL.

## Considered Options

- **PUT, PATCH and DELETE through htmx**: HTML forms cannot send them, so those requests would stop working without JavaScript.
- **Always redirect after a change**: one rule, and a refresh never re-sends the form, but it rules out the plain `201` answer and needs a place outside the URL to carry "created" to the next page. The app chooses per controller.

## Consequences

- Protection against forged posts (CSRF) and sign-in are the app's, through axum layers; the core has no notion of a session.
