//! Minimal command-line interface for the Puma Pdf Ocr Pro helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Puma Pdf Ocr Pro v4.8.17 - Windows helper\n\
     \n\
     USAGE:\n\
         puma-pdf-ocr-pro-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Puma Pdf Ocr Pro\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Puma Pdf Ocr Pro and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
