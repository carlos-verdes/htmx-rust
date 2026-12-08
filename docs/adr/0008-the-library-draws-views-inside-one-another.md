# The library draws views inside one another, following the `up` link

A view draws only what goes inside the outlet it is drawn in and knows nothing of what is around it, so one view can be shown in more than one container. Putting views together is the library's work: the view of what a use case returned is drawn in the outlet of the view shown at its `up` link, and so on until there is no `up`: that view is the whole document.

The `up` link is given by what the use case returned ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)), an error included. `DoctorAppointmentNotFound { doctor_url, appointment_urn }` gives `doctor_url` as its `up` link just as `DoctorAppointment { doctor_url, appointment_urn }` does, so the views around a failure are known ([ADR 4](0004-a-failure-is-drawn-in-the-place-of-the-view.md)).

Like every related URL, `up` is given only when the state allows it: what gives none is answered with its view alone. Only what a use case returned knows its `up`, so the library follows the way up while the request is served, from the view requested outwards: it calls the controller and the presenter of each `up`, with the request that was sent. A URL type can be on its own way up, such as a folder inside a folder.

A view places its outlet in its own markup, with what it draws there when no view is inside it (`Outlet`). It gives its title as text, and the view that draws `<title>` writes the title of the innermost view, which the library gives it with its outlet.

A way up that cannot be drawn is known only while the app runs, and answers `500`: an `up` of a URL type that was not added to the same `UrlRoutes` as the URL requested, even when the routers of two are merged, or one that cannot be read from what it prints; a view on the way up whose HTML does not hold what is drawn inside it; and more than 16 views one inside another, which a way up that leads back to itself always is.

The library calls the controller of an `up` itself, so a layer over the route of that URL and not over the route requested does not run: what guards a URL is done by its controller, or by a layer over the whole router. That controller receives the request that was sent for another URL, and reads what it needs of its own URL from the URL it receives.

## Considered Options

- **Nesting read from the path** (the first part is one view, each further part a view inside it): forces a detail view to be drawn inside the list's view, which is the app's choice to make.
- **A URL that gives its `up` link itself**: it could do so only from the pieces of its path, which is nesting read from the path again. `/appointments/3` holds no doctor: only the appointment knows its doctor.
- **A tree declared top-down in one place**: a URL would depend on where it was mounted, and could not print itself ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)).
- **An `up` that every state must give**: no link can be required of a resource but the URL it is found at. Its state decides the others, `up` included.
- **The way up known to the compiler**, with the URL type of an `up` in the type of what gives it: whether there is an `up` depends on the state, so the library asks for it while the app runs anyway. It takes a type that says there is no `up`, allows one URL type for each `up`, and refuses a URL type on its own way up.
- **A way up that leads back to itself found by remembering its URLs**: the limit on the views drawn one inside another already stops it, and a way up that long is wrong whether it repeats or not.
- **A view with an outlet as a second trait, or a second function of a view**: what a view draws around its outlet is the same whether a view is inside it or not, and it would be written or called twice.
- **The head drawn as HTML by each view**: the title is the one piece of the head every view has, and text is enough for it. What else a head holds, such as a canonical link, gets a way of its own when an app needs it.
- **A view that draws what is around it**: the same view could not be shown in two containers, such as a wide screen and a narrow one.
