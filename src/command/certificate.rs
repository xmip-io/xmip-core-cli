//! `xmip certificate`: a person's certificate — a fresh key and a request
//! naming the person (`--operator`), and its signing by the authority a
//! node's configuration names (`--sign`; ADR-0034, amendment 2026-10-15); a
//! node's key and certificate from the cluster's own authority (`--node`;
//! ADR-0015, amendment 2026-10-21), or its request, signing and import
//! across an air gap; and the authority set up, inspected, revoked from,
//! exported and backed up (ADR-0034, amendment 2026-10-22). Every act is the
//! runtime's — `provision`'s, `runtime::operator_certificate`'s and
//! `operate::authority`'s — and audited as every command is; none is an
//! MCP tool.

mod answer;
mod authority_act;

use std::error::Error;
use std::fmt::{self, Display};
use std::io::Write;
use std::path::Path;

use operate::{Refusal, authority, certificate};
use provision::ProvisionError;
use serde_json::{Value, json};

use crate::command::full;
use crate::invocation::Invocation;
use crate::invocation::certificate_arguments::CertificateAsk;
use answer::Answer;

/// Why the authority or the runtime did not do a certificate act, said
/// after `REFUSED: ` in its own words.
#[derive(Debug)]
enum Refused {
    /// The cluster's authority refused the act.
    Authority(Refusal),
    /// The runtime made no key, request or certificate.
    Provision(ProvisionError),
}

impl Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("REFUSED: ")?;
        match self {
            Self::Authority(refused) => Display::fmt(refused, f),
            Self::Provision(refused) => Display::fmt(refused, f),
        }
    }
}

impl Error for Refused {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Authority(refused) => Some(refused),
            Self::Provision(refused) => Some(refused),
        }
    }
}

/// Answer the line's `certificate`.
pub fn run(invocation: &Invocation, output: &mut dyn Write, error: &mut dyn Write) -> i32 {
    let unasked;
    let asked = if let Some(asked) = &invocation.certificate {
        asked
    } else {
        unasked = CertificateAsk::default();
        &unasked
    };
    let mut answer = Answer {
        json: invocation.format.structured(),
        output,
        error,
    };

    act(asked, &invocation.argument, &mut answer)
}

/// The one act `asked` names, on the file `request` the line names.
fn act(asked: &CertificateAsk, request: &str, answer: &mut Answer<'_>) -> i32 {
    let authority = asked.authority.as_deref().map_or_default(full);
    let names: Vec<String> = asked
        .names
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .collect();
    let at = |path: &str| shown(&full(path));

    if let Some(exit) = kept(asked, request, &authority, answer) {
        return exit;
    }
    if let Some(node) = &asked.node {
        let folder = at(asked.out.as_deref().unwrap_or("."));
        if asked.authority.is_none() {
            let arguments = json!({ "node": node, "names": names, "folder": folder });
            return asked_of("request", &arguments, answer, |it, answer| {
                authority_act::requested(it, node, answer)
            });
        }
        let cluster = asked.cluster.as_deref().unwrap_or_default();
        return issued(&authority, cluster, node, &names, &folder, answer);
    }
    if let Some(person) = &asked.operator {
        return requested(person, &at(asked.out.as_deref().unwrap_or(".")), answer);
    }
    if let Some(configuration) = &asked.sign {
        let written = asked.out.as_deref().map(full);
        return signed(
            &full(request),
            &full(configuration),
            written.as_deref(),
            answer,
        );
    }
    if asked.authority.is_some() && !request.is_empty() {
        let request = at(request);
        let written = asked.out.as_deref().map(at);
        let mut arguments =
            json!({ "authority": shown(&authority), "request": request, "names": names });
        if let Some(written) = &written {
            arguments["out"] = json!(written);
        }
        return asked_of("sign", &arguments, answer, |it, answer| {
            authority_act::signed(it, (&request, written.as_deref()), answer)
        });
    }

    let mut arguments = json!({
        "authority": shown(&authority),
        "name": certificate::authority_name(asked.cluster.as_deref().unwrap_or_default()),
    });
    if let Some(publish) = asked
        .publish
        .as_deref()
        .filter(|said| !said.trim().is_empty())
    {
        arguments["publish"] = json!(publish);
    }
    asked_of("set-up", &arguments, answer, |it, answer| {
        authority_act::inspected(it, answer, "Set up")
    })
}

// An act on what the authority keeps — inspected, revoked, exported, backed
// up or imported — where the line names one.
fn kept(
    asked: &CertificateAsk,
    request: &str,
    authority: &Path,
    answer: &mut Answer<'_>,
) -> Option<i32> {
    let at = |path: &str| shown(&full(path));

    if let Some(inspected) = &asked.inspect {
        let path = full(inspected);
        return Some(if path.is_file() {
            let arguments = json!({ "certificate": shown(&path) });
            asked_of("read", &arguments, answer, authority_act::read)
        } else {
            let arguments = json!({ "authority": shown(&path) });
            asked_of("inspect", &arguments, answer, |it, answer| {
                authority_act::inspected(it, answer, "Inspected")
            })
        });
    }
    let authority = shown(authority);
    if let Some(serial) = &asked.revoke {
        let reason = asked.reason.as_deref().unwrap_or("unspecified");
        let arguments = json!({ "authority": authority, "serial": serial, "reason": reason });
        return Some(asked_of(
            "revoke",
            &arguments,
            answer,
            authority_act::revoked,
        ));
    }
    if let Some(path) = &asked.export {
        let format = asked.format.as_deref().unwrap_or("pem");
        let path = at(path);
        let arguments = json!({ "authority": authority, "path": path, "format": format });
        return Some(asked_of("export", &arguments, answer, |it, answer| {
            authority_act::written(it, (&path, format), answer)
        }));
    }
    if let Some(folder) = &asked.backup {
        let folder = at(folder);
        let arguments = json!({ "authority": authority, "folder": folder });
        return Some(asked_of("back-up", &arguments, answer, |it, answer| {
            authority_act::written(it, (&folder, "backup"), answer)
        }));
    }
    asked.import.as_ref().map(|folder| {
        let arguments = json!({ "certificate": at(request), "folder": at(folder) });
        asked_of("import", &arguments, answer, authority_act::imported)
    })
}

// One act on the authority: what `said` says of its answer, or the refusal
// in words.
fn asked_of(
    act: &str,
    arguments: &Value,
    answer: &mut Answer<'_>,
    said: impl FnOnce(&Value, &mut Answer<'_>) -> i32,
) -> i32 {
    match authority::act(act, arguments) {
        Ok(it) => said(&it, answer),
        Err(refused) => answer.refused(&Refused::Authority(refused)),
    }
}

// A node's fresh key and certificate from the cluster's authority, kept in
// `authority` and made there where none is, for its own name and `names`.
fn issued(
    authority: &Path,
    cluster: &str,
    node: &str,
    names: &[String],
    folder: &str,
    answer: &mut Answer<'_>,
) -> i32 {
    let issued = provision::node::issue_into(
        authority,
        &certificate::authority_name(cluster),
        node,
        names,
        Path::new(folder),
        provision::now(),
    );
    let written = match issued {
        Ok(written) => written,
        Err(refused) => return answer.refused(&Refused::Provision(refused)),
    };
    let (certificate, key, anchors) = (
        written.certificate.display(),
        written.key.display(),
        written.anchor.display(),
    );

    answer.said(
        |json| {
            json.string("node", node);
            json.string("certificate", &certificate);
            json.string("key", &key);
            json.string("anchors", &anchors);
        },
        &format_args!(
            "Issued {node} {certificate}, {key} and {anchors}. Give the node the three as its \
             [operate] names them; the key is its alone."
        ),
        |_: &mut dyn Write| {},
    )
}

// A person's fresh key and request, made into `folder`.
fn requested(person: &str, folder: &str, answer: &mut Answer<'_>) -> i32 {
    let written = match provision::operator::request_into(person, Path::new(folder)) {
        Ok(written) => written,
        Err(refused) => return answer.refused(&Refused::Provision(refused)),
    };
    let (key, request) = (written.key.display(), written.request.display());

    answer.said(
        |json| {
            json.string("person", person);
            json.string("key", &key);
            json.string("request", &request);
        },
        &format_args!(
            "Made {key} and {request} for {person}. Keep the key; send the request to whoever \
             signs for the cluster's authority."
        ),
        |_: &mut dyn Write| {},
    )
}

// A person's request signed by the authority `configuration` names, its
// chain to stdout where no file is named.
fn signed(
    request: &Path,
    configuration: &Path,
    written: Option<&Path>,
    answer: &mut Answer<'_>,
) -> i32 {
    let chain = match certificate::sign_request(request, configuration, written) {
        Ok(chain) => chain,
        Err(refused) => return answer.refused(&refused),
    };

    if written.is_none() && !answer.json {
        // The chain as its file holds it, byte for byte, for a pipe to take.
        let wrote = answer.output.write_all(chain.as_bytes());
        #[expect(
            clippy::let_underscore_must_use,
            reason = "the chain goes where every answer goes: a writer that fails, as a closed \
                      pipe does, takes nothing more, and the exit is the signing's"
        )]
        let _ = wrote;
        return 0;
    }

    let request = request.display();
    let written = written.map(shown);

    answer.said(
        |json| {
            json.string("request", &request);
            json.string_or_null("written", written.as_deref());
            json.string("chain", &chain);
        },
        &format_args!(
            "Signed {request}: the chain is {}.",
            written.as_deref().unwrap_or_default()
        ),
        |_: &mut dyn Write| {},
    )
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}
