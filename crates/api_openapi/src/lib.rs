//! Private OpenAPI builder for this app (`publish = false`).
//!
//! The app describes each API area once, as a [`Resource`] (index/show/store/update/destroy on a
//! website or admin side, plus custom [`Operation`]s) or a plain [`Module`]. [`Api::document`]
//! expands that into an OpenAPI 3.1 document: one operation per HTTP method, parameters, request
//! bodies, success envelopes and error responses.
//!
//! The crate knows nothing about Laravel: no `laravel-rust`, no route table. The app supplies its
//! envelopes ([`Envelopes`]), its error shapes ([`ErrorPolicy`]) and its permissions
//! ([`PermissionDoc`]). Its tests compare the result with `laravel route:list` and real responses.

mod generate;
mod resource;

pub use generate::{Api, Envelopes, ErrorDoc, ErrorPolicy, SecurityDoc, properties, resource_schema, typed};
pub use resource::{Action, Resource, Side};

/// The JSON type of a field or parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Integer,
    String,
    Boolean,
    DateTime,
    /// An uploaded file (`string` + `format: binary` in OpenAPI).
    Binary,
    /// One of the listed strings.
    Enum(&'static [&'static str]),
    /// May also be `null`.
    Nullable(&'static Kind),
    ArrayOf(&'static Kind),
    /// A free-form object.
    Object,
}

/// Where a parameter is sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    Query,
    Header,
    Path,
}

/// One request parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: &'static str,
    pub location: Location,
    pub kind: Kind,
    pub description: &'static str,
    /// JSON text for typed values (`1`, `true`), plain text for strings.
    pub example: &'static str,
    pub required: bool,
}

impl Param {
    pub const fn query(name: &'static str, kind: Kind, description: &'static str, example: &'static str) -> Self {
        Self {
            name,
            location: Location::Query,
            kind,
            description,
            example,
            required: false,
        }
    }

    pub const fn header(name: &'static str, kind: Kind, description: &'static str, example: &'static str) -> Self {
        Self {
            name,
            location: Location::Header,
            kind,
            description,
            example,
            required: false,
        }
    }

    /// Path parameters are always required.
    pub const fn path(name: &'static str, kind: Kind, description: &'static str, example: &'static str) -> Self {
        Self {
            name,
            location: Location::Path,
            kind,
            description,
            example,
            required: true,
        }
    }
}

/// A resource's serialized group, AromaCare's `SerializedGroup::List|Details`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    List,
    Details,
}

/// One field of a response object.
#[derive(Clone, Copy, Debug)]
pub struct Property {
    pub name: &'static str,
    pub kind: Kind,
    pub example: &'static str,
    /// `Some(group)` when the field appears only in that group.
    pub only: Option<Group>,
}

/// One response object, AromaCare's `Docs/Schemas/*Schema.php`.
#[derive(Clone, Copy, Debug)]
pub struct Schema {
    pub name: &'static str,
    pub description: &'static str,
    pub properties: &'static [Property],
}

impl Schema {
    pub fn property_names(&self) -> Vec<&'static str> {
        self.properties.iter().map(|property| property.name).collect()
    }

    /// The fields rendered for a group.
    pub fn fields(&self, group: Group) -> impl Iterator<Item = &'static Property> {
        self.properties
            .iter()
            .filter(move |property| property.only.is_none_or(|only| only == group))
    }

    /// Whether List and Details render different fields.
    pub fn has_groups(&self) -> bool {
        self.properties.iter().any(|property| property.only.is_some())
    }

    /// `ExampleList` / `ExampleDetails`, or just `Ping` when both groups are the same.
    pub fn component(&self, group: Group) -> String {
        match (self.has_groups(), group) {
            (false, _) => self.name.to_owned(),
            (true, Group::List) => format!("{}List", self.name),
            (true, Group::Details) => format!("{}Details", self.name),
        }
    }
}

/// One field of a request body.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: Kind,
    pub required: bool,
    /// The validation rules in words.
    pub rules: &'static str,
    pub example: &'static str,
}

/// One request body, AromaCare's FormRequest.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub name: &'static str,
    pub description: &'static str,
    pub fields: &'static [Field],
    /// Also accepted as `application/x-www-form-urlencoded` (when the [`Api`] allows forms).
    pub form: bool,
    /// Also accepted as `multipart/form-data` (file uploads).
    pub multipart: bool,
}

/// Every OpenAPI 3 path-item method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Method {
    Get,
    Put,
    Post,
    Delete,
    Options,
    Head,
    Patch,
    Trace,
}

impl Method {
    pub const ALL: [Method; 8] = [
        Self::Get,
        Self::Put,
        Self::Post,
        Self::Delete,
        Self::Options,
        Self::Head,
        Self::Patch,
        Self::Trace,
    ];

    /// Lower case, as OpenAPI path items spell it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "get",
            Self::Put => "put",
            Self::Post => "post",
            Self::Delete => "delete",
            Self::Options => "options",
            Self::Head => "head",
            Self::Patch => "patch",
            Self::Trace => "trace",
        }
    }

    /// Parse `GET`, `get`, … (any case).
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|method| method.as_str().eq_ignore_ascii_case(text))
    }
}

/// Which API an operation belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Website,
    Admin,
}

/// The permission an operation records, for documentation (`x-permission`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionDoc {
    pub name: String,
    pub satisfied_by: Vec<String>,
    pub enforced: bool,
}

/// What a successful call returns.
#[derive(Clone, Copy, Debug)]
pub enum Success {
    /// One record in the app's single-record envelope.
    One {
        status: u16,
        description: &'static str,
        schema: &'static Schema,
        group: Group,
    },
    /// A page of records (List group) in the app's paginated envelope.
    Page { schema: &'static Schema },
    /// The object itself, no envelope.
    Raw { schema: &'static Schema },
    /// A file download.
    File {
        media_type: &'static str,
        description: &'static str,
        disposition: &'static str,
    },
}

/// One endpoint. Several methods (such as `PUT` and `PATCH`) may share one description; the
/// document still gets one operation per method.
#[derive(Clone, Debug)]
pub struct Operation {
    pub methods: Vec<Method>,
    /// The URI as `laravel route:list` shows it, with `{param}` (no `:field`).
    pub path: String,
    /// Unique. Extra methods get `<id>.<method>`.
    pub id: String,
    pub summary: String,
    pub description: String,
    pub area: Area,
    pub permission: Option<PermissionDoc>,
    /// Needs the [`Api::security`] scheme (rendered as the operation's `security`).
    pub authenticated: bool,
    pub params: Vec<Param>,
    pub body: Option<&'static Body>,
    pub success: Success,
}

impl Operation {
    pub fn new(methods: &[Method], path: impl Into<String>, id: impl Into<String>, success: Success) -> Self {
        Self {
            methods: methods.to_vec(),
            path: path.into(),
            id: id.into(),
            summary: String::new(),
            description: String::new(),
            area: Area::Website,
            permission: None,
            authenticated: false,
            params: Vec::new(),
            body: None,
            success,
        }
    }

    pub fn get(path: impl Into<String>, id: impl Into<String>, success: Success) -> Self {
        Self::new(&[Method::Get], path, id, success)
    }

    pub fn post(path: impl Into<String>, id: impl Into<String>, success: Success) -> Self {
        Self::new(&[Method::Post], path, id, success)
    }

    pub fn delete(path: impl Into<String>, id: impl Into<String>, success: Success) -> Self {
        Self::new(&[Method::Delete], path, id, success)
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Put the operation in the admin area, recording a permission. Admin operations need
    /// authentication unless [`Operation::public`] is called after.
    pub fn admin(mut self, permission: Option<PermissionDoc>) -> Self {
        self.area = Area::Admin;
        self.permission = permission;
        self.authenticated = true;
        self
    }

    /// No authentication needed (such as a login route).
    pub fn public(mut self) -> Self {
        self.authenticated = false;
        self
    }

    /// Needs the [`Api::security`] scheme.
    pub fn authenticated(mut self) -> Self {
        self.authenticated = true;
        self
    }

    pub fn params(mut self, params: &[Param]) -> Self {
        self.params.extend_from_slice(params);
        self
    }

    pub fn body(mut self, body: &'static Body) -> Self {
        self.body = Some(body);
        self
    }

    /// Whether the path has a parameter, such as `{example}`.
    pub fn has_path_params(&self) -> bool {
        self.path.contains('{')
    }
}

/// One API area (a tag in Swagger UI). Admin operations are tagged `Admin: <tag>`.
#[derive(Clone, Debug)]
pub struct Module {
    pub tag: &'static str,
    pub description: &'static str,
    pub operations: Vec<Operation>,
}

impl Module {
    pub fn new(tag: &'static str, description: &'static str) -> Self {
        Self {
            tag,
            description,
            operations: Vec::new(),
        }
    }

    pub fn operation(mut self, operation: Operation) -> Self {
        self.operations.push(operation);
        self
    }
}
