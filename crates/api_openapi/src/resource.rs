//! The resource builder, the documentation side of AromaCare's dynamic `ApiController`
//! (`baseIndex`, `baseShow`, `baseStore`, `baseUpdate`, `baseDestroy`).

use crate::{Area, Body, Group, Kind, Method, Module, Operation, Param, PermissionDoc, Schema, Success};

/// A standard resource action, the same set as Laravel's `resource!` routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// `GET {prefix}/{name}`
    Index,
    /// `GET {prefix}/{name}/{param}`
    Show,
    /// `POST {prefix}/{name}`
    Store,
    /// `PUT|PATCH {prefix}/{name}/{param}`
    Update,
    /// `DELETE {prefix}/{name}/{param}`
    Destroy,
}

impl Action {
    pub const ALL: [Action; 5] = [Self::Index, Self::Show, Self::Store, Self::Update, Self::Destroy];

    fn as_str(self) -> &'static str {
        match self {
            Self::Index => "index",
            Self::Show => "show",
            Self::Store => "store",
            Self::Update => "update",
            Self::Destroy => "destroy",
        }
    }
}

/// One side of a resource: the website API or the admin API.
#[derive(Clone, Debug)]
pub struct Side {
    area: Area,
    prefix: &'static str,
    id_prefix: &'static str,
    schema: &'static Schema,
    actions: Vec<Action>,
    list_params: Vec<Param>,
    item_params: Vec<Param>,
    store: Option<&'static Body>,
    update: Option<&'static Body>,
    permission: Option<fn(Action) -> Option<PermissionDoc>>,
    notes: Vec<(Action, &'static str)>,
}

impl Side {
    /// Public routes under `prefix` (such as `/api`), rendered with `schema`.
    pub fn website(prefix: &'static str, schema: &'static Schema) -> Self {
        Self::new(Area::Website, prefix, "", schema)
    }

    /// Admin routes under `prefix` (such as `/api/admin`); operation ids start with `admin.`.
    pub fn admin(prefix: &'static str, schema: &'static Schema) -> Self {
        Self::new(Area::Admin, prefix, "admin.", schema)
    }

    fn new(area: Area, prefix: &'static str, id_prefix: &'static str, schema: &'static Schema) -> Self {
        Self {
            area,
            prefix,
            id_prefix,
            schema,
            actions: Vec::new(),
            list_params: Vec::new(),
            item_params: Vec::new(),
            store: None,
            update: None,
            permission: None,
            notes: Vec::new(),
        }
    }

    /// Which of index/show/store/update/destroy this side routes.
    pub fn actions(mut self, actions: &[Action]) -> Self {
        self.actions = actions.to_vec();
        self
    }

    /// Query and header parameters of `index` (filters, paging, sort).
    pub fn list_params(mut self, params: &[Param]) -> Self {
        self.list_params.extend_from_slice(params);
        self
    }

    /// Extra parameters of show/update/destroy, besides the key.
    pub fn item_params(mut self, params: &[Param]) -> Self {
        self.item_params.extend_from_slice(params);
        self
    }

    pub fn store(mut self, body: &'static Body) -> Self {
        self.store = Some(body);
        self
    }

    pub fn update(mut self, body: &'static Body) -> Self {
        self.update = Some(body);
        self
    }

    /// The permission each action records (admin side).
    pub fn permissions(mut self, permission: fn(Action) -> Option<PermissionDoc>) -> Self {
        self.permission = Some(permission);
        self
    }

    /// Add a sentence to one action's description.
    pub fn note(mut self, action: Action, note: &'static str) -> Self {
        self.notes.push((action, note));
        self
    }
}

/// One resource, declared once, expanded into every route's operation.
#[derive(Clone, Debug)]
pub struct Resource {
    name: &'static str,
    label: &'static str,
    tag: &'static str,
    description: &'static str,
    key: Param,
    sides: Vec<Side>,
    extra: Vec<Operation>,
}

impl Resource {
    /// `name` is the URI segment (`examples`), `param` the route parameter (`example`).
    pub fn new(name: &'static str, param: &'static str) -> Self {
        Self {
            name,
            label: param,
            tag: name,
            description: "",
            key: Param::path(param, Kind::Integer, "Record id.", "1"),
            sides: Vec::new(),
            extra: Vec::new(),
        }
    }

    pub fn tag(mut self, tag: &'static str, description: &'static str) -> Self {
        self.tag = tag;
        self.description = description;
        self
    }

    /// Describe the route key (default: integer id).
    pub fn key(mut self, kind: Kind, description: &'static str, example: &'static str) -> Self {
        self.key = Param::path(self.key.name, kind, description, example);
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.sides.push(side);
        self
    }

    /// A custom operation (slug lookup, export, bulk delete, …).
    pub fn operation(mut self, operation: Operation) -> Self {
        self.extra.push(operation);
        self
    }

    pub fn into_module(self) -> Module {
        let mut module = Module::new(self.tag, self.description);

        for side in &self.sides {
            for action in &side.actions {
                module.operations.push(self.expand(side, *action));
            }
        }

        module.operations.extend(self.extra);
        module
    }

    fn expand(&self, side: &Side, action: Action) -> Operation {
        let collection = format!("{}/{}", side.prefix, self.name);
        let item = format!("{collection}/{{{}}}", self.key.name);
        let id = format!("{}{}.{}", side.id_prefix, self.name, action.as_str());
        let label = self.label;
        let details = |status, description| Success::One {
            status,
            description,
            schema: side.schema,
            group: Group::Details,
        };

        let mut operation = match action {
            Action::Index => Operation::new(&[Method::Get], collection, id, Success::Page { schema: side.schema })
                .summary(format!("List {}", self.name))
                .description("List group, one page.")
                .params(&side.list_params),
            Action::Show => Operation::new(&[Method::Get], item, id, details(200, "The record."))
                .summary(format!("Show one {label}"))
                .description("Details group.")
                .params(&[self.key])
                .params(&side.item_params),
            Action::Store => Operation::new(&[Method::Post], collection, id, details(201, "Created."))
                .summary(format!("Create one {label}"))
                .description("Returns the created record (Details group)."),
            Action::Update => Operation::new(&[Method::Put, Method::Patch], item, id, details(200, "Updated."))
                .summary(format!("Update one {label}"))
                .description("Send only the fields to change; `PUT` and `PATCH` behave the same.")
                .params(&[self.key])
                .params(&side.item_params),
            Action::Destroy => Operation::new(&[Method::Delete], item, id, details(200, "Deleted."))
                .summary(format!("Delete one {label}"))
                .description("Returns the deleted record (Details group).")
                .params(&[self.key])
                .params(&side.item_params),
        };

        operation.body = match action {
            Action::Store => side.store,
            Action::Update => side.update,
            _ => None,
        };

        for (noted, note) in &side.notes {
            if *noted == action {
                operation.description = format!("{} {note}", operation.description);
            }
        }

        if side.area == Area::Admin {
            operation = operation.admin(side.permission.and_then(|permission| permission(action)));
        }

        operation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THING: Schema = Schema {
        name: "Thing",
        description: "",
        properties: &[],
    };
    const BODY: Body = Body {
        name: "ThingBody",
        description: "",
        fields: &[],
        form: true,
        multipart: false,
    };

    #[test]
    fn a_full_admin_side_expands_to_every_resource_route() {
        let module = Resource::new("things", "thing")
            .side(
                Side::admin("/api/admin", &THING)
                    .actions(&Action::ALL)
                    .store(&BODY)
                    .update(&BODY),
            )
            .into_module();

        let routes: Vec<(Vec<Method>, &str)> = module
            .operations
            .iter()
            .map(|op| (op.methods.clone(), op.path.as_str()))
            .collect();

        assert_eq!(
            routes,
            [
                (vec![Method::Get], "/api/admin/things"),
                (vec![Method::Get], "/api/admin/things/{thing}"),
                (vec![Method::Post], "/api/admin/things"),
                (vec![Method::Put, Method::Patch], "/api/admin/things/{thing}"),
                (vec![Method::Delete], "/api/admin/things/{thing}"),
            ]
        );
        assert!(module.operations.iter().all(|op| op.area == Area::Admin));
        assert_eq!(module.operations[2].body.map(|b| b.name), Some("ThingBody"));
        assert_eq!(module.operations[3].id, "admin.things.update");
    }

    #[test]
    fn methods_parse_in_any_case() {
        assert_eq!(Method::parse("PATCH"), Some(Method::Patch));
        assert_eq!(Method::parse("head"), Some(Method::Head));
        assert_eq!(Method::parse("CONNECT"), None);
    }
}
