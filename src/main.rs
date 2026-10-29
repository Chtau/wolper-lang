use clap::Parser;
use crate::vm::VM;

mod vm;
mod compiler;
mod parser;

#[derive(Parser)]
#[command(about = "Wolper(dinger) Programming language CLI.")]
struct Args {
    /// Path to the repository where the dev container should be created.
    #[arg(long)]
    code_entry_point: Option<String>,
    /// Repository path (shorthand for --target-path).
    #[arg(value_name = "CODE_ENTRY_POINT", index = 1)]
    code_entry_point_positional: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let code_entry_point = args.code_entry_point.or(args.code_entry_point_positional).unwrap();
    let code = if code_entry_point.ends_with(".wo") {
        let path = std::fs::canonicalize(code_entry_point)?;
        std::fs::read_to_string(path)?
    } else {
        code_entry_point
    };

    let mut vm = VM::new();
    vm.run(code)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::vm::VM;

    #[test]
    fn script_increment() -> anyhow::Result<()> {
        let path = std::fs::canonicalize("./test_scripts/increment.wo")?;
        let code = std::fs::read_to_string(path)?;
        let mut vm = VM::new();
        vm.run(code)?;

        Ok(())
    }
}