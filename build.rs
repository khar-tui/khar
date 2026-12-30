use clap::CommandFactory;
use clap_complete::{generate_to, shells::Shell};
use std::{env, fs, path::PathBuf};

#[path = "src/cli.rs"]
mod cli;

fn main() {
    println!("cargo:rerun-if-changed=src/cli.rs");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    let completion_dir = out_dir.join("completions");
    fs::create_dir_all(&completion_dir).expect("create completion output directory");

    let mut command = cli::Cli::command().name("khar");
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        generate_to(shell, &mut command, "khar", &completion_dir)
            .expect("generate shell completion");
    }
}
