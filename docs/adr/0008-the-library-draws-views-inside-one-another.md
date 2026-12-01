# The library draws views inside one another, following the `up` link

A view draws only what goes inside the outlet it is drawn in and knows nothing of what is around it, so one view can be shown in more than one container. Putting views together is the library's work: the view shown at a URL is drawn in the outlet of the view shown at that URL's `up` link, and so on, to any depth, until a URL with no `up`, whose view is the whole document. A URL gives its `up` link itself, with no resource, so the views around a failure are known when the use case returns none ([ADR 4](0004-a-failure-is-drawn-in-the-place-of-the-view.md)).

## Considered Options

- **Nesting read from the path** (the first part is one view, each further part a view inside it): forces a detail view to be drawn inside the list's view, which is the app's choice to make.
- **A tree declared top-down in one place**: a URL would depend on where it was mounted, and could not print itself ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)).
- **A view that draws what is around it**: the same view could not be shown in two containers, such as a wide screen and a narrow one.
