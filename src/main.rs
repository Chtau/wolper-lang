use crate::vm::Environment;
use crate::vm::VM;
use clap::Parser;

#[cfg(test)]
mod tests;

mod compiler;
mod parser;
mod vm;

#[derive(Parser)]
#[command(about = "Wolper(dinger) Programming language runtime.")]
struct Args {
    /// Path to the repository where the dev container should be created.
    #[arg(long)]
    code_entry_point: Option<String>,
    /// Repository path (shorthand for --target-path).
    #[arg(value_name = "CODE_ENTRY_POINT", index = 1)]
    code_entry_point_positional: Option<String>,
    /// Activate compiler trace output.
    #[arg(long)]
    compiler_trace: Option<bool>,
    /// Activate vm trace output.
    #[arg(long)]
    vm_trace: Option<bool>,
    /// Disable instruction source code mapping.
    #[arg(long)]
    disable_source_map: Option<bool>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let disable_source_map = args.disable_source_map.or(Some(false)).unwrap();
    let compiler_trace = args.compiler_trace.or(Some(false)).unwrap();
    let vm_trace = args.vm_trace.or(Some(false)).unwrap();
    let code_entry_point = args
        .code_entry_point
        .or(args.code_entry_point_positional)
        .unwrap();
    let (code, file) = if code_entry_point.ends_with(".wo") {
        let path = std::fs::canonicalize(code_entry_point)?;
        (
            std::fs::read_to_string(&path)?,
            path.to_string_lossy().to_string(),
        )
    } else {
        (code_entry_point, "<inline>".to_string())
    };

    let mut vm = VM::new(Environment {
        compiler_trace,
        vm_trace,
        disable_source_map,
    });
    vm.run(code, file)?;
    Ok(())
}
