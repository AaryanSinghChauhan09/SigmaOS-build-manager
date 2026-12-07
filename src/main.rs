use chrono::Utc;
use sigmaos_build_manager::{BuildEntry, BuildManager, BuildProfile, BuildSystem};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/build-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/build-manager.json"))
}

fn parse_system(s: &str) -> BuildSystem {
    match s {
        "make" => BuildSystem::Make,
        "cmake" => BuildSystem::CMake,
        "meson" => BuildSystem::Meson,
        "cargo" => BuildSystem::Cargo,
        "gradle" => BuildSystem::Gradle,
        "maven" => BuildSystem::Maven,
        "autotools" => BuildSystem::Autotools,
        "ninja" => BuildSystem::Ninja,
        _ => BuildSystem::Other,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add-profile, remove-profile, list-profiles, set-default, record-build, history, path");
        process::exit(1);
    }

    let mut mgr = BuildManager::new(state_path())?;

    match args[1].as_str() {
        "add-profile" => {
            if args.len() < 7 {
                eprintln!(
                    "Usage: {} add-profile <id> <name> <build-type> <opt> <jobs>",
                    args[0]
                );
                process::exit(1);
            }
            let profile = BuildProfile {
                id: args[2].clone(),
                name: args[3].clone(),
                build_type: args[4].clone(),
                optimization: args[5].clone(),
                debug_symbols: false,
                parallel_jobs: args[6].parse()?,
                flags: vec![],
            };
            mgr.add_profile(profile);
            mgr.save()?;
            println!("Profile added");
        }
        "remove-profile" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-profile <id>", args[0]);
                process::exit(1);
            }
            mgr.remove_profile(&args[2])?;
            mgr.save()?;
            println!("Profile removed");
        }
        "list-profiles" => {
            for p in mgr.profiles.values() {
                println!(
                    "{} {} - {} - jobs: {}",
                    p.id, p.name, p.build_type, p.parallel_jobs
                );
            }
        }
        "set-default" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default <id>", args[0]);
                process::exit(1);
            }
            mgr.set_default_profile(&args[2])?;
            mgr.save()?;
            println!("Default profile set");
        }
        "record-build" => {
            if args.len() < 5 {
                eprintln!(
                    "Usage: {} record-build <project> <system> <profile> [success]",
                    args[0]
                );
                process::exit(1);
            }
            let success = args.get(5).map(|s| s == "true").unwrap_or(true);
            mgr.record_build(BuildEntry {
                id: format!("build-{}", Utc::now().timestamp()),
                project_path: PathBuf::from(&args[2]),
                build_system: parse_system(&args[3]),
                profile_id: args[4].clone(),
                started_at: Utc::now(),
                completed_at: Some(Utc::now()),
                success,
                error: None,
            });
            mgr.save()?;
            println!("Build recorded");
        }
        "history" => {
            println!("Build history:");
            for e in &mgr.history {
                println!("  {} - {:?} - success: {}", e.id, e.build_system, e.success);
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
