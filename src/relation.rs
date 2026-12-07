//! What a related URL is to what gives it, as types: the relations of the
//! [registry of link relations](https://www.iana.org/assignments/link-relations) an app is most
//! likely to give. An app adds its own as types of its own, such as `pub struct Cancel;`.

/// The next one in the series the resource is part of (`next`).
#[derive(Clone, Copy, Debug)]
pub struct Next;

/// The previous one in the series the resource is part of (`prev`).
#[derive(Clone, Copy, Debug)]
pub struct Previous;

/// The first one of the series the resource is part of (`first`).
#[derive(Clone, Copy, Debug)]
pub struct First;

/// The last one of the series the resource is part of (`last`).
#[derive(Clone, Copy, Debug)]
pub struct Last;

/// The parent of what gives it (`up`).
#[derive(Clone, Copy, Debug)]
pub struct Up;
