# A URL is a type that locates a resource

A URL says where a resource is found; it does not identify it. One appointment is found at `/appointments/{appointment}` and at `/doctors/{doctor}/appointments/{appointment}`: two URLs, one resource. What identifies a resource is the app's concern: a URN is recommended, and the library does not require one.

Each kind of URL is a type that holds everything it needs to print itself, such as `DoctorAppointmentUrl(DoctorUrl, AppointmentUrn)`. The type describes its path once, from typed pieces, and the route, the reading of a request and the printing of a link all come from that one description. A URL that could not be printed does not compile.

The type implements `ResourceUrl`: its path, and the two conversions between a URL and the parameters of its path. How its URLs are read and printed is the library's (`ResourceUrlAsText`), and a URL type cannot change it. The type of the path holds the types of its parameters, in order, so a path whose parameters are not the ones the URL type holds, in the same order, does not compile. A path holds up to four parameters, and more when an app needs them; the number of its segments has no limit. The type of a parameter says how it is read from one segment and printed to one (`UrlPathParameter`): it gives and receives plain text, and the library escapes it. A feature of the library only adds types a parameter can have: it changes neither what a URL prints nor which paths read as one.

A segment is never empty, `.` or `..`: a browser removes `.` and `..` from a link before it asks for it (RFC 3986, section 5.2.4), and reads a link that starts with an empty segment as a link to another site. A URL type whose path holds such a text does not compile once a URL of it is printed, read or routed, and a path that holds one where a parameter goes reads as no URL. A parameter that gives one is printed as `%FF`, a segment that reads as no URL: printing cannot fail, and the link finds nothing where it would have found something else.

The app names the URL types it answers and the library builds the `axum::Router` from them, so a path is written once, at its type. What the app gets back is a normal `axum::Router<S>`: the library wraps nothing.

The library decides neither precedence nor exclusivity between routes: the web framework does. What the library knows will not work it says itself, as early as it can: by the compiler first, else when the app builds its router, and only then while a request is served. Two routes at one place, which axum refuses, are an error the app receives when it builds its router, with the two URL types and the lines that added them.

A URL has one spelling, the one its type prints. A request that reaches a URL type with a path that reads as a URL of it and is written another way, such as `/doctors/007`, is answered `308` to the printed one by the library, before the controller; one whose path does not read as a URL of it is answered `404`. Which requests reach a URL type is the framework's matching: axum compares a text segment as it is written, so `/%64octors/7` reads as a doctor's URL and still gets axum's own `404`. Whether a path is a URL of a type, and whether it is the spelling that URL prints, are answered by the URL type alone, with no web server.

URLs belong to resources. A resource is located: it always gives its canonical URL, the preferred one among those it is found at, and it gives its related URLs, each with a relation (`next`, `cancel`), only when its state allows them. `self` is the URL of the request, which a resource cannot know. What a use case returns on success is a `Resource`, the trait that gives the canonical URL, or the app does not compile. A relation is a type, one of the library's (`Next`, `Up`) or one of the app's (`Cancel`), and what a use case returns, an error included, gives the URL of a relation through `RelatedUrl`: asking it for a relation it does not have does not compile.

How the URLs of a resource are shown is presentation: the view draws them. The library writes a URL in an answer only as the `Location` its status needs.

## Considered Options

- **A view owns its URL**: a link to a resource could then be printed only by building the view that draws it, and a view that receives resources could not link to them.
- **A path written as text, read and printed with serde**: that a parameter has no field is found when the app starts, by a panic ([ADR 6](0006-production-code-does-not-panic.md)).
- **The path as text, with `Display` and `TryFrom` written by hand for each URL type**: three descriptions of one path, which can disagree.
- **Any type with `Display` and `FromStr` as the type of a parameter**: a URN would print whole (`/doctors/urn:doctor:7`) where the path already says `doctors`, and the library could not say otherwise for the types of one crate, because Rust refuses a second implementation for all of them.
- **A feature that changes what a parameter prints or reads**: Cargo turns a feature on for the whole build, so one crate's choice would change every link of the app, and every path it answers.
- **A macro that checks the path**: a macro may come later as a shorter way to write a URL type, not as what makes it correct.
- **A standard URL type that every URL type converts into**: `url::Url` holds only absolute URLs, and a URL type knows no scheme and no host; `http::Uri` is built from text and checked while the app runs, once for every link printed.
- **The app adds each URL type to its own router**, with `Router::route`: the path is written a second time, and axum panics when two routes are at one place.
- **A rule of the library for two routes that one request reaches**, such as the first one added answers, or the two are an error: the library should only make sure it answers the requests it is meant to answer, and a rule of its own would contradict the framework under it, or the next one it is used with.
- **Another spelling answered as the printed one, with `200`**: one page at two addresses, and nothing tells whoever wrote the link which one is right.
- **Another spelling answered `404`**: a link written by hand gets no hint of the right one. A switch for it may come when an app needs it.
- **A related URL as a plain field of the resource**: the relation would be only the name of a field, nothing could be written once for every resource with a `next`, and the library, which reads `up` ([ADR 8](0008-the-library-draws-views-inside-one-another.md)), would receive a related URL in a second way.
- **One function that receives the relation as text and gives the URL type its caller names**: a resource holds a URL of one type and cannot give another, and a relation it does not have would be found only while the app runs.
- **A `Link` header with `rel="canonical"`, sent by the library** when the URL of the request is not the canonical one: the content at the target of that relation must be the same or more (RFC 6596, section 3), and an appointment drawn inside its doctor shows more than the appointment alone. Only the app knows which of the two it draws.
- **URLs that nest**: the hierarchy of a path is syntax for relative references (RFC 3986) and says nothing about resources. Which view is drawn inside which is said by a link ([ADR 8](0008-the-library-draws-views-inside-one-another.md)).
