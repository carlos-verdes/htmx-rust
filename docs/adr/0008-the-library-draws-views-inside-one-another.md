# The library draws views inside one another, following the `up` link

A view draws only what goes inside the outlet it is drawn in and knows nothing of what is around it, so one view can be shown in more than one container. Putting views together is the library's work: the view of what a use case returned is drawn in the outlet of the view shown at its `up` link, and so on, to any depth, until there is no `up`: that view is the whole document.

The `up` link is given, like every link, by what the use case returned ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)), an error included. `DoctorAppointmentNotFound { doctor_url, appointment_urn }` gives `doctor_url` as its `up` link just as `DoctorAppointment { doctor_url, appointment_urn }` does, so the views around a failure are known ([ADR 4](0004-a-failure-is-drawn-in-the-place-of-the-view.md)).

Like every related URL, `up` is given only when the state allows it: what gives none is answered with what its view draws, and nothing around it. Only what a use case returned knows its `up`, so the library asks from the view requested outwards: the controller and the presenter of the URL an `up` gives, with the request that was sent, then those of the `up` of what that use case returned.

A view draws two pieces: its content and its head. A view with an outlet receives the content of the view inside it and the head of the innermost view, and the view that draws `<head>` places it there.

The URL types on the way up are known to the compiler. An `up` link to a URL that does not answer GET, or answers it with a view that has no outlet, or by use cases called on another state, does not compile. What a use case returns for a view to draw says whether it gives an `up`: Rust cannot tell the library that a type gives no `up`, so a type that never gives one says so, with an `up` of `NoUrl`, the URL type no URL is of. A URL type that is on its own way up, such as a folder drawn inside the folder it is in, does not compile either.

The library calls the controller of the URL an `up` gives itself, so a layer the app put on the route of that URL alone does not run. What guards a URL is its controller's to check, or a layer over its own route and every route whose way up leads to it.

## Considered Options

- **Nesting read from the path** (the first part is one view, each further part a view inside it): forces a detail view to be drawn inside the list's view, which is the app's choice to make.
- **A URL that gives its `up` link itself**: it could do so only from the pieces of its path, which is nesting read from the path again. `/appointments/3` holds no doctor: only the appointment knows its doctor.
- **A tree declared top-down in one place**: a URL would depend on where it was mounted, and could not print itself ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)).
- **An `up` that every state must give**: no link can be required of a resource but the URL it is found at. Its state decides the others, `up` included.
- **The head drawn by the view of the whole document alone**: that view holds only its own resource, so every URL would have its title and its canonical URL.
- **A title the view gives as text**: the canonical link, and whatever else a view adds to the head, would each need a way of their own.
- **A view that draws what is around it**: the same view could not be shown in two containers, such as a wide screen and a narrow one.
