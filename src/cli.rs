use std::{ffi::OsString, path::PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Mode {
    Gui,
    Help,
    Version,
    Doctor,
}

#[derive(Debug)]
pub struct Options {
    pub mode: Mode,
    pub language: Option<String>,
    pub project: Option<PathBuf>,
}

pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Options, String> {
    let mut options = Options {
        mode: Mode::Gui,
        language: None,
        project: None,
    };
    let mut arguments = arguments.into_iter();
    let mut positional = false;
    while let Some(argument) = arguments.next() {
        match argument.to_str().filter(|_| !positional) {
            Some("--") => {
                positional = true;
                continue;
            }
            Some("--help" | "-h") => options.mode = Mode::Help,
            Some("--version" | "-V") => options.mode = Mode::Version,
            Some("--doctor") => options.mode = Mode::Doctor,
            Some("--language") => {
                let language = arguments
                    .next()
                    .and_then(|s| s.into_string().ok())
                    .ok_or("--language requires en or ru")?;
                if language != "en" && language != "ru" {
                    return Err("Supported languages: en, ru".into());
                }
                options.language = Some(language);
            }
            Some(flag) if flag.starts_with('-') => {
                return Err(format!("Unknown option: {flag}. Use --help."));
            }
            _ => {
                if options.project.is_some() {
                    return Err("Open one project per Forma process.".into());
                }
                options.project =
                    Some(std::path::absolute(PathBuf::from(argument)).map_err(|e| e.to_string())?);
            }
        }
    }
    Ok(options)
}

pub const HELP: &str = "Forma — visual application studio\n\nUsage: forma [OPTIONS] [PROJECT.json]\n\n  --help, -h          Show this help\n  --version, -V       Show the application version\n  --doctor            Check the build environment without opening a window\n  --language en|ru    Choose the interface language for this session\n  --                  Treat following arguments as file paths\n\nLauncher options:\n  --vso               Launch in the Vanilla OS native subsystem\n  --native            Launch directly in the current environment\n\nUse the menu to change language, theme, inspect build tools, and open recent projects.\nProject files from Forma 0.1–0.4 are supported. Save a separate copy to keep an older format.\n";

#[cfg(test)]
mod tests {
    use super::*;
    fn args(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }
    #[test]
    fn parses_files_and_diagnostic_modes() {
        let parsed = parse(args(&["--language", "ru", "a project.json"])).unwrap();
        assert_eq!(parsed.language.as_deref(), Some("ru"));
        assert_eq!(
            parsed.project.unwrap().file_name().unwrap(),
            "a project.json"
        );
        assert_eq!(parse(args(&["--doctor"])).unwrap().mode, Mode::Doctor);
        assert!(parse(args(&["--language", "de"])).is_err());
        assert!(parse(args(&["a", "b"])).is_err());
        assert!(parse(args(&["--unknown"])).is_err());
        assert_eq!(
            parse(args(&["--", "-project.json"]))
                .unwrap()
                .project
                .unwrap()
                .file_name()
                .unwrap(),
            "-project.json"
        );
    }
}
