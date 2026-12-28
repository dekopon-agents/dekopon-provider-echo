//! Import-free Dekopon provider for structured echo and Unicode transformations.

use dekopon_provider_sdk::{
    __wit, CapabilityId, ComponentFailure, ComponentResponse, EffectKind, ProviderApiVersion,
    ProviderError, RiskLevel,
};
use serde_json::{Value, json};

const ECHO: &str = "echo.echo";
const REVERSE: &str = "echo.reverse";
const UPCASE: &str = "echo.upcase";
const DOWNCASE: &str = "echo.downcase";
const RANSOM_CASE: &str = "echo.ransom-case";

struct EchoProvider;

// Provider::manifest cannot return an ID validation error. Emit the fixed IDs directly
// at the WIT boundary and check the resulting JSON against the SDK's ProviderManifest.
impl __wit::Guest for EchoProvider {
    fn describe() -> String {
        json!({
            "apiVersion": ProviderApiVersion::V1Alpha1,
            "id": "echo",
            "description": "Echoes structured input and transforms messages",
            "commandWords": [],
            "capabilities": [
                {
                    "id": ECHO,
                    "description": "Returns the supplied JSON object unchanged",
                    "effect": EffectKind::ReadOnly,
                    "risk": RiskLevel::Low,
                    "inputSchema": {"type": "object", "additionalProperties": true}
                },
                message_capability(REVERSE, "Reverses the Unicode scalar values in a message"),
                message_capability(UPCASE, "Converts a message to Unicode uppercase"),
                message_capability(DOWNCASE, "Converts a message to Unicode lowercase"),
                message_capability(
                    RANSOM_CASE,
                    "Alternates message letters between lowercase and uppercase",
                ),
            ]
        })
        .to_string()
    }

    fn invoke(capability: String, input_json: String) -> String {
        let response = match invoke_json(&capability, &input_json) {
            Ok(output) => ComponentResponse::Succeeded { output },
            Err(error) => ComponentResponse::Failed {
                error: ComponentFailure {
                    code: error.code().to_owned(),
                    message: error.message().to_owned(),
                },
            },
        };
        serde_json::to_string(&response).unwrap_or_else(|error| {
            json!({
                "outcome": "failed",
                "error": {"code": "serialization-failed", "message": error.to_string()}
            })
            .to_string()
        })
    }
}

__wit::export!(EchoProvider with_types_in __wit);

fn invoke_json(capability: &str, input_json: &str) -> Result<Value, ProviderError> {
    let capability = capability
        .parse::<CapabilityId>()
        .map_err(|error| ProviderError::new("invalid-capability", error.to_string()))?;
    let input = serde_json::from_str(input_json)
        .map_err(|error| ProviderError::new("invalid-input", error.to_string()))?;
    EchoProvider::invoke(&capability, input)
}

impl EchoProvider {
    fn invoke(capability: &CapabilityId, input: Value) -> Result<Value, ProviderError> {
        match capability.as_str() {
            ECHO => Ok(input),
            REVERSE => transform_message(input, |message| message.chars().rev().collect()),
            UPCASE => transform_message(input, str::to_uppercase),
            DOWNCASE => transform_message(input, str::to_lowercase),
            RANSOM_CASE => transform_message(input, ransom_case),
            _ => Err(ProviderError::new(
                "unsupported-capability",
                format!("echo does not implement {capability}"),
            )),
        }
    }
}

fn message_capability(id: &str, description: &str) -> Value {
    json!({
        "id": id,
        "description": description,
        "effect": EffectKind::ReadOnly,
        "risk": RiskLevel::Low,
        "inputSchema": {
            "type": "object",
            "properties": {"message": {"type": "string"}},
            "required": ["message"],
            "additionalProperties": false
        }
    })
}

fn transform_message(
    input: Value,
    transform: impl FnOnce(&str) -> String,
) -> Result<Value, ProviderError> {
    let object = input.as_object().ok_or_else(invalid_message_input)?;
    if object.len() != 1 {
        return Err(invalid_message_input());
    }
    let message = object
        .get("message")
        .and_then(Value::as_str)
        .ok_or_else(invalid_message_input)?;
    Ok(json!({"message": transform(message)}))
}

fn invalid_message_input() -> ProviderError {
    ProviderError::new(
        "invalid-input",
        "input must contain exactly one string field named \"message\"",
    )
}

fn ransom_case(message: &str) -> String {
    let mut uppercase = false;
    let mut output = String::with_capacity(message.len());
    for character in message.chars() {
        if character.is_alphabetic() {
            if uppercase {
                output.extend(character.to_uppercase());
            } else {
                output.extend(character.to_lowercase());
            }
            uppercase = !uppercase;
        } else {
            output.push(character);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use dekopon_provider_sdk::{__wit::Guest, ProviderManifest};

    const INVALID_MESSAGE: &str = "input must contain exactly one string field named \"message\"";

    fn capability(id: &str) -> CapabilityId {
        id.parse().expect("valid capability fixture")
    }

    fn invoke(id: &str, message: &str) -> Value {
        EchoProvider::invoke(&capability(id), json!({"message": message}))
            .expect("transformation succeeds")
    }

    #[test]
    fn manifest_preserves_the_complete_ordered_contract() -> serde_json::Result<()> {
        let described = EchoProvider::describe();
        let manifest: ProviderManifest = serde_json::from_str(&described)?;
        assert_eq!(json!(manifest), serde_json::from_str::<Value>(&described)?);
        assert_eq!(manifest.api_version, ProviderApiVersion::V1Alpha1);
        assert_eq!(manifest.id.as_str(), "echo");
        assert_eq!(
            manifest.description,
            "Echoes structured input and transforms messages"
        );
        assert!(manifest.command_words.is_empty());
        assert_eq!(
            manifest
                .capabilities
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            [
                "echo.echo",
                "echo.reverse",
                "echo.upcase",
                "echo.downcase",
                "echo.ransom-case",
            ]
        );
        for item in &manifest.capabilities {
            assert_eq!(item.effect, EffectKind::ReadOnly);
            assert_eq!(item.risk, RiskLevel::Low);
        }
        assert_eq!(
            manifest.capabilities[0].input_schema,
            json!({"type": "object", "additionalProperties": true})
        );
        for item in &manifest.capabilities[1..] {
            assert_eq!(
                item.input_schema,
                json!({
                    "type": "object",
                    "properties": {"message": {"type": "string"}},
                    "required": ["message"],
                    "additionalProperties": false
                })
            );
        }
        Ok(())
    }

    #[test]
    fn wire_errors_preserve_validation_order_and_cause() -> serde_json::Result<()> {
        for (id, input, code, message) in [
            (
                "",
                "{",
                "invalid-capability",
                "capability identifier must not be empty",
            ),
            (
                "echo.echo",
                "{",
                "invalid-input",
                "EOF while parsing an object at line 1 column 1",
            ),
            (
                "other.read",
                "{}",
                "unsupported-capability",
                "echo does not implement other.read",
            ),
        ] {
            let response = <EchoProvider as Guest>::invoke(id.to_owned(), input.to_owned());
            assert_eq!(
                serde_json::from_str::<ComponentResponse>(&response)?,
                ComponentResponse::Failed {
                    error: ComponentFailure {
                        code: code.to_owned(),
                        message: message.to_owned(),
                    },
                }
            );
        }
        Ok(())
    }

    #[test]
    fn plain_echo_returns_every_json_value_unchanged() {
        for input in [
            json!({}),
            json!({"nested": {"answer": 42}, "items": [null, true, "🦀"]}),
            json!([1, 2, 3]),
            json!("Straße"),
            json!(42),
            Value::Null,
        ] {
            assert_eq!(
                EchoProvider::invoke(&capability("echo.echo"), input.clone())
                    .expect("echo succeeds"),
                input
            );
        }
    }

    #[test]
    fn transformations_preserve_unicode_scalar_and_case_semantics() {
        let cases = [
            ("echo.reverse", "", ""),
            ("echo.reverse", "a🦀é", "é🦀a"),
            ("echo.upcase", "Hello, Straße!", "HELLO, STRASSE!"),
            ("echo.downcase", "Hello, Δ WORLD!", "hello, δ world!"),
            ("echo.ransom-case", "Hello, World!", "hElLo, WoRlD!"),
            ("echo.ransom-case", "A-1-БΓ", "a-1-Бγ"),
        ];
        for (id, input, expected) in cases {
            assert_eq!(invoke(id, input), json!({"message": expected}));
        }
    }

    #[test]
    fn malformed_transform_inputs_have_stable_code_and_message() {
        for input in [
            Value::Null,
            json!([]),
            json!({}),
            json!({"message": null}),
            json!({"message": 42}),
            json!({"message": "hello", "extra": true}),
        ] {
            let error = EchoProvider::invoke(&capability("echo.upcase"), input)
                .expect_err("malformed input must fail");
            assert_eq!(error.code(), "invalid-input");
            assert_eq!(error.message(), INVALID_MESSAGE);
        }
    }

    #[test]
    fn unsupported_capability_has_stable_code_and_interpolated_message() {
        let error = EchoProvider::invoke(&capability("other.read"), json!({}))
            .expect_err("unknown capability must fail");
        assert_eq!(error.code(), "unsupported-capability");
        assert_eq!(error.message(), "echo does not implement other.read");
    }
}
