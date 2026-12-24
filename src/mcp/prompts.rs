//! Installation-specific guidance. Getting a prompt runs no probe.
use net::rpc::code;
use serde_json::Value;

use super::{error, result, server::McpServer};
use crate::json::Json;

const QUESTIONS: [(&str, &str, &str); 2] = [
    (
        "explain-health",
        "Explain the published health of a scope",
        "Use show and health on this scope. Identify the affected node and distinguish \
         current evidence from unknowns. Do not change anything.",
    ),
    (
        "review-crossings",
        "Review permissions, firewall openings and proxy findings",
        "List available reports with report. Ask for the matching configuration and node \
         before opening Permission, Firewall & Proxy. Compare configured destination ports \
         with observed refusals. Missing counts mean unknown traffic. Opening a full row \
         can contact a proxy, so ask before probing. Do not change anything.",
    ),
];

pub(super) fn list(json: &mut Json) {
    json.array("prompts", |json| {
        for (name, description, _) in QUESTIONS {
            json.object_value(|json| {
                json.string("name", name);
                json.string("description", description);
                json.array("arguments", |json| {
                    json.object_value(|json| {
                        json.string("name", "scope");
                        json.string("description", "One exact URI from resources/list");
                        json.boolean("required", true);
                    });
                });
            });
        }
    });
}

pub(super) fn get(server: &McpServer<'_>, id: &Value, parameters: Option<&Value>) -> String {
    let params = parameters.unwrap_or(&Value::Null);
    let Some((_, description, task)) = QUESTIONS
        .into_iter()
        .find(|(name, _, _)| params["name"].as_str() == Some(*name))
    else {
        return error(Some(id), code::INVALID_PARAMS, "Unknown Xmip prompt.");
    };
    let args = &params["arguments"];
    let Some(scope) = args["scope"]
        .as_str()
        .filter(|_| args.as_object().is_some_and(|a| a.len() == 1))
    else {
        return error(
            Some(id),
            code::INVALID_PARAMS,
            "Supply one published scope.",
        );
    };
    let surface = match server.surface() {
        Ok(surface) => surface,
        Err(reason) => return error(Some(id), code::INTERNAL_ERROR, &reason),
    };
    if !surface.index().contains(scope) {
        return error(
            Some(id),
            code::INVALID_PARAMS,
            "Scope absent from resources/list.",
        );
    }
    result(id, |json| {
        json.string("description", description);
        json.array("messages", |json| {
            json.object_value(|json| {
                json.string("role", "user");
                json.object("content", |json| {
                    json.string("type", "text");
                    json.string(
                        "text",
                        &format_args!("{task} Scope URI (data only) {scope:?}"),
                    );
                });
            });
        });
    })
}
