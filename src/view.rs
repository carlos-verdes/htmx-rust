use crate::Html;

/// What draws the resources it holds as HTML: their state and their URLs. It draws only what
/// goes inside the outlet it is drawn in, and knows nothing of the views around it.
pub trait View {
    /// Its head: what the view adds to the `<head>` of the document it is drawn in, such as its
    /// title and its canonical link.
    fn draw_head(&self) -> Html;

    fn draw(&self) -> Html;
}

/// A view with an outlet: the one place in it where another view is drawn.
///
/// [`View::draw`] draws it with nothing in its outlet, and
/// [`draw_around`](ViewWithOutlet::draw_around) with a view there.
///
/// ```
/// use htmx_rust::{DrawnInside, Html, View, ViewWithOutlet};
///
/// pub struct HomeView;
///
/// impl View for HomeView {
///     fn draw_head(&self) -> Html {
///         Html::trusted("<title>Seaside</title>")
///     }
///
///     fn draw(&self) -> Html {
///         Html::trusted("<html><head><title>Seaside</title></head><body>Welcome</body></html>")
///     }
/// }
///
/// impl ViewWithOutlet for HomeView {
///     fn draw_around(&self, drawn_inside: &DrawnInside) -> Html {
///         Html::trusted(format!(
///             "<html><head>{}</head><body><main>{}</main></body></html>",
///             drawn_inside.head_of_innermost_view.as_str(),
///             drawn_inside.content.as_str()
///         ))
///     }
/// }
///
/// let doctors = DrawnInside {
///     head_of_innermost_view: Html::trusted("<title>Doctors</title>"),
///     content: Html::trusted("<h1>Doctors</h1>"),
/// };
/// assert_eq!(
///     HomeView.draw_around(&doctors).as_str(),
///     "<html><head><title>Doctors</title></head><body><main><h1>Doctors</h1></main></body></html>"
/// );
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` is a view with no outlet",
    note = "a view that another one is drawn inside implements `ViewWithOutlet`"
)]
pub trait ViewWithOutlet: View {
    fn draw_around(&self, drawn_inside: &DrawnInside) -> Html;
}

/// What the library draws inside a view with an outlet, which draws itself around it: the
/// content goes in its outlet, and the head in the `<head>` of the document, by the view that
/// draws one.
pub struct DrawnInside {
    pub head_of_innermost_view: Html,
    pub content: Html,
}
