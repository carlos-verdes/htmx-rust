use crate::Html;

/// What draws the resources it holds as HTML: their state and their URLs.
pub trait View {
    fn draw(&self) -> Html;
}
