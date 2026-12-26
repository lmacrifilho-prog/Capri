//! Contratos puros para ferramentas controladas.
//!
//! O domínio descreve capacidades e valida dados; não executa operações,
//! não concede permissões e não interpreta conteúdo do modelo como policy.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolValueError(pub &'static str);

impl fmt::Display for ToolValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for ToolValueError {}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ToolId(String);

impl ToolId {
    pub fn new(value: impl Into<String>) -> Result<Self, ToolValueError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 96
            || !value.as_bytes()[0].is_ascii_lowercase()
            || !value
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(ToolValueError(
                "tool_id deve ser kebab-case ASCII em minúsculas",
            ));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ToolVersion {
    major: u16,
    minor: u16,
    patch: u16,
}

impl ToolVersion {
    pub const fn new(major: u16, minor: u16, patch: u16) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    pub const fn major(self) -> u16 {
        self.major
    }
    pub const fn minor(self) -> u16 {
        self.minor
    }
    pub const fn patch(self) -> u16 {
        self.patch
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolRisk {
    ReadOnly,
    LowRisk,
    Sensitive,
    Destructive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ToolPermission {
    ReadConversation,
    ReadWorkspace,
    WriteWorkspace,
    NetworkAccess,
    ClipboardRead,
    ClipboardWrite,
    DesktopObserve,
    DesktopInteract,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolOrigin {
    BuiltIn,
    ApprovedExtension,
    McpServer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolValue {
    Null,
    Boolean(bool),
    Integer(i64),
    String(String),
    Array(Vec<ToolValue>),
    Object(BTreeMap<String, ToolValue>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolSchema {
    Null,
    Boolean,
    Integer {
        minimum: Option<i64>,
        maximum: Option<i64>,
    },
    String {
        max_length: usize,
    },
    Array {
        items: Box<ToolSchema>,
        max_items: usize,
    },
    Object {
        properties: BTreeMap<String, ToolSchema>,
        required: BTreeSet<String>,
        allow_additional_properties: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolSchemaFailure {
    TypeMismatch,
    MissingRequiredField,
    UnknownField,
    ValueOutOfRange,
    StringTooLong,
    ArrayTooLong,
    NestingTooDeep,
    PayloadTooLarge,
}

impl ToolSchema {
    pub fn validate(&self, value: &ToolValue, max_depth: usize) -> Result<(), ToolSchemaFailure> {
        self.validate_at(value, 0, max_depth)
    }

    fn validate_at(
        &self,
        value: &ToolValue,
        depth: usize,
        max_depth: usize,
    ) -> Result<(), ToolSchemaFailure> {
        if depth > max_depth {
            return Err(ToolSchemaFailure::NestingTooDeep);
        }
        match (self, value) {
            (Self::Null, ToolValue::Null) | (Self::Boolean, ToolValue::Boolean(_)) => Ok(()),
            (Self::Integer { minimum, maximum }, ToolValue::Integer(number)) => {
                if minimum.is_some_and(|min| *number < min)
                    || maximum.is_some_and(|max| *number > max)
                {
                    Err(ToolSchemaFailure::ValueOutOfRange)
                } else {
                    Ok(())
                }
            }
            (Self::String { max_length }, ToolValue::String(text)) => {
                if text.len() > *max_length {
                    Err(ToolSchemaFailure::StringTooLong)
                } else {
                    Ok(())
                }
            }
            (Self::Array { items, max_items }, ToolValue::Array(values)) => {
                if values.len() > *max_items {
                    return Err(ToolSchemaFailure::ArrayTooLong);
                }
                for item in values {
                    items.validate_at(item, depth + 1, max_depth)?;
                }
                Ok(())
            }
            (
                Self::Object {
                    properties,
                    required,
                    allow_additional_properties,
                },
                ToolValue::Object(values),
            ) => {
                if required.iter().any(|key| !values.contains_key(key)) {
                    return Err(ToolSchemaFailure::MissingRequiredField);
                }
                for (key, value) in values {
                    let Some(schema) = properties.get(key) else {
                        if *allow_additional_properties {
                            continue;
                        }
                        return Err(ToolSchemaFailure::UnknownField);
                    };
                    schema.validate_at(value, depth + 1, max_depth)?;
                }
                Ok(())
            }
            _ => Err(ToolSchemaFailure::TypeMismatch),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolManifest {
    id: ToolId,
    version: ToolVersion,
    description: String,
    origin: ToolOrigin,
    risk: ToolRisk,
    permissions: BTreeSet<ToolPermission>,
    input_schema: ToolSchema,
    output_schema: ToolSchema,
    timeout_ms: u32,
    max_input_bytes: usize,
    max_output_bytes: usize,
    supports_cancellation: bool,
}

impl ToolManifest {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: ToolId,
        version: ToolVersion,
        description: impl Into<String>,
        origin: ToolOrigin,
        risk: ToolRisk,
        permissions: BTreeSet<ToolPermission>,
        input_schema: ToolSchema,
        output_schema: ToolSchema,
        timeout_ms: u32,
        max_input_bytes: usize,
        max_output_bytes: usize,
        supports_cancellation: bool,
    ) -> Result<Self, ToolValueError> {
        let description = description.into();
        if description.trim().is_empty() || description.len() > 512 {
            return Err(ToolValueError(
                "descrição da ferramenta vazia ou acima de 512 bytes",
            ));
        }
        if timeout_ms == 0 || timeout_ms > 120_000 {
            return Err(ToolValueError(
                "timeout da ferramenta deve estar entre 1 e 120000 ms",
            ));
        }
        if max_input_bytes == 0 || max_input_bytes > 1_048_576 {
            return Err(ToolValueError("limite de entrada inválido"));
        }
        if max_output_bytes == 0 || max_output_bytes > 1_048_576 {
            return Err(ToolValueError("limite de saída inválido"));
        }
        if risk == ToolRisk::ReadOnly
            && permissions.iter().any(|permission| {
                matches!(
                    permission,
                    ToolPermission::WriteWorkspace
                        | ToolPermission::ClipboardWrite
                        | ToolPermission::DesktopInteract
                )
            })
        {
            return Err(ToolValueError(
                "ferramenta ReadOnly não pode declarar permissão de escrita/interação",
            ));
        }
        if risk >= ToolRisk::Sensitive && permissions.is_empty() {
            return Err(ToolValueError(
                "ferramenta sensível precisa declarar permissões explícitas",
            ));
        }
        Ok(Self {
            id,
            version,
            description,
            origin,
            risk,
            permissions,
            input_schema,
            output_schema,
            timeout_ms,
            max_input_bytes,
            max_output_bytes,
            supports_cancellation,
        })
    }

    pub fn id(&self) -> &ToolId {
        &self.id
    }
    pub const fn version(&self) -> ToolVersion {
        self.version
    }
    pub fn description(&self) -> &str {
        &self.description
    }
    pub const fn origin(&self) -> ToolOrigin {
        self.origin
    }
    pub const fn risk(&self) -> ToolRisk {
        self.risk
    }
    pub fn permissions(&self) -> &BTreeSet<ToolPermission> {
        &self.permissions
    }
    pub fn input_schema(&self) -> &ToolSchema {
        &self.input_schema
    }
    pub fn output_schema(&self) -> &ToolSchema {
        &self.output_schema
    }
    pub const fn timeout_ms(&self) -> u32 {
        self.timeout_ms
    }
    pub const fn max_input_bytes(&self) -> usize {
        self.max_input_bytes
    }
    pub const fn max_output_bytes(&self) -> usize {
        self.max_output_bytes
    }
    pub const fn supports_cancellation(&self) -> bool {
        self.supports_cancellation
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object_schema() -> ToolSchema {
        let mut properties = BTreeMap::new();
        properties.insert("path".to_owned(), ToolSchema::String { max_length: 128 });
        properties.insert("recursive".to_owned(), ToolSchema::Boolean);
        ToolSchema::Object {
            properties,
            required: BTreeSet::from(["path".to_owned()]),
            allow_additional_properties: false,
        }
    }

    #[test]
    fn tool_ids_are_canonical_and_bounded() {
        assert!(ToolId::new("read-file").is_ok());
        assert!(ToolId::new("ReadFile").is_err());
        assert!(ToolId::new("../delete").is_err());
        assert!(ToolId::new("").is_err());
    }

    #[test]
    fn object_schema_accepts_valid_input_and_rejects_unknown_fields() {
        let value = ToolValue::Object(BTreeMap::from([
            ("path".to_owned(), ToolValue::String("README.md".to_owned())),
            ("recursive".to_owned(), ToolValue::Boolean(false)),
        ]));
        assert!(object_schema().validate(&value, 8).is_ok());

        let invalid = ToolValue::Object(BTreeMap::from([
            ("path".to_owned(), ToolValue::String("README.md".to_owned())),
            ("shell".to_owned(), ToolValue::String("rm -rf".to_owned())),
        ]));
        assert_eq!(
            object_schema().validate(&invalid, 8),
            Err(ToolSchemaFailure::UnknownField)
        );
    }

    #[test]
    fn object_schema_requires_declared_fields_and_checks_types() {
        let missing = ToolValue::Object(BTreeMap::new());
        assert_eq!(
            object_schema().validate(&missing, 8),
            Err(ToolSchemaFailure::MissingRequiredField)
        );

        let wrong_type = ToolValue::Object(BTreeMap::from([(
            "path".to_owned(),
            ToolValue::Boolean(true),
        )]));
        assert_eq!(
            object_schema().validate(&wrong_type, 8),
            Err(ToolSchemaFailure::TypeMismatch)
        );
    }

    #[test]
    fn nested_arrays_obey_item_count_and_depth_limits() {
        let schema = ToolSchema::Array {
            items: Box::new(ToolSchema::Array {
                items: Box::new(ToolSchema::Integer {
                    minimum: Some(0),
                    maximum: Some(10),
                }),
                max_items: 2,
            }),
            max_items: 2,
        };
        let value = ToolValue::Array(vec![ToolValue::Array(vec![ToolValue::Integer(1)])]);
        assert!(schema.validate(&value, 2).is_ok());
        assert_eq!(
            schema.validate(&value, 0),
            Err(ToolSchemaFailure::NestingTooDeep)
        );
        let too_many = ToolValue::Array(vec![ToolValue::Array(vec![
            ToolValue::Integer(1),
            ToolValue::Integer(2),
            ToolValue::Integer(3),
        ])]);
        assert_eq!(
            schema.validate(&too_many, 8),
            Err(ToolSchemaFailure::ArrayTooLong)
        );
    }

    #[test]
    fn read_only_manifest_cannot_claim_mutating_permissions() {
        let result = ToolManifest::new(
            ToolId::new("workspace-read").unwrap(),
            ToolVersion::new(1, 0, 0),
            "Read workspace metadata",
            ToolOrigin::BuiltIn,
            ToolRisk::ReadOnly,
            BTreeSet::from([ToolPermission::WriteWorkspace]),
            object_schema(),
            ToolSchema::String { max_length: 256 },
            5_000,
            16_384,
            16_384,
            true,
        );
        assert!(result.is_err());
    }

    #[test]
    fn manifest_requires_explicit_permissions_and_finite_limits() {
        let result = ToolManifest::new(
            ToolId::new("delete-item").unwrap(),
            ToolVersion::new(1, 0, 0),
            "Delete an item",
            ToolOrigin::BuiltIn,
            ToolRisk::Destructive,
            BTreeSet::new(),
            object_schema(),
            ToolSchema::Boolean,
            5_000,
            16_384,
            16_384,
            true,
        );
        assert!(result.is_err());
    }
}
