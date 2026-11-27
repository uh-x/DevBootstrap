use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output, Stdio};

#[derive(Clone, Copy)]
enum VersionProbe {
    Arguments(&'static [&'static str]),
    Tclsh,
}

struct ToolSpec {
    name: &'static str,
    candidates: &'static [&'static str],
    required_executables: &'static [&'static str],
    version_probe: VersionProbe,
}

enum CheckResult {
    Installed(Option<String>),
    NotFound,
    ExecutionError(io::Error),
}

#[derive(Clone, Copy)]
enum Language {
    Python,
    Rust,
    Node,
}

const TOOLS: [ToolSpec; 7] = [
    ToolSpec {
        name: "Git",
        candidates: &["git"],
        required_executables: &[],
        version_probe: VersionProbe::Arguments(&["--version"]),
    },
    ToolSpec {
        name: "Python",
        candidates: &["python", "python3"],
        required_executables: &[],
        version_probe: VersionProbe::Arguments(&["--version"]),
    },
    ToolSpec {
        name: "Rust",
        candidates: &["rustc"],
        required_executables: &[],
        version_probe: VersionProbe::Arguments(&["--version"]),
    },
    ToolSpec {
        name: "Cargo",
        candidates: &["cargo"],
        required_executables: &[],
        version_probe: VersionProbe::Arguments(&["--version"]),
    },
    ToolSpec {
        name: "Tcl/Tk",
        candidates: &["tclsh"],
        required_executables: &["wish"],
        version_probe: VersionProbe::Tclsh,
    },
    ToolSpec {
        name: "Node.js",
        candidates: &["node"],
        required_executables: &[],
        version_probe: VersionProbe::Arguments(&["--version"]),
    },
    ToolSpec {
        name: "npm",
        candidates: &["npm"],
        required_executables: &[],
        version_probe: VersionProbe::Arguments(&["--version"]),
    },
];

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command] if command == "doctor" => run_doctor(),
        [command, language, destination] if command == "new" => {
            run_new(language, Path::new(destination))
        }
        _ => {
            eprintln!("Usage: devbootstrap doctor");
            eprintln!("       devbootstrap new <python|rust|node> <directory>");
            ExitCode::from(2)
        }
    }
}

fn run_new(language: &str, destination: &Path) -> ExitCode {
    match create_project(language, destination) {
        Ok(()) => {
            println!(
                "[PASS] Created {} project at {}",
                language,
                destination.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("[FAIL] Could not create project: {error}");
            ExitCode::FAILURE
        }
    }
}

fn create_project(language: &str, destination: &Path) -> io::Result<()> {
    let language = match language.to_ascii_lowercase().as_str() {
        "python" | "py" => Language::Python,
        "rust" => Language::Rust,
        "node" | "nodejs" | "javascript" => Language::Node,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unsupported language '{language}' (choose python, rust, or node)"),
            ));
        }
    };

    if destination.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "destination '{}' already exists; refusing to overwrite it",
                destination.display()
            ),
        ));
    }

    let directory_name = destination
        .file_name()
        .map(|name| name.to_string_lossy())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "destination must include a project directory name",
            )
        })?;
    let project_name = normalize_project_name(&directory_name);
    if project_name.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "destination name must contain at least one ASCII letter or digit",
        ));
    }

    let templates = render_templates(language, &project_name);
    fs::create_dir_all(destination)?;
    for (relative_path, contents) in templates {
        let file_path = destination.join(relative_path);
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file_path, contents)?;
    }

    Ok(())
}

fn normalize_project_name(name: &str) -> String {
    let mut normalized = String::new();
    let mut separator_pending = false;

    for character in name.chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() {
            if separator_pending && !normalized.is_empty() {
                normalized.push('-');
            }
            normalized.push(character);
            separator_pending = false;
        } else {
            separator_pending = true;
        }
    }

    if normalized
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_digit())
    {
        normalized.insert_str(0, "project-");
    }
    normalized
}

fn render_templates(language: Language, project_name: &str) -> Vec<(&'static str, String)> {
    match language {
        Language::Python => vec![
            (
                "README.md",
                format!(
                    "# {project_name}\n\nA Python starter project.\n\n## Run\n\n```sh\npython main.py\n```\n\n## Test\n\n```sh\npython -m unittest\n```\n"
                ),
            ),
            (
                ".gitignore",
                "__pycache__/\n*.py[cod]\n.venv/\nvenv/\n".to_owned(),
            ),
            (
                "pyproject.toml",
                format!(
                    "[build-system]\nrequires = [\"setuptools>=61\"]\nbuild-backend = \"setuptools.build_meta\"\n\n[project]\nname = \"{project_name}\"\nversion = \"0.1.0\"\ndescription = \"A Python starter project\"\n"
                ),
            ),
            (
                "main.py",
                "def greeting():\n    return \"Hello, world!\"\n\n\ndef main():\n    print(greeting())\n\n\nif __name__ == \"__main__\":\n    main()\n".to_owned(),
            ),
            (
                "test_main.py",
                "import unittest\n\nfrom main import greeting\n\n\nclass GreetingTests(unittest.TestCase):\n    def test_greeting(self):\n        self.assertEqual(greeting(), \"Hello, world!\")\n\n\nif __name__ == \"__main__\":\n    unittest.main()\n".to_owned(),
            ),
        ],
        Language::Rust => vec![
            (
                "README.md",
                format!(
                    "# {project_name}\n\nA Rust starter project.\n\n## Run\n\n```sh\ncargo run\n```\n\n## Test\n\n```sh\ncargo test\n```\n"
                ),
            ),
            (".gitignore", "/target/\n".to_owned()),
            (
                "Cargo.toml",
                format!(
                    "[package]\nname = \"{project_name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n"
                ),
            ),
            (
                "src/main.rs",
                "fn greeting() -> &'static str {\n    \"Hello, world!\"\n}\n\nfn main() {\n    println!(\"{}\", greeting());\n}\n\n#[cfg(test)]\nmod tests {\n    use super::greeting;\n\n    #[test]\n    fn returns_a_greeting() {\n        assert_eq!(greeting(), \"Hello, world!\");\n    }\n}\n".to_owned(),
            ),
        ],
        Language::Node => vec![
            (
                "README.md",
                format!(
                    "# {project_name}\n\nA Node.js starter project.\n\n## Run\n\n```sh\nnpm start\n```\n\n## Test\n\n```sh\nnpm test\n```\n\nIn Windows PowerShell, use `npm.cmd` instead if script execution policy blocks `npm.ps1`.\n"
                ),
            ),
            (".gitignore", "node_modules/\n".to_owned()),
            (
                "package.json",
                format!(
                    "{{\n  \"name\": \"{project_name}\",\n  \"version\": \"1.0.0\",\n  \"private\": true,\n  \"main\": \"src/index.js\",\n  \"scripts\": {{\n    \"start\": \"node src/index.js\",\n    \"test\": \"node --test\"\n  }}\n}}\n"
                ),
            ),
            (
                "src/index.js",
                "function greeting() {\n  return 'Hello, world!';\n}\n\nfunction main() {\n  console.log(greeting());\n}\n\nif (require.main === module) {\n  main();\n}\n\nmodule.exports = { greeting };\n".to_owned(),
            ),
            (
                "tests/index.test.js",
                "const test = require('node:test');\nconst assert = require('node:assert/strict');\nconst { greeting } = require('../src');\n\ntest('returns a greeting', () => {\n  assert.equal(greeting(), 'Hello, world!');\n});\n".to_owned(),
            ),
        ],
    }
}

fn run_doctor() -> ExitCode {
    let mut all_found = true;

    for tool in &TOOLS {
        match check_tool(tool) {
            CheckResult::Installed(Some(version)) => {
                println!("[PASS] {} {}", tool.name, version)
            }
            CheckResult::Installed(None) => println!("[PASS] {}", tool.name),
            CheckResult::NotFound => {
                println!("[FAIL] {} not found", tool.name);
                all_found = false;
            }
            CheckResult::ExecutionError(error) => {
                println!(
                    "[FAIL] {} found on PATH but could not be executed: {}",
                    tool.name, error
                );
                all_found = false;
            }
        }
    }

    if all_found {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn check_tool(tool: &ToolSpec) -> CheckResult {
    let executable = match tool
        .candidates
        .iter()
        .find_map(|candidate| find_on_path(candidate))
    {
        Some(executable) => executable,
        None => return CheckResult::NotFound,
    };

    for required in tool.required_executables {
        if find_on_path(required).is_none() {
            return CheckResult::NotFound;
        }
    }

    match run_version_probe(&executable, tool.version_probe) {
        Ok(output) => CheckResult::Installed(extract_version(&output)),
        Err(error) => CheckResult::ExecutionError(error),
    }
}

fn run_version_probe(executable: &PathBuf, probe: VersionProbe) -> io::Result<Output> {
    match probe {
        VersionProbe::Arguments(arguments) => run_arguments(executable, arguments),
        VersionProbe::Tclsh => {
            let mut child = Command::new(executable)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            child
                .stdin
                .take()
                .expect("stdin was configured as piped")
                .write_all(b"puts [info patchlevel]\n")?;
            child.wait_with_output()
        }
    }
}

#[cfg(windows)]
fn run_arguments(executable: &PathBuf, arguments: &[&str]) -> io::Result<Output> {
    let extension = executable.extension().unwrap_or_default().to_string_lossy();
    if extension.eq_ignore_ascii_case("bat") || extension.eq_ignore_ascii_case("cmd") {
        return Command::new("cmd.exe")
            .args(["/D", "/C", "call"])
            .arg(executable)
            .args(arguments)
            .output();
    }

    Command::new(executable).args(arguments).output()
}

#[cfg(not(windows))]
fn run_arguments(executable: &PathBuf, arguments: &[&str]) -> io::Result<Output> {
    Command::new(executable).args(arguments).output()
}

fn extract_version(output: &Output) -> Option<String> {
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    text.split_whitespace().find_map(|token| {
        let version = token.trim_matches(|character: char| {
            !character.is_ascii_alphanumeric()
                && character != '.'
                && character != '-'
                && character != '+'
        });
        let version = version.strip_prefix('v').unwrap_or(version);
        if version
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
        {
            Some(version.to_owned())
        } else {
            None
        }
    })
}

fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    let extensions = executable_extensions();

    for directory in env::split_paths(&path) {
        for extension in &extensions {
            let candidate = directory.join(format!("{name}{extension}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }

        let candidate = directory.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    None
}

#[cfg(windows)]
fn executable_extensions() -> Vec<String> {
    env::var("PATHEXT")
        .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_owned())
        .split(';')
        .filter(|extension| !extension.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(not(windows))]
fn executable_extensions() -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::{create_project, extract_version, Language};
    use std::fs;
    use std::process::Output;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn output(stdout: &[u8], stderr: &[u8]) -> Output {
        Output {
            status: Default::default(),
            stdout: stdout.to_vec(),
            stderr: stderr.to_vec(),
        }
    }

    fn temporary_directory(name: &str) -> std::path::PathBuf {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        std::env::temp_dir().join(format!(
            "devbootstrap-{name}-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ))
    }

    #[test]
    fn extracts_versions_from_common_tool_output() {
        assert_eq!(
            extract_version(&output(b"git version 2.49.0.windows.1\n", b"")),
            Some("2.49.0.windows.1".to_owned())
        );
        assert_eq!(
            extract_version(&output(b"", b"Python 3.13.1\n")),
            Some("3.13.1".to_owned())
        );
        assert_eq!(
            extract_version(&output(b"v22.9.0\n", b"")),
            Some("22.9.0".to_owned())
        );
    }

    #[test]
    fn returns_no_version_when_output_has_none() {
        assert_eq!(
            extract_version(&output(b"version unavailable\n", b"")),
            None
        );
    }

    #[test]
    fn creates_starters_for_supported_languages() {
        let cases = [
            ("python", "main.py"),
            ("rust", "Cargo.toml"),
            ("node", "package.json"),
        ];

        for (language, expected_file) in cases {
            let destination = temporary_directory(language);
            create_project(language, &destination).unwrap();
            assert!(destination.join(expected_file).is_file());
            fs::remove_dir_all(destination).unwrap();
        }
    }

    #[test]
    fn refuses_to_overwrite_an_existing_directory() {
        let destination = temporary_directory("existing");
        fs::create_dir_all(&destination).unwrap();
        let sentinel = destination.join("keep.txt");
        fs::write(&sentinel, "preserve").unwrap();

        let result = create_project("rust", &destination);

        assert_eq!(
            result.unwrap_err().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(&sentinel).unwrap(), "preserve");
        fs::remove_dir_all(destination).unwrap();
    }

    #[test]
    fn normalizes_project_names_for_generated_manifests() {
        assert_eq!(super::normalize_project_name("My Cool App"), "my-cool-app");
        assert_eq!(
            super::normalize_project_name("3d-tools"),
            "project-3d-tools"
        );
    }

    #[test]
    fn render_templates_covers_each_language() {
        let expected = [
            (Language::Python, "test_main.py"),
            (Language::Rust, "src/main.rs"),
            (Language::Node, "tests/index.test.js"),
        ];

        for (language, expected_file) in expected {
            assert!(super::render_templates(language, "sample")
                .iter()
                .any(|(path, _)| *path == expected_file));
        }
    }
}
