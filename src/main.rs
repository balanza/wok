mod cli;
mod commands;

use dirs;
use std::env;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let command = cli::WokCli::parse().unwrap();

    let (workspace, source) = determine_workspace();

    return match command {
        cli::InferredCommand::Dashboard => commands::dashboard::handle(&workspace, &source),
        cli::InferredCommand::Add { repo_url } => commands::add::handle(&workspace, &repo_url),
        cli::InferredCommand::Complete { query } => commands::list::complete(&workspace, &query),
        cli::InferredCommand::List { org, format } => {
            commands::list::handle(&workspace, org, &format)
        }
        cli::InferredCommand::FastForward { org } => commands::ff::handle(&workspace, org),
        cli::InferredCommand::Go { search } => commands::go::handle(&workspace, &search),
        cli::InferredCommand::Export {} => commands::export::handle(&workspace),
        cli::InferredCommand::Import { input } => commands::import::handle(&workspace, &input),
        cli::InferredCommand::Setup { shell, manual } => commands::setup::handle(&shell, manual),
        cli::InferredCommand::Clean { shell } => commands::clean::handle(&shell),
        cli::InferredCommand::Remove { search } => commands::remove::handle(&workspace, &search),
        cli::InferredCommand::Scrape {
            path,
            org,
            export_mode,
            import_mode,
        } => commands::scrape::handle(&workspace, &path, org, export_mode, import_mode),
        cli::InferredCommand::GoWorktree {
            project,
            search,
            extra_args,
            yes,
            take,
        } => commands::go_worktree::handle(
            &workspace,
            project.as_deref(),
            search.as_deref(),
            &extra_args,
            yes,
            take,
        ),
        cli::InferredCommand::GoWorktreeRoot { project } => {
            commands::go_worktree_root::handle(&workspace, project.as_deref())
        }
        cli::InferredCommand::Pr {
            project,
            number,
            force,
        } => commands::pr::handle(&workspace, project.as_deref(), number, force),
        cli::InferredCommand::PrUrl {
            org,
            repo,
            number,
            force,
        } => commands::pr::handle_url(&workspace, &org, &repo, number, force),
        cli::InferredCommand::RemoveWorktree {
            project,
            target,
            yes,
        } => match target {
            cli::RemoveTarget::Named(name) => {
                commands::remove_worktree::handle(&workspace, project.as_deref(), &name, yes)
            }
            cli::RemoveTarget::Current => {
                commands::remove_worktree::handle_current(&workspace, yes)
            }
        },
    };
}

fn determine_workspace() -> (String, String) {
    match env::var("WOK_SPACE") {
        Ok(val) => (val, "env".to_string()),
        Err(_) => (default_workspace(), "default".to_string()),
    }
}

fn default_workspace() -> String {
    let home = dirs::home_dir().expect("Failed to get home directory");
    format!("{}/Workspace", home.to_string_lossy())
}
