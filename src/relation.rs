//! What a URL a resource gives is to that resource, as types: the relations of the
//! [registry of link relations](https://www.iana.org/assignments/link-relations) an app is most
//! likely to give. An app adds its own as types of its own, such as `pub struct Cancel;`.

/// The next one in the series the resource is part of (`next`).
pub struct Next;

/// The previous one in the series the resource is part of (`prev`).
pub struct Previous;

/// The first one of the series the resource is part of (`first`).
pub struct First;

/// The last one of the series the resource is part of (`last`).
pub struct Last;

/// The parent of the resource (`up`).
pub struct Up;
