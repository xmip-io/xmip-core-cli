//! `xmip abi`: the two boundaries this build speaks — the module boundary a
//! Module plugs into and the operator boundary a surface drives from
//! (ADR-0027 clause 2, versioned apart). `abi::boundaries::Boundaries` is
//! the answer, the one `Get-XmipAbi` emits too; only the rendering is here.
//! Nothing is loaded.

use std::fmt::Display;
use std::io::Write;

use abi::boundaries::Boundaries;

use crate::json::Json;
use crate::say;
use crate::text_table::left;

/// Print the boundaries: exit 0.
pub fn run(json: bool, output: &mut dyn Write) -> i32 {
    let abi = Boundaries::current();

    if json {
        say(
            output,
            &Json::document(|json| {
                json.object("module", |json| {
                    json.number("version", abi.module_version);
                    json.string("entrypoint", abi.module_entrypoint);
                    json.string("library_file_name", &abi.module_library_file_name);
                });
                json.object("operate", |json| {
                    json.number("version", abi.operate_version);
                    json.string("entrypoint", abi.operate_entrypoint);
                });
            }),
        );
        return 0;
    }

    let rows: [(&str, &dyn Display); 5] = [
        ("module version", &abi.module_version),
        ("module entrypoint", &abi.module_entrypoint),
        ("module file name", &abi.module_library_file_name),
        ("operate version", &abi.operate_version),
        ("operate entrypoint", &abi.operate_entrypoint),
    ];
    for (name, value) in rows {
        say(output, &format_args!("{}{value}", left(name, 20)));
    }

    0
}
