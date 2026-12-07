use std::fmt;

/// A list of at least one item that a `const` can build, which a `Vec` cannot be: its last
/// item, and the list of the items added before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ConstList<Item: 'static> {
    pub(crate) last: Item,
    pub(crate) before: Option<&'static ConstList<Item>>,
}

impl<Item: Copy> ConstList<Item> {
    pub(crate) fn last_first(self) -> impl Iterator<Item = Item> {
        std::iter::successors(Some(self), |list| list.before.copied()).map(|list| list.last)
    }

    pub(crate) fn write_each_in_the_order_added(
        &self,
        write: &mut impl FnMut(Item) -> fmt::Result,
    ) -> fmt::Result {
        if let Some(before) = self.before {
            before.write_each_in_the_order_added(write)?;
        }
        write(self.last)
    }
}
