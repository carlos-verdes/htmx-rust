# A URL is a type that locates a resource

A URL says where a resource is found; it does not identify it. One appointment is found at `/appointments/{appointment}` and at `/doctors/{doctor}/appointments/{appointment}`: two URLs, one resource. What identifies a resource is the app's concern: a URN is recommended, and the library does not require one.

Each kind of URL is a type that holds everything it needs to print itself, such as `DoctorAppointmentUrl(DoctorUrl, AppointmentUrn)`. The type describes its path once, from typed pieces, and the route, the reading of a request and the printing of a link all come from that one description. A URL that could not be printed does not compile.

URLs belong to resources. A resource is located: it always gives its canonical URL, the preferred one among those it is found at, and it gives its related URLs, each with a relation (`next`, `cancel`), only when its state allows them. `self` is the URL of the request, which a resource cannot know.

## Considered Options

- **A view owns its URL**: a link to a resource could then be printed only by building the view that draws it, and a view that receives resources could not link to them.
- **A path written as text, read and printed with serde**: that a parameter has no field is found when the app starts, by a panic ([ADR 6](0006-production-code-does-not-panic.md)).
- **A macro that checks the path**: a macro may come later as a shorter way to write a URL type, not as what makes it correct.
- **URLs that nest**: the hierarchy of a path is syntax for relative references (RFC 3986) and says nothing about resources. Which view is drawn inside which is said by a link ([ADR 8](0008-the-library-draws-views-inside-one-another.md)).
