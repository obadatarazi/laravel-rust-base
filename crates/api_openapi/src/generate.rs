//! [`Api`]: modules in, OpenAPI 3.1 JSON out.

use serde_json::{Map, Value, json};

use crate::{Area, Body, Group, Kind, Location, Method, Module, Operation, Param, Property, Schema, Success};

/// How the app wraps successful JSON. Each function gets a `$ref` and returns a schema.
#[derive(Clone, Copy, Debug)]
pub struct Envelopes {
    /// One record, such as `{success, message, data}`.
    pub one: fn(data: Value) -> Value,
    /// A page, such as `{success, statusCode, pagination{…, items}}`.
    pub page: fn(item: Value) -> Value,
}

/// One error response the app really returns, emitted under `components.responses`.
#[derive(Clone, Debug)]
pub struct ErrorDoc {
    pub key: &'static str,
    pub status: u16,
    pub description: &'static str,
    /// A name from [`ErrorPolicy::schemas`].
    pub schema: &'static str,
    pub example: Value,
}

/// The app's error shapes and which errors each operation can return.
#[derive(Clone, Debug)]
pub struct ErrorPolicy {
    /// Error body schemas, emitted under `components.schemas`.
    pub schemas: Vec<(&'static str, Value)>,
    /// Every documented error response (also those no operation lists, such as 405).
    pub responses: Vec<ErrorDoc>,
    /// The [`ErrorDoc::key`]s an operation can return.
    pub rule: fn(&Operation) -> Vec<&'static str>,
}

/// How authenticated operations prove who they are, emitted under
/// `components.securitySchemes.<name>` and required by every [`Operation::authenticated`]
/// operation. Only document a scheme the app really checks.
#[derive(Clone, Debug)]
pub struct SecurityDoc {
    pub name: &'static str,
    /// An OpenAPI Security Scheme Object, such as `{"type": "http", "scheme": "bearer"}`.
    pub scheme: Value,
}

/// The whole API description.
#[derive(Clone, Debug)]
pub struct Api {
    pub title: String,
    pub version: String,
    pub description: String,
    /// Shared parameters, emitted once under `components.parameters` and `$ref`-ed.
    pub shared_params: Vec<Param>,
    /// Parameters every operation accepts, such as a language header that a middleware reads on
    /// every route. Appended after an operation's own parameters (never twice).
    pub common_params: Vec<Param>,
    /// Response headers every response carries, as `(name, description)`, such as
    /// `Content-Language`. Documented on each success response and each error response.
    pub common_headers: Vec<(&'static str, &'static str)>,
    pub envelopes: Envelopes,
    pub errors: ErrorPolicy,
    /// The router answers `HEAD` on every `GET` route, so document a `head` operation for each.
    pub get_answers_head: bool,
    /// Bodies marked `form` are also documented as `application/x-www-form-urlencoded`.
    /// Bodies marked `multipart` are also documented as `multipart/form-data`.
    pub form_bodies: bool,
    /// Appended to admin tag and operation descriptions (such as how admin access works).
    pub admin_note: String,
    /// The scheme authenticated operations need; `None` documents no authentication at all.
    pub security: Option<SecurityDoc>,
    pub modules: Vec<Module>,
}

impl Api {
    /// Every documented `(method, path)`, one per OpenAPI operation, `HEAD` included.
    pub fn routes(&self) -> Vec<(Method, String)> {
        self.operations()
            .map(|(method, _, operation)| (method, operation.path.clone()))
            .collect()
    }

    /// `(method, operation id, operation)` for every OpenAPI operation.
    pub fn operations(&self) -> impl Iterator<Item = (Method, String, &Operation)> {
        self.modules
            .iter()
            .flat_map(|module| &module.operations)
            .flat_map(move |operation| {
                let mut methods: Vec<(Method, String)> = operation
                    .methods
                    .iter()
                    .enumerate()
                    .map(|(index, method)| match index {
                        0 => (*method, operation.id.clone()),
                        _ => (*method, format!("{}.{}", operation.id, method.as_str())),
                    })
                    .collect();

                if self.get_answers_head
                    && operation.methods.contains(&Method::Get)
                    && !operation.methods.contains(&Method::Head)
                {
                    methods.push((Method::Head, format!("{}.head", operation.id)));
                }

                methods.into_iter().map(move |(method, id)| (method, id, operation))
            })
    }

    /// An operation's parameters as documented: its own, then [`Api::common_params`].
    pub fn params_of(&self, operation: &Operation) -> Vec<Param> {
        let mut params = operation.params.clone();

        for param in &self.common_params {
            if !params
                .iter()
                .any(|own| own.name == param.name && own.location == param.location)
            {
                params.push(*param);
            }
        }

        params
    }

    fn headers(&self) -> Option<Value> {
        if self.common_headers.is_empty() {
            return None;
        }

        Some(Value::Object(
            self.common_headers
                .iter()
                .map(|(name, description)| {
                    (
                        (*name).to_owned(),
                        json!({ "description": description, "schema": { "type": "string" } }),
                    )
                })
                .collect(),
        ))
    }

    /// The OpenAPI 3.1 document.
    pub fn document(&self) -> Value {
        let mut tags = Vec::new();
        let mut schemas = Map::new();
        let mut paths = Map::new();

        for module in &self.modules {
            for area in [Area::Website, Area::Admin] {
                if module.operations.iter().any(|operation| operation.area == area) {
                    tags.push(json!({
                        "name": tag(module, area),
                        "description": match area {
                            Area::Website => module.description.to_owned(),
                            Area::Admin => format!("{} {}", module.description, self.admin_note),
                        },
                    }));
                }
            }

            for operation in &module.operations {
                self.collect_schemas(operation, &mut schemas);
            }
        }

        for (method, id, operation) in self.operations() {
            let module = self
                .modules
                .iter()
                .find(|module| {
                    module
                        .operations
                        .iter()
                        .any(|candidate| std::ptr::eq(candidate, operation))
                })
                .expect("operations come from modules");

            paths
                .entry(operation.path.clone())
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .expect("path items are objects")
                .insert(
                    method.as_str().to_owned(),
                    self.operation(module, operation, method, id),
                );
        }

        for (name, schema) in &self.errors.schemas {
            schemas.insert((*name).to_owned(), schema.clone());
        }

        let responses: Map<String, Value> = self
            .errors
            .responses
            .iter()
            .map(|error| {
                let mut response = json!({
                    "description": format!("{} {}", error.status, error.description),
                    "content": { "application/json": {
                        "schema": schema_ref(error.schema),
                        "example": error.example,
                    } },
                });

                if let Some(headers) = self.headers() {
                    response["headers"] = headers;
                }

                (error.key.to_owned(), response)
            })
            .collect();

        let mut document = json!({
            "openapi": "3.1.0",
            "info": { "title": self.title, "version": self.version, "description": self.description },
            "servers": [{ "url": "/", "description": "This server" }],
            "tags": tags,
            "paths": paths,
            "components": {
                "parameters": self.shared_params.iter().map(|p| (p.name.to_owned(), parameter(p))).collect::<Map<_, _>>(),
                "schemas": schemas,
                "responses": responses,
            },
        });

        if let Some(security) = &self.security {
            document["components"]["securitySchemes"] = json!({ security.name: security.scheme });
        }

        document
    }

    fn operation(&self, module: &Module, operation: &Operation, method: Method, id: String) -> Value {
        let mut description = operation.description.clone();
        let mut object = Map::new();

        if operation.area == Area::Admin {
            description.push_str(&format!("\n\n{}", self.admin_note));
        }

        if let Some(permission) = &operation.permission {
            description.push_str(&match permission.enforced {
                true => format!(
                    " Requires permission `{}` (any of: {}); 403 without it.",
                    permission.name,
                    permission.satisfied_by.join(", "),
                ),
                false => format!(
                    " Records permission `{}` (any of: {}); **not enforced yet**.",
                    permission.name,
                    permission.satisfied_by.join(", "),
                ),
            });
            object.insert(
                "x-permission".into(),
                json!({
                    "name": permission.name,
                    "satisfiedBy": permission.satisfied_by,
                    "enforced": permission.enforced,
                }),
            );
        }

        if method == Method::Head {
            description = format!("Same as `GET`, headers only (no body).\n\n{description}");
        }

        object.insert("tags".into(), json!([tag(module, operation.area)]));
        object.insert("summary".into(), json!(operation.summary));
        object.insert("description".into(), json!(description));
        object.insert("operationId".into(), json!(id));

        if let Some(security) = self.security.as_ref().filter(|_| operation.authenticated) {
            object.insert("security".into(), json!([{ security.name: [] }]));
        }

        let params = self.params_of(operation);
        if !params.is_empty() {
            let params: Vec<Value> = params.iter().map(|p| self.parameter_use(p)).collect();
            object.insert("parameters".into(), json!(params));
        }

        if let Some(body) = operation.body.filter(|_| method != Method::Head) {
            let mut content = Map::new();
            content.insert("application/json".into(), json!({ "schema": schema_ref(body.name) }));

            if self.form_bodies && body.form {
                content.insert(
                    "application/x-www-form-urlencoded".into(),
                    json!({ "schema": schema_ref(body.name) }),
                );
            }

            if body.multipart {
                content.insert("multipart/form-data".into(), json!({ "schema": schema_ref(body.name) }));
            }

            object.insert("requestBody".into(), json!({ "required": true, "content": content }));
        }

        object.insert("responses".into(), self.responses(operation, method));

        Value::Object(object)
    }

    fn responses(&self, operation: &Operation, method: Method) -> Value {
        let mut responses = Map::new();
        let head = method == Method::Head;

        let (status, description, content) = match operation.success {
            Success::One {
                status,
                description,
                schema,
                group,
            } => {
                let name = format!("{}Response", schema.component(group));
                (
                    status,
                    description.to_owned(),
                    json!({ "application/json": { "schema": schema_ref(&name) } }),
                )
            }
            Success::Page { schema } => {
                let name = format!("{}Page", schema.component(Group::List));
                (
                    200,
                    "One page, List group.".to_owned(),
                    json!({ "application/json": { "schema": schema_ref(&name) } }),
                )
            }
            Success::Raw { schema } => (
                200,
                schema.description.to_owned(),
                json!({ "application/json": { "schema": schema_ref(&schema.component(Group::Details)) } }),
            ),
            Success::File {
                media_type,
                description,
                ..
            } => (
                200,
                description.to_owned(),
                json!({ media_type: { "schema": { "type": "string" } } }),
            ),
        };

        let mut success = json!({ "description": description });

        if let Some(headers) = self.headers() {
            success["headers"] = headers;
        }

        if let Success::File { disposition, .. } = operation.success {
            success["headers"]["Content-Disposition"] = json!({
                "description": disposition,
                "schema": { "type": "string" },
            });
        }

        if !head {
            success["content"] = content;
        }

        responses.insert(status.to_string(), success);

        for key in (self.errors.rule)(operation) {
            let error = self
                .errors
                .responses
                .iter()
                .find(|error| error.key == key)
                .unwrap_or_else(|| panic!("error `{key}` is not in ErrorPolicy::responses"));

            let response = match head {
                true => json!({ "description": format!("{} (headers only)", error.description) }),
                false => json!({ "$ref": format!("#/components/responses/{}", error.key) }),
            };

            responses.insert(error.status.to_string(), response);
        }

        Value::Object(responses)
    }

    fn collect_schemas(&self, operation: &Operation, schemas: &mut Map<String, Value>) {
        match operation.success {
            Success::One { schema, group, .. } => {
                let name = schema.component(group);
                schemas.insert(name.clone(), resource_schema(schema, group));
                schemas.insert(format!("{name}Response"), (self.envelopes.one)(schema_ref(&name)));
            }
            Success::Page { schema } => {
                let name = schema.component(Group::List);
                schemas.insert(name.clone(), resource_schema(schema, Group::List));
                schemas.insert(format!("{name}Page"), (self.envelopes.page)(schema_ref(&name)));
            }
            Success::Raw { schema } => {
                schemas.insert(
                    schema.component(Group::Details),
                    resource_schema(schema, Group::Details),
                );
            }
            Success::File { .. } => {}
        }

        if let Some(body) = operation.body {
            schemas.insert(body.name.to_owned(), body_schema(body));
        }
    }

    fn parameter_use(&self, param: &Param) -> Value {
        match self.shared_params.contains(param) {
            true => json!({ "$ref": format!("#/components/parameters/{}", param.name) }),
            false => parameter(param),
        }
    }
}

fn tag(module: &Module, area: Area) -> String {
    match area {
        Area::Website => module.tag.to_owned(),
        Area::Admin => format!("Admin: {}", module.tag),
    }
}

/// A resource in one group. Every listed field is always present (it may be `null`).
pub fn resource_schema(schema: &Schema, group: Group) -> Value {
    let fields: Vec<&Property> = schema.fields(group).collect();

    let note = match (schema.has_groups(), group) {
        (false, _) => "",
        (true, Group::List) => " List group.",
        (true, Group::Details) => " Details group.",
    };

    json!({
        "type": "object",
        "description": format!("{}{note}", schema.description),
        "required": fields.iter().map(|field| field.name).collect::<Vec<_>>(),
        "properties": fields
            .iter()
            .map(|field| (field.name.to_owned(), typed(field.kind, field.example)))
            .collect::<Map<_, _>>(),
    })
}

/// Properties of a plain schema, for envelopes built by the app (such as pagination).
pub fn properties(schema: &Schema) -> Map<String, Value> {
    schema
        .properties
        .iter()
        .map(|field| (field.name.to_owned(), typed(field.kind, field.example)))
        .collect()
}

fn body_schema(body: &Body) -> Value {
    json!({
        "type": "object",
        "description": body.description,
        "required": body.fields.iter().filter(|field| field.required).map(|field| field.name).collect::<Vec<_>>(),
        "properties": body
            .fields
            .iter()
            .map(|field| {
                let mut schema = typed(field.kind, field.example);
                schema["description"] = json!(field.rules);
                (field.name.to_owned(), schema)
            })
            .collect::<Map<_, _>>(),
    })
}

fn parameter(param: &Param) -> Value {
    let location = match param.location {
        Location::Query => "query",
        Location::Header => "header",
        Location::Path => "path",
    };

    json!({
        "name": param.name,
        "in": location,
        "required": param.required,
        "description": param.description,
        "schema": typed(param.kind, param.example),
    })
}

/// The JSON schema of a kind, with an example.
pub fn typed(kind: Kind, example: &str) -> Value {
    let mut schema = kind_schema(kind);
    schema["example"] = example_value(kind, example);
    schema
}

fn kind_schema(kind: Kind) -> Value {
    match kind {
        Kind::Integer => json!({ "type": "integer" }),
        Kind::String => json!({ "type": "string" }),
        Kind::Boolean => json!({ "type": "boolean" }),
        Kind::DateTime => json!({ "type": "string", "format": "date-time" }),
        Kind::Binary => json!({ "type": "string", "format": "binary" }),
        Kind::Enum(values) => json!({ "type": "string", "enum": values }),
        Kind::ArrayOf(item) => json!({ "type": "array", "items": kind_schema(*item) }),
        Kind::Object => json!({ "type": "object" }),
        Kind::Nullable(inner) => {
            let mut schema = kind_schema(*inner);
            let base = schema["type"].clone();
            schema["type"] = json!([base, "null"]);
            schema
        }
    }
}

fn example_value(kind: Kind, example: &str) -> Value {
    match kind {
        Kind::String | Kind::DateTime | Kind::Binary | Kind::Enum(_) => json!(example),
        Kind::Nullable(inner) => example_value(*inner, example),
        _ => serde_json::from_str(example).unwrap_or_else(|_| json!(example)),
    }
}

fn schema_ref(name: &str) -> Value {
    json!({ "$ref": format!("#/components/schemas/{name}") })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Resource, Side};

    const THING: Schema = Schema {
        name: "Thing",
        description: "A thing.",
        properties: &[Property {
            name: "id",
            kind: Kind::Integer,
            example: "1",
            only: None,
        }],
    };

    fn api(get_answers_head: bool) -> Api {
        Api {
            title: "T".into(),
            version: "1".into(),
            description: String::new(),
            shared_params: Vec::new(),
            common_params: Vec::new(),
            common_headers: Vec::new(),
            envelopes: Envelopes {
                one: |data| json!({ "data": data }),
                page: |item| json!({ "items": item }),
            },
            errors: ErrorPolicy {
                schemas: vec![("Error", json!({ "type": "object" }))],
                responses: vec![ErrorDoc {
                    key: "NotFound",
                    status: 404,
                    description: "Missing.",
                    schema: "Error",
                    example: json!({}),
                }],
                rule: |operation| {
                    if operation.has_path_params() {
                        vec!["NotFound"]
                    } else {
                        vec![]
                    }
                },
            },
            get_answers_head,
            form_bodies: false,
            admin_note: String::new(),
            security: None,
            modules: vec![
                Resource::new("things", "thing")
                    .side(Side::website("/api", &THING).actions(&[Action::Index, Action::Show, Action::Update]))
                    .into_module(),
            ],
        }
    }

    #[test]
    fn one_operation_per_method_with_head_for_get() {
        let document = api(true).document();
        let item = &document["paths"]["/api/things/{thing}"];

        for method in ["get", "head", "put", "patch"] {
            assert!(item.get(method).is_some(), "{method} missing");
        }
        assert_eq!(item["patch"]["operationId"], "things.update.patch");
        assert_eq!(item["head"]["operationId"], "things.show.head");
        assert!(item["head"]["responses"]["200"].get("content").is_none());
        assert_eq!(
            item["get"]["responses"]["404"]["$ref"],
            "#/components/responses/NotFound"
        );
    }

    #[test]
    fn head_is_left_out_when_the_router_does_not_answer_it() {
        let document = api(false).document();

        assert!(document["paths"]["/api/things"].get("head").is_none());
    }

    #[test]
    fn envelopes_come_from_the_app() {
        let document = api(true).document();

        assert_eq!(
            document["components"]["schemas"]["ThingPage"],
            json!({ "items": { "$ref": "#/components/schemas/Thing" } })
        );
    }

    #[test]
    fn common_params_and_headers_reach_every_operation_once() {
        const LANG: Param = Param::header("x-locale", Kind::Enum(&["en", "ar"]), "Language.", "en");

        let mut api = api(true);
        api.common_params = vec![LANG];
        api.common_headers = vec![("Content-Language", "The language of the response.")];
        api.modules[0].operations[1].params.push(LANG);

        let document = api.document();

        for (method, path) in [
            ("get", "/api/things"),
            ("get", "/api/things/{thing}"),
            ("patch", "/api/things/{thing}"),
        ] {
            let names: Vec<&Value> = document["paths"][path][method]["parameters"]
                .as_array()
                .unwrap()
                .iter()
                .map(|param| &param["name"])
                .filter(|name| *name == "x-locale")
                .collect();
            assert_eq!(names.len(), 1, "{method} {path}");
            assert!(document["paths"][path][method]["responses"]["200"]["headers"]["Content-Language"].is_object());
        }

        assert!(document["components"]["responses"]["NotFound"]["headers"]["Content-Language"].is_object());
    }

    #[test]
    fn authenticated_operations_require_the_security_scheme() {
        let mut api = api(true);
        api.security = Some(SecurityDoc {
            name: "bearerAuth",
            scheme: json!({ "type": "http", "scheme": "bearer" }),
        });
        api.modules.push(
            Module::new("Auth", "Sign in.")
                .operation(
                    Operation::post("/api/admin/login", "admin.login", Success::Raw { schema: &THING })
                        .admin(None)
                        .public(),
                )
                .operation(Operation::get("/api/admin/me", "admin.me", Success::Raw { schema: &THING }).admin(None)),
        );

        let document = api.document();

        assert_eq!(
            document["components"]["securitySchemes"]["bearerAuth"]["scheme"],
            "bearer"
        );
        assert_eq!(
            document["paths"]["/api/admin/me"]["get"]["security"],
            json!([{ "bearerAuth": [] }])
        );
        assert_eq!(
            document["paths"]["/api/admin/me"]["head"]["security"],
            json!([{ "bearerAuth": [] }])
        );
        assert!(document["paths"]["/api/admin/login"]["post"].get("security").is_none());
        assert!(document["paths"]["/api/things"]["get"].get("security").is_none());
    }

    #[test]
    fn no_security_scheme_documents_no_authentication() {
        let mut api = api(true);
        api.modules[0].operations[0].authenticated = true;

        let document = api.document();

        assert!(document["components"].get("securitySchemes").is_none());
        assert!(document["paths"]["/api/things"]["get"].get("security").is_none());
    }
}
