//! Offline Integration packages use the same staged writes as the build tool.
use std::io::Write;

use crate::invocation::Invocation;
use crate::say;

pub fn run(invocation: &Invocation, output: &mut dyn Write, error: &mut dyn Write) -> i32 {
    let args = &invocation.integration;
    operate::catalogue::carried();
    let declared = runtime::catalogue::declarations();
    if let Err(why) = configure::dependency::package::stage(args, &declared) {
        say(error, &why);
        return 1;
    }
    let file = super::full(&args[3]);
    if invocation.format.structured() {
        let reply = serde_json::json!({"action": invocation.argument, "file": file});
        say(output, &reply);
    } else {
        say(output, &format_args!("Created {}", file.display()));
    }
    0
}
