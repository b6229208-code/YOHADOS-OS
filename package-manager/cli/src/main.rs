//! YOHADOS Package Manager (`ypm`) Command-Line Interface & Repository Tooling
//! Supports JSON output (`--json`) for direct integration with YOHADOS Software Center
//! and YOHADOS Update Manager.

use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use ypm_core::{build_package_archive, verify_package_archive, PackageMetadata};
use ypm_repository::{
    current_epoch, generate_signed_repository, ConfiguredRepository, ExecutionOptions,
    PackageManager,
};
use ypm_signatures::{generate_keypair, TrustedKeyring};

#[derive(Parser)]
#[command(
    name = "ypm",
    version,
    about = "YOHADOS Package Manager (YPM) — Signed, Transactional Linux Package Manager"
)]
struct Cli {
    /// Target filesystem root (defaults to `/`)
    #[arg(long, global = true, default_value = "/")]
    root: PathBuf,

    /// Emit machine-readable JSON output (used by YOHADOS Software Center GUI)
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate an Ed25519 repository/package signing keypair
    Keygen {
        #[arg(long, default_value = "repository-signing")]
        role: String,
        #[arg(long)]
        secret_out: PathBuf,
        #[arg(long)]
        public_out: PathBuf,
    },
    /// Build a reproducible, Ed25519-signed `.ypm` package from metadata JSON and payload directory
    BuildPkg {
        #[arg(long)]
        metadata: PathBuf,
        #[arg(long)]
        payload_dir: PathBuf,
        #[arg(long)]
        secret_key_file: PathBuf,
        #[arg(long)]
        output: PathBuf,
    },
    /// Verify a `.ypm` package archive against trusted keyring
    VerifyPkg {
        #[arg(long)]
        archive: PathBuf,
    },
    /// Generate signed `repodata.json` and `repodata.json.sig` for a channel directory
    RepoIndex {
        #[arg(long)]
        repo_dir: PathBuf,
        #[arg(long)]
        repo_name: String,
        #[arg(long)]
        channel: String,
        #[arg(long, default_value = "x86_64")]
        arch: String,
        #[arg(long, default_value_t = 1)]
        serial: u64,
        #[arg(long, default_value_t = 2_592_000)]
        validity_secs: u64,
        #[arg(long)]
        secret_key_file: PathBuf,
        #[arg(long)]
        keyring_dir: PathBuf,
    },
    /// Add a pinned, signed repository configuration
    RepoAdd {
        #[arg(long)]
        name: String,
        #[arg(long)]
        channel: String,
        #[arg(long)]
        url: String,
        #[arg(long)]
        key_id: String,
        #[arg(long, default_value_t = 10)]
        priority: u32,
    },
    /// List configured repositories
    RepoList,
    /// Synchronize and verify signed repository metadata
    Sync,
    /// Search available packages in synced repositories
    Search {
        #[arg(default_value = "")]
        query: String,
    },
    /// List currently installed packages
    List,
    /// Install package(s) with automatic dependency resolution
    Install {
        #[arg(long)]
        dry_run: bool,
        packages: Vec<String>,
    },
    /// Install a local `.ypm` package offline (still verifies Ed25519 signature)
    InstallOffline {
        #[arg(long)]
        dry_run: bool,
        archive: PathBuf,
    },
    /// Upgrade installed package(s) (or all packages when none specified)
    Upgrade {
        #[arg(long)]
        dry_run: bool,
        packages: Vec<String>,
    },
    /// Remove installed package(s)
    Remove {
        #[arg(long)]
        dry_run: bool,
        packages: Vec<String>,
    },
    /// Remove orphaned auto-installed dependencies
    Autoremove {
        #[arg(long)]
        dry_run: bool,
    },
    /// Recover from an interrupted transaction journal
    Recover,
    /// Roll back the latest (or specified) committed transaction
    Rollback {
        tx_id: Option<String>,
    },
    /// Clean cached `.ypm` archives
    CacheClean,
}

fn parse_spec(raw: &str) -> (String, String) {
    for op in [">=", "<=", "=", ">", "<", "^"] {
        if let Some(pos) = raw.find(op) {
            return (raw[..pos].trim().to_string(), raw[pos..].trim().to_string());
        }
    }
    (raw.trim().to_string(), "*".to_string())
}

fn run() -> Result<(), String> {
    let cli = Cli::parse();
    let now = current_epoch();

    match cli.command {
        Commands::Keygen {
            role,
            secret_out,
            public_out,
        } => {
            let (sec, pub_rec) = generate_keypair(&role, now);
            if let Some(p) = secret_out.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            if let Some(p) = public_out.parent() {
                fs::create_dir_all(p).map_err(|e| e.to_string())?;
            }
            fs::write(&secret_out, format!("{sec}\n")).map_err(|e| e.to_string())?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&secret_out, fs::Permissions::from_mode(0o600));
            }
            fs::write(
                &public_out,
                serde_json::to_vec_pretty(&pub_rec).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&pub_rec).unwrap());
            } else {
                println!("Generated Ed25519 key ID: {}", pub_rec.key_id);
            }
        }
        Commands::BuildPkg {
            metadata,
            payload_dir,
            secret_key_file,
            output,
        } => {
            let meta_str = fs::read_to_string(&metadata).map_err(|e| e.to_string())?;
            let meta: PackageMetadata =
                serde_json::from_str(&meta_str).map_err(|e| e.to_string())?;
            let sec = fs::read_to_string(&secret_key_file).map_err(|e| e.to_string())?;
            let built = build_package_archive(meta, &payload_dir, &output, sec.trim(), 0)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&built).unwrap());
            } else {
                println!(
                    "Built {}-{} -> {} (sha256: {})",
                    built.metadata.name,
                    built.metadata.version,
                    output.display(),
                    built.archive_sha256
                );
            }
        }
        Commands::VerifyPkg { archive } => {
            let pm = PackageManager::new(&cli.root)?;
            let ring = pm.keyring()?;
            let (verified, _) = verify_package_archive(&archive, &ring, None, None)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&verified).unwrap());
            } else {
                println!(
                    "VERIFIED OK: {}-{} signed by {} (sha256: {})",
                    verified.metadata.name,
                    verified.metadata.version,
                    verified.signature.key_id,
                    verified.archive_sha256
                );
            }
        }
        Commands::RepoIndex {
            repo_dir,
            repo_name,
            channel,
            arch,
            serial,
            validity_secs,
            secret_key_file,
            keyring_dir,
        } => {
            let sec = fs::read_to_string(&secret_key_file).map_err(|e| e.to_string())?;
            let ring = TrustedKeyring::load_dir(&keyring_dir).map_err(|e| e.to_string())?;
            let idx = generate_signed_repository(
                &repo_dir,
                &repo_name,
                &channel,
                &arch,
                serial,
                now,
                validity_secs,
                sec.trim(),
                &ring,
            )?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&idx).unwrap());
            } else {
                println!(
                    "Indexed {} packages in '{}' [{}] (serial {})",
                    idx.packages.len(),
                    idx.repo_name,
                    idx.channel,
                    idx.serial
                );
            }
        }
        Commands::RepoAdd {
            name,
            channel,
            url,
            key_id,
            priority,
        } => {
            let pm = PackageManager::new(&cli.root)?;
            pm.add_repository(ConfiguredRepository {
                name: name.clone(),
                channel,
                base_url: url,
                mirrors: vec![],
                pinned_key_id: key_id,
                priority,
                enabled: true,
            })?;
            println!("Added repository '{name}'.");
        }
        Commands::RepoList => {
            let pm = PackageManager::new(&cli.root)?;
            let repos = pm.list_repositories()?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&repos).unwrap());
            } else {
                for r in repos {
                    println!(
                        "{} [{}] prio={} key={} url={}",
                        r.name, r.channel, r.priority, r.pinned_key_id, r.base_url
                    );
                }
            }
        }
        Commands::Sync => {
            let pm = PackageManager::new(&cli.root)?;
            let synced = pm.sync_repositories(now)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&synced).unwrap());
            } else {
                for idx in synced {
                    println!(
                        "Synced '{}' [{}]: {} packages (serial {})",
                        idx.repo_name,
                        idx.channel,
                        idx.packages.len(),
                        idx.serial
                    );
                }
            }
        }
        Commands::Search { query } => {
            let pm = PackageManager::new(&cli.root)?;
            let db = pm.load_db()?;
            let (catalog, lookup) = pm.load_synced_catalog()?;
            let q = query.to_lowercase();
            let matches: Vec<_> = catalog
                .into_iter()
                .filter(|m| {
                    q.is_empty()
                        || m.name.to_lowercase().contains(&q)
                        || m.summary.to_lowercase().contains(&q)
                        || m.category.to_lowercase().contains(&q)
                })
                .map(|m| {
                    let installed_ver = db.packages.get(&m.name).map(|i| i.metadata.version.clone());
                    let key = (m.name.clone(), m.version.clone());
                    let (archive_size, key_id) = lookup
                        .get(&key)
                        .map(|(_, r)| (r.archive_size, r.signature_key_id.clone()))
                        .unwrap_or((0, String::new()));
                    serde_json::json!({
                        "name": m.name,
                        "version": m.version,
                        "installed_version": installed_ver,
                        "installed": installed_ver.is_some(),
                        "category": m.category,
                        "channel": m.channel,
                        "summary": m.summary,
                        "description": m.description,
                        "license": m.license,
                        "installed_size": m.installed_size,
                        "download_size": archive_size,
                        "dependencies": m.dependencies,
                        "signature_key_id": key_id,
                    })
                })
                .collect();
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&matches).unwrap());
            } else {
                for item in matches {
                    let mark = if item["installed"].as_bool().unwrap_or(false) {
                        "[installed]"
                    } else {
                        ""
                    };
                    println!(
                        "{} {} ({}) {} - {}",
                        item["name"].as_str().unwrap_or(""),
                        item["version"].as_str().unwrap_or(""),
                        item["channel"].as_str().unwrap_or(""),
                        mark,
                        item["summary"].as_str().unwrap_or("")
                    );
                }
            }
        }
        Commands::List => {
            let pm = PackageManager::new(&cli.root)?;
            let db = pm.load_db()?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&db.packages).unwrap());
            } else {
                for (name, rec) in db.packages {
                    println!(
                        "{} {} [{}] (repo: {}, key: {})",
                        name, rec.metadata.version, rec.metadata.channel, rec.source_repo, rec.signature_key_id
                    );
                }
            }
        }
        Commands::Install { dry_run, packages } => {
            if packages.is_empty() {
                return Err("Specify at least one package to install".into());
            }
            let pm = PackageManager::new(&cli.root)?;
            let specs: Vec<(String, String)> = packages.iter().map(|s| parse_spec(s)).collect();
            let opts = ExecutionOptions {
                dry_run,
                now_epoch: now,
                ..Default::default()
            };
            let rep = pm.install(&specs, &opts)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!(
                    "Transaction {}: installed={:?}, upgraded={:?}",
                    rep.tx_id, rep.installed, rep.upgraded
                );
            }
        }
        Commands::InstallOffline { dry_run, archive } => {
            let pm = PackageManager::new(&cli.root)?;
            let opts = ExecutionOptions {
                dry_run,
                now_epoch: now,
                ..Default::default()
            };
            let rep = pm.install_offline(&archive, &opts)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("Offline transaction {}: installed={:?}", rep.tx_id, rep.installed);
            }
        }
        Commands::Upgrade { dry_run, packages } => {
            let pm = PackageManager::new(&cli.root)?;
            let opts = ExecutionOptions {
                dry_run,
                now_epoch: now,
                ..Default::default()
            };
            let rep = pm.upgrade(&packages, &opts)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("Upgrade {}: upgraded={:?}", rep.tx_id, rep.upgraded);
            }
        }
        Commands::Remove { dry_run, packages } => {
            if packages.is_empty() {
                return Err("Specify at least one package to remove".into());
            }
            let pm = PackageManager::new(&cli.root)?;
            let opts = ExecutionOptions {
                dry_run,
                now_epoch: now,
                ..Default::default()
            };
            let rep = pm.remove(&packages, &opts)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("Removal {}: removed={:?}", rep.tx_id, rep.removed);
            }
        }
        Commands::Autoremove { dry_run } => {
            let pm = PackageManager::new(&cli.root)?;
            let opts = ExecutionOptions {
                dry_run,
                now_epoch: now,
                ..Default::default()
            };
            let rep = pm.autoremove(&opts)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                println!("Autoremove {}: removed={:?}", rep.tx_id, rep.removed);
            }
        }
        Commands::Recover => {
            let pm = PackageManager::new(&cli.root)?;
            println!("{}", pm.recover()?);
        }
        Commands::Rollback { tx_id } => {
            let pm = PackageManager::new(&cli.root)?;
            println!("{}", pm.rollback(tx_id.as_deref())?);
        }
        Commands::CacheClean => {
            let pm = PackageManager::new(&cli.root)?;
            let freed = pm.clean_cache()?;
            println!("Cleaned package cache ({freed} bytes freed).");
        }
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("ypm error: {err}");
        std::process::exit(1);
    }
}
