use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command};
use std::env;

/// The inferred commands that `wok` can execute
#[derive(Debug, Clone, PartialEq)]
pub enum InferredCommand {
    /// Dashboard (no arguments)
    Dashboard,
    /// Setup command
    Setup { shell: Option<String>, manual: bool },
    /// Clean command (remove setup changes)
    Clean { shell: Option<String> },
    /// Remove command (delete project from workspace)
    Remove { search: String },
    /// Add repository (URL argument)
    Add { repo_url: String },
    /// Go to project (project path argument)
    Go { search: String },
    /// Shell completion: projects fzf-matching the query, best first
    Complete { query: String },
    /// List repositories
    List {
        org: Option<Vec<String>>,
        format: String,
    },
    /// Fast-forward repositories
    FastForward { org: Option<Vec<String>> },
    /// Export workspace
    Export,
    /// Import workspace
    Import { input: String },
    /// Scrape a directory for git repositories
    Scrape {
        path: String,
        org: Option<Vec<String>>,
        export_mode: bool,
        import_mode: bool,
    },
    /// Go to a worktree
    GoWorktree {
        project: Option<String>,
        search: Option<String>,
        extra_args: Vec<String>,
        yes: bool,
        /// Carry uncommitted changes (tracked and untracked) to the destination
        take: bool,
    },
    /// Go to the project root (main checkout)
    GoWorktreeRoot { project: Option<String> },
    /// Remove a worktree from a project
    RemoveWorktree {
        project: Option<String>,
        target: RemoveTarget,
        yes: bool,
    },
    /// Review a GitHub pull request in a worktree (`wok --pr <number>`)
    Pr {
        project: Option<String>,
        number: u32,
        force: bool,
    },
    /// Review a GitHub pull request given by URL (`wok <pr-url>`); the
    /// project is cloned into the workspace first when missing
    PrUrl {
        org: String,
        repo: String,
        number: u32,
        force: bool,
    },
}

/// Which worktree(s) `wok -w --rm` removes
#[derive(Debug, Clone, PartialEq)]
pub enum RemoveTarget {
    /// `wok -w <name> --rm`
    Named(String),
    /// `wok -w --rm`: the worktree containing the current directory
    Current,
}

/// CLI argument parser with inference logic
pub struct WokCli;

impl WokCli {
    /// Build the clap Command structure
    pub fn build() -> Command {
        Command::new("wok")
            .version(env!("CARGO_PKG_VERSION"))
            .author("Emanuele De Cupis <emanuele@decup.is>")
            .about("Manage workspace repositories")
            .arg(
                Arg::new("list")
                    .short('l')
                    .long("list")
                    .help("List all repositories in the workspace")
                    .action(ArgAction::SetTrue),
            )
            .arg(
                Arg::new("fast-forward")
                    .long("ff")
                    .help("Fast-forward all main branches for all repositories")
                    .action(ArgAction::SetTrue),
            )
            .arg(
                Arg::new("export")
                    .long("export")
                    .help("Export the workspace or scrape results to stdout")
                    .action(ArgAction::SetTrue),
            )
            .arg(
                Arg::new("import")
                    .long("import")
                    .help("Import a workspace from a file, or import scraped repositories")
                    .value_name("FILE")
                    .num_args(0..=1) // allow 0 or 1 argument
                    .default_missing_value("-"), // if no arg given, treat as "-"
            )
            .arg(
                Arg::new("scrape")
                    .long("scrape")
                    .help("Scrape a directory recursively for git repositories")
                    .value_name("PATH")
                    .num_args(1),
            )
            .arg(
                Arg::new("org")
                    .long("org")
                    .help("Filter by comma-separated list of organizations")
                    .value_delimiter(',')
                    .action(ArgAction::Append),
            )
            .arg(
                Arg::new("format")
                    .short('F')
                    .long("format")
                    .help("Select the output format: json, flat, or tree")
                    .default_value("tree"),
            )
            .arg(
                Arg::new("setup")
                    .long("setup")
                    .help("Run the setup command")
                    .action(ArgAction::SetTrue),
            )
            .arg(
                Arg::new("clean")
                    .long("clean")
                    .help("Remove all setup changes (delete files and remove lines from profile)")
                    .action(ArgAction::SetTrue)
                    .conflicts_with_all(&["setup", "manual", "list", "fast-forward", "export", "import", "project", "scrape", "rm"]),
            )
            .arg(
                Arg::new("rm")
                    .long("rm")
                    .help("Remove the project given as argument, or a worktree when combined with -w (the current one if no name is given)")
                    .action(ArgAction::SetTrue)
                    .conflicts_with_all(&["setup", "clean", "list", "fast-forward", "export", "import", "scrape"]),
            )
            .arg(
                Arg::new("shell")
                    .short('s')
                    .long("shell")
                    .help("Shell type for setup/clean (e.g. bash, zsh, fish)")
                    .conflicts_with_all(&["list", "fast-forward", "export", "import", "project", "scrape"]),
            )
            .arg(
                Arg::new("manual")
                    .short('m')
                    .long("manual")
                    .help("Manual mode for setup (print setup script without running)")
                    .action(ArgAction::SetTrue),
            )
            .arg(
                Arg::new("worktree")
                    .short('w')
                    .long("worktree")
                    .help("Navigate to or manage worktrees")
                    .value_name("WORKTREE")
                    .num_args(0..=1)
                    .default_missing_value("")
                    .conflicts_with_all(&["list", "fast-forward", "export", "import", "scrape", "setup", "clean", "manual", "worktree-root"]),
            )
            .arg(
                Arg::new("worktree-root")
                    .short('W')
                    .long("worktree-root")
                    .help("Navigate to the project root (the main checkout)")
                    .action(ArgAction::SetTrue)
                    .conflicts_with_all(&["worktree", "list", "fast-forward", "export", "import", "scrape", "setup", "clean", "rm", "manual"]),
            )
            .arg(
                Arg::new("yes")
                    .short('y')
                    .long("yes")
                    .help("Skip confirmation prompts (e.g. when creating a new worktree)")
                    .action(ArgAction::SetTrue)
                    .requires("worktree"),
            )
            .arg(
                Arg::new("pr")
                    .long("pr")
                    .help("Review a GitHub pull request in a worktree of the given (or current) project")
                    .value_name("NUMBER")
                    .num_args(1)
                    .value_parser(clap::value_parser!(u32))
                    .conflicts_with_all(&[
                        "list",
                        "fast-forward",
                        "export",
                        "import",
                        "scrape",
                        "setup",
                        "clean",
                        "rm",
                        "manual",
                        "worktree",
                        "worktree-root",
                    ]),
            )
            .arg(
                Arg::new("force")
                    .long("force")
                    .help("Destructive: with --pr or a PR URL, hard-reset the PR worktree to the PR head")
                    .action(ArgAction::SetTrue)
                    .conflicts_with_all(&[
                        "list",
                        "fast-forward",
                        "export",
                        "import",
                        "scrape",
                        "setup",
                        "clean",
                        "rm",
                        "manual",
                        "worktree",
                        "worktree-root",
                    ]),
            )
            .arg(
                Arg::new("take")
                    .short('T')
                    .long("take")
                    .help("Carry uncommitted changes (tracked and untracked) to the destination worktree")
                    .action(ArgAction::SetTrue)
                    .requires("worktree")
                    .conflicts_with_all(&["rm"]),
            )
            .arg(
                Arg::new("complete")
                    .long("complete")
                    .help("Print projects matching QUERY, best match first (used by shell completion)")
                    .value_name("QUERY")
                    .num_args(1)
                    .allow_hyphen_values(true)
                    .hide(true)
                    .exclusive(true),
            )
            .arg(
                Arg::new("project")
                    .value_name("PROJECT")
                    .help("URL to add or project to navigate to")
                    .index(1)
                    .required(false)
                    .num_args(1..=1), // Allow 1 positional argument
            )
            .group(
                ArgGroup::new("setup_options")
                    .args(&["setup", "manual"])
                    .required(false)
                    .multiple(true)
                    .conflicts_with_all(&["list", "fast-forward", "export", "import", "project", "scrape", "clean", "rm"]),
            )
    }

    /// Parse arguments and infer the command
    pub fn parse() -> Result<InferredCommand, String> {
        // Extract trailing args (after --) before clap consumes them
        let raw_args: Vec<String> = env::args().collect();
        let trailing: Vec<String> = if let Some(pos) = raw_args.iter().position(|a| a == "--") {
            raw_args[pos + 1..].to_vec()
        } else {
            vec![]
        };

        // Pass only args before -- to clap
        let clap_args: Vec<String> = if let Some(pos) = raw_args.iter().position(|a| a == "--") {
            raw_args[..pos].to_vec()
        } else {
            raw_args
        };

        let matches = Self::build().get_matches_from(clap_args);
        Self::infer_command_inner(&matches, trailing)
    }

    /// Infer the command from parsed arguments
    fn infer_command_inner(
        matches: &ArgMatches,
        trailing: Vec<String>,
    ) -> Result<InferredCommand, String> {
        if let Some(query) = matches.get_one::<String>("complete") {
            return Ok(InferredCommand::Complete {
                query: query.clone(),
            });
        }

        // --force is only meaningful with a pull request: the --pr flag or a
        // GitHub PR URL positional.
        let force = matches.get_flag("force");
        let pr_url = matches
            .get_one::<String>("project")
            .and_then(|p| Self::parse_pr_url(p));
        if force && matches.get_one::<u32>("pr").is_none() && pr_url.is_none() {
            return Err("--force requires a pull request (--pr <number> or a PR URL)".to_string());
        }

        // Handle scrape command first (since it can combine with export/import)
        if let Some(scrape_path) = matches.get_one::<String>("scrape") {
            // Scrape cannot be combined with list, ff, or project
            if matches.get_flag("list") {
                return Err("Cannot use --scrape with --list".to_string());
            }
            if matches.get_flag("fast-forward") {
                return Err("Cannot use --scrape with --ff".to_string());
            }
            if matches.contains_id("project") {
                return Err("Cannot use --scrape with a project argument".to_string());
            }

            let org = matches
                .get_many::<String>("org")
                .map(|v| v.cloned().collect());

            // Check if --export is specified with scrape
            let export_mode = matches.get_flag("export");

            // Check if --import is specified with scrape
            let import_mode = matches.contains_id("import") && !export_mode;

            // Cannot have both export and import with scrape
            if export_mode && import_mode {
                return Err("Cannot use both --export and --import with --scrape".to_string());
            }

            return Ok(InferredCommand::Scrape {
                path: scrape_path.clone(),
                org,
                export_mode,
                import_mode,
            });
        }

        // Handle worktree-root command (-W)
        if matches.get_flag("worktree-root") {
            let project = matches.get_one::<String>("project").cloned();
            return Ok(InferredCommand::GoWorktreeRoot { project });
        }

        // Handle worktree command
        if matches.contains_id("worktree") {
            let worktree_val = matches.get_one::<String>("worktree").cloned();
            let project = matches.get_one::<String>("project").cloned();
            let yes = matches.get_flag("yes");
            let take = matches.get_flag("take");

            // Combined with --rm → remove a worktree: the one named by -w, or
            // the current one when -w has no value.
            if matches.get_flag("rm") {
                let target = match worktree_val.as_deref() {
                    Some("") | None => {
                        // "Current" is defined by the cwd, so a project
                        // argument would be ambiguous at best
                        if project.is_some() {
                            return Err(
                                "Cannot remove the current worktree of another project: name the worktree (wok <project> -w <name> --rm)"
                                    .to_string(),
                            );
                        }
                        RemoveTarget::Current
                    }
                    Some(name) => RemoveTarget::Named(name.to_string()),
                };
                return Ok(InferredCommand::RemoveWorktree {
                    project,
                    target,
                    yes,
                });
            }

            let search = match worktree_val.as_deref() {
                Some("") | None => None,
                Some(v) => Some(v.to_string()),
            };

            // --take needs an explicit destination: the selection menu has none
            if take && search.is_none() {
                return Err("--take requires a worktree destination: wok -w <name> -T".to_string());
            }

            return Ok(InferredCommand::GoWorktree {
                project,
                search,
                extra_args: trailing,
                yes,
                take,
            });
        }

        // Handle PR review via --pr flag (project from positional or cwd)
        if let Some(number) = matches.get_one::<u32>("pr").copied() {
            let project = matches.get_one::<String>("project").cloned();
            return Ok(InferredCommand::Pr {
                project,
                number,
                force,
            });
        }

        // Handle flag-based commands
        if matches.get_flag("list") {
            // List cannot be combined with export/import
            if matches.get_flag("export") {
                return Err("Cannot use --list with --export".to_string());
            }
            if matches.contains_id("import") {
                return Err("Cannot use --list with --import".to_string());
            }

            return Ok(InferredCommand::List {
                org: matches
                    .get_many::<String>("org")
                    .map(|v| v.cloned().collect()),
                format: matches
                    .get_one::<String>("format")
                    .unwrap_or(&"tree".to_string())
                    .clone(),
            });
        }

        if matches.get_flag("fast-forward") {
            // Fast-forward cannot be combined with export/import
            if matches.get_flag("export") {
                return Err("Cannot use --ff with --export".to_string());
            }
            if matches.contains_id("import") {
                return Err("Cannot use --ff with --import".to_string());
            }

            return Ok(InferredCommand::FastForward {
                org: matches
                    .get_many::<String>("org")
                    .map(|v| v.cloned().collect()),
            });
        }

        // Export without scrape
        if matches.get_flag("export") {
            // Cannot be combined with import or project
            if matches.contains_id("import") {
                return Err("Cannot use --export with --import".to_string());
            }
            if matches.contains_id("project") {
                return Err("Cannot use --export with a project argument".to_string());
            }
            return Ok(InferredCommand::Export);
        }

        // Import without scrape
        if let Some(import_file) = matches.get_one::<String>("import") {
            // Cannot be combined with project
            if matches.contains_id("project") {
                return Err("Cannot use --import with a project argument".to_string());
            }
            return Ok(InferredCommand::Import {
                input: import_file.clone(),
            });
        }

        // --rm is a modifier: on its own it removes the project given as the
        // positional argument (`wok <project> --rm` or `wok --rm <project>`).
        // Checked before the positional branch so it isn't routed to Go.
        if matches.get_flag("rm") {
            return match matches.get_one::<String>("project") {
                Some(search) => Ok(InferredCommand::Remove {
                    search: search.clone(),
                }),
                None => Err(
                    "--rm requires a project (wok <project> --rm) or -w to remove a worktree"
                        .to_string(),
                ),
            };
        }

        // Handle positional argument
        if let Some(positional) = matches.get_one::<String>("project") {
            // A GitHub PR URL routes to the PR review flow, not Add
            if let Some((org, repo, number)) = pr_url {
                return Ok(InferredCommand::PrUrl {
                    org,
                    repo,
                    number,
                    force,
                });
            }
            if Self::is_url(positional) {
                return Ok(InferredCommand::Add {
                    repo_url: positional.clone(),
                });
            } else {
                return Ok(InferredCommand::Go {
                    search: positional.clone(),
                });
            }
        }

        // Check if clean options are provided
        if matches.get_flag("clean") {
            return Ok(InferredCommand::Clean {
                shell: matches.get_one::<String>("shell").cloned(),
            });
        }

        // Check if setup options are provided
        if matches.get_flag("setup") || matches.contains_id("shell") || matches.get_flag("manual") {
            return Ok(InferredCommand::Setup {
                shell: matches.get_one::<String>("shell").cloned(),
                manual: matches.get_flag("manual"),
            });
        }

        // No arguments - default to dashboard
        Ok(InferredCommand::Dashboard)
    }

    /// Parse a GitHub pull request URL — `https://github.com/<org>/<repo>/pull/<n>`
    /// — into (org, repo, number). Any PR page subpath (`/files`, `/commits`,
    /// …), query string or fragment is ignored. Non-GitHub or non-PR URLs
    /// return None (they stay on the regular Add path).
    fn parse_pr_url(s: &str) -> Option<(String, String, u32)> {
        let rest = s
            .strip_prefix("https://")
            .or_else(|| s.strip_prefix("http://"))?;
        let rest = rest.split('#').next()?.split('?').next()?;

        let mut parts = rest.split('/');
        let host = parts.next()?;
        if host != "github.com" {
            return None;
        }
        let org = parts.next()?;
        let repo = parts.next()?;
        let marker = parts.next()?;
        if marker != "pull" {
            return None;
        }
        let number: u32 = parts.next()?.parse().ok()?;

        if org.is_empty() || repo.is_empty() {
            return None;
        }
        let repo = repo.strip_suffix(".git").unwrap_or(repo);
        Some((org.to_string(), repo.to_string(), number))
    }

    /// Check if a string looks like a URL
    fn is_url(s: &str) -> bool {
        // Check for common Git URL patterns
        s.starts_with("git@")
            || s.starts_with("https://")
            || s.starts_with("http://")
            || s.starts_with("ssh://")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_detection() {
        assert!(WokCli::is_url("git@github.com:user/repo.git"));
        assert!(WokCli::is_url("https://github.com/user/repo"));
    }

    #[test]
    fn test_parse_pr_url() {
        let p = |s: &str| WokCli::parse_pr_url(s);
        let want = |o: &str, r: &str, n: u32| (o.to_string(), r.to_string(), n);

        // Canonical and subpath forms
        assert_eq!(
            p("https://github.com/org/repo/pull/123"),
            Some(want("org", "repo", 123))
        );
        assert_eq!(
            p("https://github.com/org/repo/pull/45/files"),
            Some(want("org", "repo", 45))
        );
        assert_eq!(
            p("https://github.com/org/repo/pull/7#issuecomment-1"),
            Some(want("org", "repo", 7))
        );
        assert_eq!(
            p("http://github.com/org/repo/pull/9"),
            Some(want("org", "repo", 9))
        );

        // Non-PR URLs stay on the regular Add path
        assert_eq!(p("https://github.com/org/repo"), None);
        assert_eq!(p("https://github.com/org"), None);
        assert_eq!(p("git@github.com:org/repo.git"), None);
        assert_eq!(p("https://gitlab.com/org/repo/pull/123"), None);

        // Malformed PR paths
        assert_eq!(p("https://github.com/org/repo/pull"), None);
        assert_eq!(p("https://github.com/org/repo/pull/abc"), None);
        assert_eq!(p("https://github.com/org/repo/pulls/123"), None);
        assert_eq!(p("https://github.com/org/repo/issues/123"), None);
    }

    macro_rules! cli_test {
        ($($name:ident: $args:expr, $command:expr,)*) => {
            $(
                #[test]
                fn $name() {
                    let args = $args;
                    let matches = WokCli::build().get_matches_from(args);
                    let command = WokCli::infer_command_inner(&matches, vec![]).unwrap();
                    assert_eq!(
                        command,
                        $command
                    );
                }
            )*
        }
    }

    macro_rules! cli_test_error {
        ($($name:ident: $args:expr)*) => {
            $(
                #[test]
                fn $name() {
                    let args = $args;
                    let match_result = WokCli::build().try_get_matches_from(args.clone());

                    // Either parsing should fail, or inference should fail
                    if let Ok(matches) = match_result {
                        let result = WokCli::infer_command_inner(&matches, vec![]);
                        assert!(result.is_err(), "Expected inference to fail for args: {:?}", args);
                    }
                    // If parsing failed, that's also acceptable
                }
            )*
        }
    }

    cli_test! {
        test_add:
            vec!["wok", "git@github.com:user/repo.git"],
             InferredCommand::Add {
                repo_url: "git@github.com:user/repo.git".into()
            },

        test_go:
            vec!["wok", "my-project"],
            InferredCommand::Go {
                search: "my-project".into()
            },

        test_complete:
            vec!["wok", "--complete", "infra-k"],
            InferredCommand::Complete {
                query: "infra-k".into()
            },

        test_complete_empty:
            vec!["wok", "--complete", ""],
            InferredCommand::Complete {
                query: "".into()
            },

        test_list:
            vec!["wok", "--list"],
            InferredCommand::List {
                org: None,
                format: "tree".into(),
            },

        test_list_with_org:
            vec!["wok", "--list", "--org", "org1,org2"],
            InferredCommand::List {
                org: Some(vec!["org1".into(), "org2".into()]),
                format: "tree".into(),
            },

        test_list_with_format:
            vec!["wok", "--list", "--format", "json"],
            InferredCommand::List {
                org: None,
                format: "json".into(),
            },

        test_fast_forward:
            vec!["wok", "--ff"],
            InferredCommand::FastForward {
                org: None,
            },

        test_fast_forward_with_org:
            vec!["wok", "--ff", "--org", "org1,org2"],
            InferredCommand::FastForward {
                org: Some(vec!["org1".into(), "org2".into()]),
            },

        test_export:
            vec!["wok", "--export"],
            InferredCommand::Export,

        test_import_with_file:
            vec!["wok", "--import", "file.txt"],
            InferredCommand::Import {
                input: "file.txt".into(),
            },

        test_import_stdin:
            vec!["wok", "--import"],
            InferredCommand::Import {
                input: "-".into(),
            },

        test_dashboard_no_args:
            vec!["wok"],
            InferredCommand::Dashboard,

        test_setup_flag:
            vec!["wok", "--setup"],
            InferredCommand::Setup { shell: None, manual: false },

        test_setup_with_shell:
            vec!["wok", "--shell", "bash"],
            InferredCommand::Setup { shell: Some("bash".into()), manual: false },

        test_setup_with_manual:
            vec!["wok", "--manual"],
            InferredCommand::Setup { shell: None, manual: true },

        test_setup_with_shell_and_manual:
            vec!["wok", "--shell", "zsh", "--manual"],
            InferredCommand::Setup { shell: Some("zsh".into()), manual: true },

        test_scrape:
            vec!["wok", "--scrape", "/path/to/dir"],
            InferredCommand::Scrape {
                path: "/path/to/dir".into(),
                org: None,
                export_mode: false,
                import_mode: false,
            },

        test_scrape_with_org:
            vec!["wok", "--scrape", "/path/to/dir", "--org", "org1,org2"],
            InferredCommand::Scrape {
                path: "/path/to/dir".into(),
                org: Some(vec!["org1".into(), "org2".into()]),
                export_mode: false,
                import_mode: false,
            },

        test_scrape_with_export:
            vec!["wok", "--scrape", "/path/to/dir", "--export"],
            InferredCommand::Scrape {
                path: "/path/to/dir".into(),
                org: None,
                export_mode: true,
                import_mode: false,
            },

        test_scrape_with_import:
            vec!["wok", "--scrape", "/path/to/dir", "--import"],
            InferredCommand::Scrape {
                path: "/path/to/dir".into(),
                org: None,
                export_mode: false,
                import_mode: true,
            },

        test_scrape_with_org_and_export:
            vec!["wok", "--scrape", "/path/to/dir", "--org", "myorg", "--export"],
            InferredCommand::Scrape {
                path: "/path/to/dir".into(),
                org: Some(vec!["myorg".into()]),
                export_mode: true,
                import_mode: false,
            },

        test_remove:
            vec!["wok", "--rm", "myproject"],
            InferredCommand::Remove {
                search: "myproject".into(),
            },

        test_worktree_list:
            vec!["wok", "my/project", "-w"],
            InferredCommand::GoWorktree {
                project: Some("my/project".into()),
                search: None,
                extra_args: vec![],
                yes: false,
                take: false,
            },

        test_worktree_search:
            vec!["wok", "my/project", "-w", "feature-branch"],
            InferredCommand::GoWorktree {
                project: Some("my/project".into()),
                search: Some("feature-branch".into()),
                extra_args: vec![],
                yes: false,
                take: false,
            },

        test_worktree_no_project:
            vec!["wok", "-w", "feature-branch"],
            InferredCommand::GoWorktree {
                project: None,
                search: Some("feature-branch".into()),
                extra_args: vec![],
                yes: false,
                take: false,
            },

        test_worktree_no_project_no_search:
            vec!["wok", "-w"],
            InferredCommand::GoWorktree {
                project: None,
                search: None,
                extra_args: vec![],
                yes: false,
                take: false,
            },

        test_worktree_yes:
            vec!["wok", "my/project", "-w", "new-branch", "-y"],
            InferredCommand::GoWorktree {
                project: Some("my/project".into()),
                search: Some("new-branch".into()),
                extra_args: vec![],
                yes: true,
                take: false,
            },

        test_worktree_take_short:
            vec!["wok", "my/project", "-w", "feature-x", "-T"],
            InferredCommand::GoWorktree {
                project: Some("my/project".into()),
                search: Some("feature-x".into()),
                extra_args: vec![],
                yes: false,
                take: true,
            },

        test_worktree_take_long:
            vec!["wok", "-w", "feature-x", "--take"],
            InferredCommand::GoWorktree {
                project: None,
                search: Some("feature-x".into()),
                extra_args: vec![],
                yes: false,
                take: true,
            },

        test_worktree_take_with_yes:
            vec!["wok", "my/project", "-w", "new-branch", "-T", "-y"],
            InferredCommand::GoWorktree {
                project: Some("my/project".into()),
                search: Some("new-branch".into()),
                extra_args: vec![],
                yes: true,
                take: true,
            },

        test_worktree_root_no_project:
            vec!["wok", "-W"],
            InferredCommand::GoWorktreeRoot { project: None },

        test_worktree_root_with_project:
            vec!["wok", "my/project", "-W"],
            InferredCommand::GoWorktreeRoot {
                project: Some("my/project".into()),
            },

        test_remove_worktree_via_w_value:
            vec!["wok", "-w", "feature-x", "--rm"],
            InferredCommand::RemoveWorktree {
                project: None,
                target: RemoveTarget::Named("feature-x".into()),
                yes: false,
            },

        test_remove_trailing_flag:
            vec!["wok", "myproject", "--rm"],
            InferredCommand::Remove {
                search: "myproject".into(),
            },

        test_remove_worktree_rm_first:
            vec!["wok", "--rm", "-w", "feature-x"],
            InferredCommand::RemoveWorktree {
                project: None,
                target: RemoveTarget::Named("feature-x".into()),
                yes: false,
            },

        test_remove_worktree_project_after_rm:
            vec!["wok", "-w", "feature-x", "--rm", "my/project"],
            InferredCommand::RemoveWorktree {
                project: Some("my/project".into()),
                target: RemoveTarget::Named("feature-x".into()),
                yes: false,
            },

        test_remove_worktree_with_project:
            vec!["wok", "my/project", "-w", "feature-x", "--rm"],
            InferredCommand::RemoveWorktree {
                project: Some("my/project".into()),
                target: RemoveTarget::Named("feature-x".into()),
                yes: false,
            },

        test_remove_worktree_with_yes:
            vec!["wok", "-w", "feature-x", "--rm", "-y"],
            InferredCommand::RemoveWorktree {
                project: None,
                target: RemoveTarget::Named("feature-x".into()),
                yes: true,
            },

        test_remove_current_worktree:
            vec!["wok", "-w", "--rm"],
            InferredCommand::RemoveWorktree {
                project: None,
                target: RemoveTarget::Current,
                yes: false,
            },

        test_remove_current_worktree_flag_order:
            vec!["wok", "--rm", "-w", "-y"],
            InferredCommand::RemoveWorktree {
                project: None,
                target: RemoveTarget::Current,
                yes: true,
            },

        test_pr_flag:
            vec!["wok", "--pr", "123"],
            InferredCommand::Pr {
                project: None,
                number: 123,
                force: false,
            },

        test_pr_flag_with_project:
            vec!["wok", "my/project", "--pr", "5", "--force"],
            InferredCommand::Pr {
                project: Some("my/project".into()),
                number: 5,
                force: true,
            },

        test_pr_url:
            vec!["wok", "https://github.com/org/repo/pull/123"],
            InferredCommand::PrUrl {
                org: "org".into(),
                repo: "repo".into(),
                number: 123,
                force: false,
            },

        test_pr_url_subpath:
            vec!["wok", "https://github.com/org/repo/pull/45/files"],
            InferredCommand::PrUrl {
                org: "org".into(),
                repo: "repo".into(),
                number: 45,
                force: false,
            },

        test_pr_url_with_force:
            vec!["wok", "https://github.com/org/repo/pull/7", "--force"],
            InferredCommand::PrUrl {
                org: "org".into(),
                repo: "repo".into(),
                number: 7,
                force: true,
            },

    }

    #[test]
    fn test_worktree_with_extra_args() {
        let args = vec!["wok", "my/project", "-w", "new-branch"];
        let trailing = vec!["-b".to_string(), "origin/main".to_string()];
        let matches = WokCli::build().get_matches_from(args);
        let command = WokCli::infer_command_inner(&matches, trailing).unwrap();
        assert_eq!(
            command,
            InferredCommand::GoWorktree {
                project: Some("my/project".into()),
                search: Some("new-branch".into()),
                extra_args: vec!["-b".into(), "origin/main".into()],
                yes: false,
                take: false,
            }
        );
    }

    cli_test_error! {
        test_conflict_setup_and_list:
            vec!["wok", "--shell", "bash", "--list"]

        test_conflict_setup_and_ff:
            vec!["wok", "--manual", "--ff"]

        test_conflict_setup_and_export:
            vec!["wok", "--shell", "bash", "--export"]

        test_conflict_setup_and_import:
            vec!["wok", "--manual", "--import", "file.txt"]

        test_conflict_setup_and_project:
            vec!["wok", "--shell", "zsh", "user/repo"]

        test_conflict_setup_and_scrape:
            vec!["wok", "--shell", "bash", "--scrape", "/path"]

        test_conflict_list_and_export:
            vec!["wok", "--list", "--export"]

        test_conflict_list_and_import:
            vec!["wok", "--list", "--import"]

        test_conflict_ff_and_export:
            vec!["wok", "--ff", "--export"]

        test_conflict_ff_and_import:
            vec!["wok", "--ff", "--import"]

        test_conflict_export_and_import:
            vec!["wok", "--export", "--import"]

        test_conflict_export_and_project:
            vec!["wok", "--export", "my-project"]

        test_conflict_import_and_project:
            vec!["wok", "--import", "file.txt", "my-project"]

        test_conflict_scrape_and_list:
            vec!["wok", "--scrape", "/path", "--list"]

        test_conflict_scrape_and_ff:
            vec!["wok", "--scrape", "/path", "--ff"]

        test_conflict_scrape_and_project:
            vec!["wok", "--scrape", "/path", "my-project"]

        test_conflict_remove_and_setup:
            vec!["wok", "--rm", "myproject", "--setup"]

        test_conflict_remove_and_clean:
            vec!["wok", "--rm", "myproject", "--clean"]

        test_conflict_remove_and_list:
            vec!["wok", "--rm", "myproject", "--list"]

        test_conflict_remove_and_project:
            vec!["wok", "--rm", "myproject", "another-project"]

        test_conflict_worktree_and_list:
            vec!["wok", "-w", "--list"]

        test_conflict_worktree_and_ff:
            vec!["wok", "-w", "--ff"]

        test_conflict_worktree_and_setup:
            vec!["wok", "-w", "--setup"]

        test_conflict_worktree_and_clean:
            vec!["wok", "-w", "--clean"]

        test_remove_current_worktree_with_project:
            vec!["wok", "my/project", "-w", "--rm"]

        test_rm_alone_with_positional_errors:
            vec!["wok", "myproj", "--rm", "other"]

        test_rm_bare_alone_errors:
            vec!["wok", "--rm"]

        test_conflict_worktree_root_and_worktree:
            vec!["wok", "-W", "-w"]

        test_conflict_worktree_root_and_list:
            vec!["wok", "-W", "--list"]

        test_conflict_worktree_root_and_setup:
            vec!["wok", "-W", "--setup"]

        test_conflict_take_and_rm:
            vec!["wok", "-w", "feature-x", "-T", "--rm"]

        test_take_without_worktree_flag:
            vec!["wok", "-T"]

        test_take_without_worktree_value:
            vec!["wok", "my/project", "-w", "-T"]

        test_pr_not_a_number:
            vec!["wok", "--pr", "abc"]

        test_pr_conflicts_list:
            vec!["wok", "--pr", "1", "--list"]

        test_pr_conflicts_worktree:
            vec!["wok", "-w", "foo", "--pr", "1"]

        test_pr_conflicts_rm:
            vec!["wok", "foo", "--pr", "1", "--rm"]

        test_force_without_pr:
            vec!["wok", "--force"]

        test_force_conflicts_list:
            vec!["wok", "--force", "--list"]
    }
}
