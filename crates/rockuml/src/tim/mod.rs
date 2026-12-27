//! The preprocessor (PlantUML's "tim"): variables, functions, conditionals, loops, includes and themes.

mod builtins;
mod context;
mod date;
mod eater;
mod error;
mod eval_boolean;
mod expression;
mod function;
mod iterator;
mod line_type;
mod memory;
mod paths;
mod trie;
mod value;
mod zip;

pub(crate) use paths::{Folder, PathSystem};

/// `Date.toString()` in the host's time zone, as `%filedate()` reports a file's modification time.
pub fn java_date_string(millis: i64, host: &dyn Host) -> String {
    let zone = host
        .local_time_zone()
        .and_then(|name| jiff::tz::TimeZone::get(&name).ok())
        .unwrap_or(jiff::tz::TimeZone::UTC);
    date::java_date_to_string(millis, &zone)
}

use context::{TContext, TContextOutput};
use error::TimError;
use memory::{Memory, VariableScope};
use value::TValue;

use crate::host::Host;
use crate::jaws;
use crate::text::StringLocated;
use crate::warning::Warnings;

/// What the preprocessor knows about the diagram file and the command line.
#[derive(Default)]
pub struct PreprocessorEnvironment {
    pub filename: Option<String>,
    pub dirpath: Option<String>,
    pub filedate: Option<String>,
    /// `-DNAME=value` definitions, visible as global variables.
    pub defines: Vec<(String, String)>,
    /// Lines the command line adds after every `@start` line: `-config` files, `-theme`, `-pragma`,
    /// `-skinparam`.
    pub config: Vec<String>,
}

/// `@startdef(id=NAME)` blocks of the same source, for `!includedef NAME`.
pub(crate) trait Definitions {
    fn definition(&self, name: &str) -> Vec<String>;
}

pub(crate) struct Preprocessed {
    pub lines: Vec<StringLocated>,
    /// The lines executed before an error stopped it. The last line, here and in `lines`, then carries the
    /// error message.
    pub trace: Option<Vec<StringLocated>>,
    pub warnings: Warnings,
}

pub(crate) fn preprocess_block(
    lines: &[StringLocated],
    host: &dyn Host,
    environment: &PreprocessorEnvironment,
    definitions: &dyn Definitions,
    paths: PathSystem,
) -> Preprocessed {
    let mut context = TContext::new(host, environment, definitions, paths);
    let mut memory = Memory::new_global();
    if let Some(first) = lines.first() {
        for (name, value) in &environment.defines {
            let _ = memory.put_variable(
                name,
                TValue::string(value.clone()),
                Some(VariableScope::Global),
                first,
            );
        }
    }
    let outcome = context.execute_lines(&mut memory, lines, None, false);
    let TContextOutput {
        mut result,
        mut debug,
        warnings,
    } = context.into_output();
    let error = match outcome {
        Ok(_) => None,
        Err(TimError::Eater(error)) => Some((error.location, error.message)),
        Err(TimError::Fatal | TimError::JsonParse(_)) => lines
            .last()
            .map(|last| (last.clone(), "Fatal parsing error".to_owned())),
    };
    let trace = error.map(|(location, message)| {
        if let Some(last) = debug.last_mut() {
            *last = last.with_preprocessor_error(&message);
        }
        result.push(location.with_preprocessor_error(message));
        debug
    });
    Preprocessed {
        lines: jaws::expand_breaklines(result),
        trace,
        warnings,
    }
}
