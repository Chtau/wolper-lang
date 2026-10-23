use clap::Parser;
use console::{Emoji, style};
use dialoguer::{Confirm, Input, Select, theme::ColorfulTheme};

use crate::vm::VM;

mod vm;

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

    let code_entry_point = args.code_entry_point.or(args.code_entry_point_positional);

    println!("Hallo World!");
    let mut vm = VM::new();
    vm.run(code_entry_point.unwrap_or("1+2".to_string()))?;
    Ok(())
}