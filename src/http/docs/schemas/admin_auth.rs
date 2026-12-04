use api_openapi::{Body, Field, Kind, Property, Schema};

const fn field(name: &'static str, kind: Kind, example: &'static str) -> Property {
    Property {
        name,
        kind,
        example,
        only: None,
    }
}

const STR: Kind = Kind::String;
const OPT_STR: Kind = Kind::Nullable(&Kind::String);
const OPT_DT: Kind = Kind::Nullable(&Kind::DateTime);

/// Mirrors `crate::http::resources::AdminUserResource`.
pub const ADMIN_USER: Schema = Schema {
    name: "AdminUser",
    description: "An admin with their role codes, permissions, and 2FA status.",
    properties: &[
        field("id", Kind::Integer, "1"),
        field("name", Kind::String, "Admin"),
        field("email", Kind::String, "admin@example.com"),
        field("isAdmin", Kind::Boolean, "true"),
        field("active", Kind::Boolean, "true"),
        field("twoFactorEnabled", Kind::Boolean, "false"),
        field("roles", Kind::ArrayOf(&Kind::String), r#"["SUPER_ADMIN"]"#),
        field(
            "permissions",
            Kind::ArrayOf(&Kind::String),
            r#"["MANAGE_EXAMPLE", "PERMISSION_SHOW_EXAMPLE"]"#,
        ),
    ],
};

/// Mirrors `crate::http::resources::AdminTokenResource`.
pub const ADMIN_TOKEN: Schema = Schema {
    name: "AdminToken",
    description: "A session (access + refresh) or a 2FA challenge. Tokens are shown once; the server keeps only SHA-256 hashes. When twoFactorRequired is true, token and refreshToken are null.",
    properties: &[
        field(
            "user",
            Kind::Object,
            r#"{"id":1,"name":"Admin","email":"admin@example.com","isAdmin":true,"active":true,"twoFactorEnabled":false,"roles":["SUPER_ADMIN"],"permissions":["MANAGE_EXAMPLE"]}"#,
        ),
        field("token", OPT_STR, "<64 letters and digits>"),
        field("refreshToken", OPT_STR, "<64 letters and digits>"),
        field("tokenType", Kind::Enum(&["Bearer"]), "Bearer"),
        field("expiresAt", OPT_DT, "2026-12-03T15:00:00Z"),
        field("refreshExpiresAt", OPT_DT, "2026-12-17T15:00:00Z"),
        field("twoFactorRequired", Kind::Boolean, "false"),
        field("challengeToken", OPT_STR, "<64 letters and digits>"),
        field("challengeExpiresAt", OPT_DT, "2026-12-03T14:20:00Z"),
    ],
};

pub const LOGOUT: Schema = Schema {
    name: "Logout",
    description: "Whether the current session, or every session, was revoked.",
    properties: &[field("revoked", Kind::Boolean, "true")],
};

pub const TWO_FACTOR_SETUP: Schema = Schema {
    name: "TwoFactorSetup",
    description: "TOTP secret, otpauth URI, and recovery codes. Shown once. Add the otpauth URI to an authenticator app (no QR endpoint is provided).",
    properties: &[
        field("secret", STR, "JBSWY3DPEHPK3PXP"),
        field(
            "otpauthUrl",
            STR,
            "otpauth://totp/Laravel%20Rust%20Base:admin@example.com?secret=JBSWY3DPEHPK3PXP&issuer=Laravel%20Rust%20Base",
        ),
        field("recoveryCodes", Kind::ArrayOf(&Kind::String), r#"["AB12-CD34"]"#),
    ],
};

pub const RECOVERY_CODES: Schema = Schema {
    name: "RecoveryCodes",
    description: "New recovery codes, shown once. Previous unused codes are invalidated.",
    properties: &[field("recoveryCodes", Kind::ArrayOf(&Kind::String), r#"["AB12-CD34"]"#)],
};

pub const PASSWORD_RESET_REQUESTED: Schema = Schema {
    name: "PasswordResetRequested",
    description: "Always the same shape, whether or not the email has an admin account.",
    properties: &[field("sent", Kind::Boolean, "true")],
};

pub const ROLE: Schema = Schema {
    name: "Role",
    description: "An admin role and the permission names attached to it. Protected (system) roles cannot be deleted or have their code changed.",
    properties: &[
        field("id", Kind::Integer, "1"),
        field("code", STR, "EDITOR"),
        field("name", STR, "Editor"),
        field("protected", Kind::Boolean, "false"),
        field(
            "permissions",
            Kind::ArrayOf(&Kind::String),
            r#"["PERMISSION_SHOW_EXAMPLE"]"#,
        ),
        field("createdAt", Kind::DateTime, "2026-12-03T12:00:00Z"),
        field("updatedAt", Kind::DateTime, "2026-12-03T12:00:00Z"),
    ],
};

pub const LOGIN: Body = Body {
    name: "LoginRequest",
    description: "An admin's email and password. 5 failed attempts per email and IP per minute, then 429. If 2FA is enabled, the response has twoFactorRequired and a challengeToken instead of usable tokens.",
    fields: &[
        Field {
            name: "email",
            kind: Kind::String,
            required: true,
            rules: "required, email, at most 255 characters; lowercased first",
            example: "admin@example.com",
        },
        Field {
            name: "password",
            kind: Kind::String,
            required: true,
            rules: "required, at most 72 bytes (bcrypt)",
            example: "<your password>",
        },
    ],
    form: true,
    multipart: false,
};

pub const REFRESH: Body = Body {
    name: "RefreshRequest",
    description: "A refresh token from login or a previous rotation.",
    fields: &[Field {
        name: "refreshToken",
        kind: Kind::String,
        required: true,
        rules: "required",
        example: "<refresh token>",
    }],
    form: true,
    multipart: false,
};

pub const CHANGE_PASSWORD: Body = Body {
    name: "ChangePasswordRequest",
    description: "Current password plus a new password of at least 12 characters, confirmed. All sessions are revoked on success.",
    fields: &[
        Field {
            name: "current_password",
            kind: Kind::String,
            required: true,
            rules: "required",
            example: "<current password>",
        },
        Field {
            name: "password",
            kind: Kind::String,
            required: true,
            rules: "required, password min 12, confirmed",
            example: "<new password>",
        },
        Field {
            name: "password_confirmation",
            kind: Kind::String,
            required: true,
            rules: "must match password",
            example: "<new password>",
        },
    ],
    form: true,
    multipart: false,
};

pub const FORGOT_PASSWORD: Body = Body {
    name: "ForgotPasswordRequest",
    description: "Request a password-reset email. Same success whether or not the email exists.",
    fields: &[Field {
        name: "email",
        kind: Kind::String,
        required: true,
        rules: "required, email, at most 255 characters; lowercased first",
        example: "admin@example.com",
    }],
    form: true,
    multipart: false,
};

pub const RESET_PASSWORD: Body = Body {
    name: "ResetPasswordRequest",
    description: "The token from the email, the account email, and a new password of at least 12 characters, confirmed.",
    fields: &[
        Field {
            name: "email",
            kind: Kind::String,
            required: true,
            rules: "required, email, at most 255 characters; lowercased first",
            example: "admin@example.com",
        },
        Field {
            name: "token",
            kind: Kind::String,
            required: true,
            rules: "required",
            example: "<token from the email>",
        },
        Field {
            name: "password",
            kind: Kind::String,
            required: true,
            rules: "required, password min 12, confirmed",
            example: "<new password>",
        },
        Field {
            name: "password_confirmation",
            kind: Kind::String,
            required: true,
            rules: "must match password",
            example: "<new password>",
        },
    ],
    form: true,
    multipart: false,
};

pub const TWO_FACTOR_CHALLENGE: Body = Body {
    name: "TwoFactorChallengeRequest",
    description: "The challengeToken from login, plus a TOTP code or an unused recovery code.",
    fields: &[
        Field {
            name: "challengeToken",
            kind: Kind::String,
            required: true,
            rules: "required",
            example: "<challenge token>",
        },
        Field {
            name: "code",
            kind: Kind::String,
            required: false,
            rules: "a 6-digit TOTP code, unless recoveryCode is sent",
            example: "123456",
        },
        Field {
            name: "recoveryCode",
            kind: Kind::String,
            required: false,
            rules: "an unused recovery code, unless code is sent",
            example: "AB12-CD34",
        },
    ],
    form: true,
    multipart: false,
};

pub const CONFIRM_TWO_FACTOR: Body = Body {
    name: "ConfirmTwoFactorRequest",
    description: "A valid TOTP from the pending secret.",
    fields: &[Field {
        name: "code",
        kind: Kind::String,
        required: true,
        rules: "required",
        example: "123456",
    }],
    form: true,
    multipart: false,
};

pub const DISABLE_TWO_FACTOR: Body = Body {
    name: "DisableTwoFactorRequest",
    description: "Current password plus a TOTP or recovery code.",
    fields: &[
        Field {
            name: "password",
            kind: Kind::String,
            required: true,
            rules: "required",
            example: "<current password>",
        },
        Field {
            name: "code",
            kind: Kind::String,
            required: false,
            rules: "a TOTP code, unless recoveryCode is sent",
            example: "123456",
        },
        Field {
            name: "recoveryCode",
            kind: Kind::String,
            required: false,
            rules: "an unused recovery code, unless code is sent",
            example: "AB12-CD34",
        },
    ],
    form: true,
    multipart: false,
};

pub const REGENERATE_RECOVERY: Body = Body {
    name: "RegenerateRecoveryCodesRequest",
    description: "Current password. Issues a new set of recovery codes and invalidates unused old ones.",
    fields: &[Field {
        name: "password",
        kind: Kind::String,
        required: true,
        rules: "required",
        example: "<current password>",
    }],
    form: true,
    multipart: false,
};

pub const STORE_ROLE: Body = Body {
    name: "StoreRoleRequest",
    description: "Create a role. The SUPER_ADMIN code cannot be created this way.",
    fields: &[
        Field {
            name: "code",
            kind: Kind::String,
            required: true,
            rules: "required, at most 64 characters, stored uppercase",
            example: "EDITOR",
        },
        Field {
            name: "name",
            kind: Kind::String,
            required: true,
            rules: "required, at most 100 characters",
            example: "Editor",
        },
        Field {
            name: "permissions",
            kind: Kind::ArrayOf(&Kind::String),
            required: false,
            rules: "optional list of known permission names",
            example: r#"["PERMISSION_SHOW_EXAMPLE"]"#,
        },
    ],
    form: true,
    multipart: false,
};

pub const UPDATE_ROLE: Body = Body {
    name: "UpdateRoleRequest",
    description: "Rename a role. The code of a protected role cannot be changed.",
    fields: &[
        Field {
            name: "code",
            kind: Kind::String,
            required: false,
            rules: "optional, at most 64 characters",
            example: "EDITOR",
        },
        Field {
            name: "name",
            kind: Kind::String,
            required: false,
            rules: "optional, at most 100 characters",
            example: "Editor",
        },
    ],
    form: true,
    multipart: false,
};

pub const SYNC_ROLE_PERMISSIONS: Body = Body {
    name: "SyncRolePermissionsRequest",
    description: "Replace the role's permission list with these names.",
    fields: &[Field {
        name: "permissions",
        kind: Kind::ArrayOf(&Kind::String),
        required: true,
        rules: "required, known permission names",
        example: r#"["PERMISSION_SHOW_EXAMPLE"]"#,
    }],
    form: true,
    multipart: false,
};

pub const ROLE_PERMISSION: Body = Body {
    name: "RolePermissionRequest",
    description: "One permission name to attach.",
    fields: &[Field {
        name: "permission",
        kind: Kind::String,
        required: true,
        rules: "required, a known permission name",
        example: "PERMISSION_SHOW_EXAMPLE",
    }],
    form: true,
    multipart: false,
};

pub const STORE_ADMIN_USER: Body = Body {
    name: "StoreAdminUserRequest",
    description: "Create an admin user. The password is never logged. Not public self-registration.",
    fields: &[
        Field {
            name: "name",
            kind: Kind::String,
            required: true,
            rules: "required, at most 255 characters",
            example: "Ada Admin",
        },
        Field {
            name: "email",
            kind: Kind::String,
            required: true,
            rules: "required, email, unique, lowercased first",
            example: "ada@example.com",
        },
        Field {
            name: "password",
            kind: Kind::String,
            required: true,
            rules: "required, password min 12, confirmed",
            example: "<new password>",
        },
        Field {
            name: "password_confirmation",
            kind: Kind::String,
            required: true,
            rules: "must match password",
            example: "<new password>",
        },
        Field {
            name: "isAdmin",
            kind: Kind::Boolean,
            required: false,
            rules: "optional, default true",
            example: "true",
        },
        Field {
            name: "active",
            kind: Kind::Boolean,
            required: false,
            rules: "optional, default true",
            example: "true",
        },
        Field {
            name: "roleIds",
            kind: Kind::ArrayOf(&Kind::Integer),
            required: false,
            rules: "optional role ids to assign",
            example: "[1]",
        },
    ],
    form: true,
    multipart: false,
};

pub const UPDATE_ADMIN_USER: Body = Body {
    name: "UpdateAdminUserRequest",
    description: "Update name, email, isAdmin, or active. The last active super admin cannot be demoted or deactivated.",
    fields: &[
        Field {
            name: "name",
            kind: Kind::String,
            required: false,
            rules: "optional, at most 255 characters",
            example: "Ada Admin",
        },
        Field {
            name: "email",
            kind: Kind::String,
            required: false,
            rules: "optional, email, unique",
            example: "ada@example.com",
        },
        Field {
            name: "isAdmin",
            kind: Kind::Boolean,
            required: false,
            rules: "optional",
            example: "true",
        },
        Field {
            name: "active",
            kind: Kind::Boolean,
            required: false,
            rules: "optional",
            example: "true",
        },
    ],
    form: true,
    multipart: false,
};

pub const ASSIGN_ROLES: Body = Body {
    name: "AssignRolesRequest",
    description: "Assign roles to a user. replace defaults to true (roles not listed are detached). The last super admin cannot lose SUPER_ADMIN.",
    fields: &[
        Field {
            name: "roleIds",
            kind: Kind::ArrayOf(&Kind::Integer),
            required: true,
            rules: "required",
            example: "[1]",
        },
        Field {
            name: "replace",
            kind: Kind::Boolean,
            required: false,
            rules: "optional, default true",
            example: "true",
        },
    ],
    form: true,
    multipart: false,
};
