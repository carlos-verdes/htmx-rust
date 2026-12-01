# The library draws views inside one another, following the `up` link

A view draws only what goes inside the outlet it is drawn in and knows nothing of what is around it, so one view can be shown in more than one container. Putting views together is the library's work: the view of what a use case returned is drawn in the outlet of the view shown at its `up` link, and so on, to any depth, until there is no `up`: that view is the whole document.

The `up` link is given, like every link, by what the use case returned ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)), an error included. `DoctorAppointmentNotFound { doctor_url, appointment_urn }` gives `doctor_url` as its `up` link just as `DoctorAppointment { doctor_url, appointment_urn }` does, so the views around a failure are known ([ADR 4](0004-a-failure-is-drawn-in-the-place-of-the-view.md)).

## Considered Options

- **Nesting read from the path** (the first part is one view, each further part a view inside it): forces a detail view to be drawn inside the list's view, which is the app's choice to make.
- **A URL that gives its `up` link itself**: it could do so only from the pieces of its path, which is nesting read from the path again. `/appointments/3` holds no doctor: only the appointment knows its doctor.
- **A tree declared top-down in one place**: a URL would depend on where it was mounted, and could not print itself ([ADR 2](0002-a-url-is-a-type-that-locates-a-resource.md)).
- **A view that draws what is around it**: the same view could not be shown in two containers, such as a wide screen and a narrow one.
