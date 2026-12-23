//! YOHADOS Package Manager (YPM) — Signed Repository Infrastructure,
//! Multi-Channel Metadata Indexing, Download Manager, Transaction Journal,
//! Snapshot Rollback, and Controlled Installation Engine.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use ypm_core::{
    verify_package_archive, write_payload_file, FileManifestEntry, PackageMetadata,
    VersionConstraint,
};
use ypm_resolver::{DependencyResolver, ResolvedItem};
use ypm_signatures::{
    check_freshness_and_serial, sha256_file, sign_bytes, DetachedSignature, TrustedKeyring,
};

pub const VALID_CHANNELS: &[&str] = &[
    "stable",
    "testing",
    "development",
    "security-updates",
    "optional",
];

pub fn current_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RepoPackageRecord {
    pub metadata: PackageMetadata,
    pub filename: String,
    pub archive_sha256: String,
    pub archive_size: u64,
    pub signature_key_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RepositoryIndex {
    pub repo_name: String,
    pub channel: String,
    pub architecture: String,
    pub serial: u64,
    pub generated_at_epoch: u64,
    pub expires_at_epoch: u64,
    pub packages: Vec<RepoPackageRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfiguredRepository {
    pub name: String,
    pub channel: String,
    /// Local path or `file://` URL (and HTTP/HTTPS mirror list for remote mirrors).
    pub base_url: String,
    #[serde(default)]
    pub mirrors: Vec<String>,
    pub pinned_key_id: String,
    pub priority: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPackageRecord {
    pub metadata: PackageMetadata,
    pub files: Vec<FileManifestEntry>,
    pub explicit: bool,
    pub installed_at_epoch: u64,
    pub source_repo: String,
    pub signature_key_id: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstalledDatabase {
    pub packages: BTreeMap<String, InstalledPackageRecord>,
    pub repo_serials: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum JournalState {
    InProgress,
    Committed,
    RolledBack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionJournal {
    pub tx_id: String,
    pub operation: String,
    pub started_at_epoch: u64,
    pub state: JournalState,
    pub snapshot_dir: String,
    pub newly_created_files: Vec<String>,
    pub affected_packages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionOptions {
    pub dry_run: bool,
    pub now_epoch: u64,
    /// Fault-injection hook used strictly by automated recovery tests to simulate power loss mid-tx.
    pub simulate_interrupt_after_first_file: bool,
    /// Fault-injection hook used by download tests to simulate truncated network stream.
    pub simulate_interrupted_download: bool,
}

impl Default for ExecutionOptions {
    fn default() -> Self {
        Self {
            dry_run: false,
            now_epoch: current_epoch(),
            simulate_interrupt_after_first_file: false,
            simulate_interrupted_download: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionReport {
    pub tx_id: String,
    pub dry_run: bool,
    pub installed: Vec<String>,
    pub upgraded: Vec<String>,
    pub removed: Vec<String>,
    pub total_download_bytes: u64,
}

/// Generate signed `repodata.json` and `repodata.json.sig` for a directory containing `.ypm` files.
pub fn generate_signed_repository(
    repo_dir: &Path,
    repo_name: &str,
    channel: &str,
    architecture: &str,
    serial: u64,
    now_epoch: u64,
    validity_seconds: u64,
    secret_key_hex: &str,
    keyring: &TrustedKeyring,
) -> Result<RepositoryIndex, String> {
    if !VALID_CHANNELS.contains(&channel) {
        return Err(format!(
            "Invalid repository channel '{channel}' (valid: {:?})",
            VALID_CHANNELS
        ));
    }
    let pkg_dir = repo_dir.join("packages");
    fs::create_dir_all(&pkg_dir).map_err(|e| format!("Create {}: {e}", pkg_dir.display()))?;

    let mut entries: Vec<_> = fs::read_dir(&pkg_dir)
        .map_err(|e| format!("Read {}: {e}", pkg_dir.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());

    let mut records = Vec::new();
    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("ypm") {
            continue;
        }
        let (verified, _) = verify_package_archive(&path, keyring, None, None)?;
        if verified.metadata.architecture != architecture && verified.metadata.architecture != "any"
        {
            return Err(format!(
                "Package {} has arch {}, incompatible with repo arch {}",
                verified.metadata.name, verified.metadata.architecture, architecture
            ));
        }
        let filename = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| "Invalid package filename".to_string())?
            .to_string();
        records.push(RepoPackageRecord {
            metadata: verified.metadata,
            filename,
            archive_sha256: verified.archive_sha256,
            archive_size: verified.archive_size,
            signature_key_id: verified.signature.key_id,
        });
    }

    records.sort_by(|a, b| {
        a.metadata
            .name
            .cmp(&b.metadata.name)
            .then_with(|| a.metadata.version.cmp(&b.metadata.version))
    });

    let index = RepositoryIndex {
        repo_name: repo_name.to_string(),
        channel: channel.to_string(),
        architecture: architecture.to_string(),
        serial,
        generated_at_epoch: now_epoch,
        expires_at_epoch: now_epoch + validity_seconds,
        packages: records,
    };

    let repodata_bytes =
        serde_json::to_vec_pretty(&index).map_err(|e| format!("Serialize repodata: {e}"))?;
    let sig = sign_bytes(secret_key_hex, &repodata_bytes, now_epoch)
        .map_err(|e| format!("Sign repodata: {e}"))?;
    let sig_bytes =
        serde_json::to_vec_pretty(&sig).map_err(|e| format!("Serialize repodata.sig: {e}"))?;

    fs::write(repo_dir.join("repodata.json"), &repodata_bytes)
        .map_err(|e| format!("Write repodata.json: {e}"))?;
    fs::write(repo_dir.join("repodata.json.sig"), &sig_bytes)
        .map_err(|e| format!("Write repodata.json.sig: {e}"))?;

    Ok(index)
}

pub struct PackageManager {
    pub root_dir: PathBuf,
}

impl PackageManager {
    pub fn new(root_dir: impl Into<PathBuf>) -> Result<Self, String> {
        let root_dir = root_dir.into();
        for sub in [
            "etc/ypm/repos.d",
            "etc/ypm/trusted-keys",
            "var/lib/ypm/repos",
            "var/lib/ypm/journal",
            "var/lib/ypm/snapshots",
            "var/cache/ypm/packages",
        ] {
            fs::create_dir_all(root_dir.join(sub))
                .map_err(|e| format!("Failed creating {}: {e}", root_dir.join(sub).display()))?;
        }
        Ok(Self { root_dir })
    }

    pub fn keyring(&self) -> Result<TrustedKeyring, String> {
        TrustedKeyring::load_dir(&self.root_dir.join("etc/ypm/trusted-keys"))
            .map_err(|e| e.to_string())
    }

    pub fn db_path(&self) -> PathBuf {
        self.root_dir.join("var/lib/ypm/installed.json")
    }

    pub fn active_journal_path(&self) -> PathBuf {
        self.root_dir.join("var/lib/ypm/journal/active_tx.json")
    }

    pub fn tx_log_path(&self) -> PathBuf {
        self.root_dir.join("var/lib/ypm/transactions.jsonl")
    }

    pub fn load_db(&self) -> Result<InstalledDatabase, String> {
        let p = self.db_path();
        if !p.exists() {
            return Ok(InstalledDatabase::default());
        }
        let text = fs::read_to_string(&p).map_err(|e| format!("Read {}: {e}", p.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("Parse {}: {e}", p.display()))
    }

    fn save_db(&self, db: &InstalledDatabase) -> Result<(), String> {
        let p = self.db_path();
        let tmp = p.with_extension("tmp");
        let bytes = serde_json::to_vec_pretty(db).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes).map_err(|e| format!("Write {}: {e}", tmp.display()))?;
        fs::rename(&tmp, &p).map_err(|e| format!("Rename DB {}: {e}", p.display()))
    }

    fn ensure_no_unrecovered_journal(&self) -> Result<(), String> {
        if self.active_journal_path().exists() {
            return Err(
                "Interrupted transaction detected in journal! Run `ypm recover` before continuing."
                    .into(),
            );
        }
        Ok(())
    }

    pub fn add_repository(&self, repo: ConfiguredRepository) -> Result<(), String> {
        if !VALID_CHANNELS.contains(&repo.channel.as_str()) {
            return Err(format!("Unsupported channel '{}'", repo.channel));
        }
        let keyring = self.keyring()?;
        if !keyring.contains(&repo.pinned_key_id) {
            return Err(format!(
                "Cannot add unauthorized repository '{}': pinned key '{}' is not in trusted keyring",
                repo.name, repo.pinned_key_id
            ));
        }
        let path = self
            .root_dir
            .join("etc/ypm/repos.d")
            .join(format!("{}.json", repo.name));
        let bytes = serde_json::to_vec_pretty(&repo).map_err(|e| e.to_string())?;
        fs::write(&path, bytes).map_err(|e| format!("Write {}: {e}", path.display()))
    }

    pub fn list_repositories(&self) -> Result<Vec<ConfiguredRepository>, String> {
        let dir = self.root_dir.join("etc/ypm/repos.d");
        let mut out = Vec::new();
        if !dir.exists() {
            return Ok(out);
        }
        let mut entries: Vec<_> = fs::read_dir(&dir)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                let text = fs::read_to_string(&p).map_err(|e| e.to_string())?;
                let cfg: ConfiguredRepository =
                    serde_json::from_str(&text).map_err(|e| e.to_string())?;
                if cfg.enabled {
                    out.push(cfg);
                }
            }
        }
        out.sort_by_key(|r| r.priority);
        Ok(out)
    }

    fn resolve_source_path(base_url: &str, rel: &str) -> Result<PathBuf, String> {
        let stripped = base_url.strip_prefix("file://").unwrap_or(base_url);
        let p = Path::new(stripped).join(rel);
        if !p.exists() {
            return Err(format!("Repository resource unavailable: {}", p.display()));
        }
        Ok(p)
    }

    /// Synchronize and cryptographically verify all enabled repositories.
    pub fn sync_repositories(&self, now_epoch: u64) -> Result<Vec<RepositoryIndex>, String> {
        self.ensure_no_unrecovered_journal()?;
        let keyring = self.keyring()?;
        let repos = self.list_repositories()?;
        let mut db = self.load_db()?;
        let mut synced = Vec::new();

        for repo in repos {
            let repodata_src = Self::resolve_source_path(&repo.base_url, "repodata.json")?;
            let sig_src = Self::resolve_source_path(&repo.base_url, "repodata.json.sig")?;

            let repodata_bytes =
                fs::read(&repodata_src).map_err(|e| format!("Read repodata: {e}"))?;
            let sig_bytes = fs::read(&sig_src).map_err(|e| format!("Read repodata.sig: {e}"))?;
            let sig: DetachedSignature = serde_json::from_slice(&sig_bytes)
                .map_err(|e| format!("Invalid signature JSON for {}: {e}", repo.name))?;

            keyring
                .verify_bytes(&repodata_bytes, &sig, Some(&repo.pinned_key_id))
                .map_err(|e| format!("Repository '{}' trust check failed: {e}", repo.name))?;

            let index: RepositoryIndex = serde_json::from_slice(&repodata_bytes)
                .map_err(|e| format!("Malformed repodata.json for {}: {e}", repo.name))?;

            if index.channel != repo.channel {
                return Err(format!(
                    "Repository channel mismatch for '{}': configured '{}', metadata claims '{}'",
                    repo.name, repo.channel, index.channel
                ));
            }

            let prev_serial = db.repo_serials.get(&repo.name).copied();
            check_freshness_and_serial(index.expires_at_epoch, now_epoch, prev_serial, index.serial)
                .map_err(|e| format!("Repository '{}' metadata rejected: {e}", repo.name))?;

            let cache_file = self
                .root_dir
                .join("var/lib/ypm/repos")
                .join(format!("{}.json", repo.name));
            fs::write(&cache_file, &repodata_bytes).map_err(|e| e.to_string())?;
            db.repo_serials.insert(repo.name.clone(), index.serial);
            synced.push(index);
        }

        self.save_db(&db)?;
        Ok(synced)
    }

    pub fn load_synced_catalog(
        &self,
    ) -> Result<
        (
            Vec<PackageMetadata>,
            BTreeMap<(String, String), (ConfiguredRepository, RepoPackageRecord)>,
        ),
        String,
    > {
        let repos = self.list_repositories()?;
        let mut catalog = Vec::new();
        let mut lookup: BTreeMap<(String, String), (ConfiguredRepository, RepoPackageRecord)> =
            BTreeMap::new();
        // Priority pinning against dependency confusion: higher-priority (smaller number) repo owns a package name first.
        let mut name_owner_priority: BTreeMap<String, u32> = BTreeMap::new();

        for repo in repos {
            let cache_file = self
                .root_dir
                .join("var/lib/ypm/repos")
                .join(format!("{}.json", repo.name));
            if !cache_file.exists() {
                continue;
            }
            let text = fs::read_to_string(&cache_file).map_err(|e| e.to_string())?;
            let index: RepositoryIndex = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            for rec in index.packages {
                let owner_prio = *name_owner_priority
                    .entry(rec.metadata.name.clone())
                    .or_insert(repo.priority);
                if repo.priority > owner_prio {
                    // Reject shadow packages from lower-priority third-party repos (dependency confusion defense)
                    continue;
                }
                let key = (rec.metadata.name.clone(), rec.metadata.version.clone());
                lookup
                    .entry(key)
                    .or_insert_with(|| (repo.clone(), rec.clone()));
                catalog.push(rec.metadata);
            }
        }
        Ok((catalog, lookup))
    }

    fn download_to_cache(
        &self,
        repo: &ConfiguredRepository,
        rec: &RepoPackageRecord,
        simulate_interrupt: bool,
    ) -> Result<PathBuf, String> {
        let cache_dir = self.root_dir.join("var/cache/ypm/packages");
        let final_path = cache_dir.join(&rec.filename);
        if final_path.exists() && !simulate_interrupt {
            if let Ok(digest) = sha256_file(&final_path) {
                if digest == rec.archive_sha256 {
                    return Ok(final_path);
                }
            }
            let _ = fs::remove_file(&final_path);
        }

        let rel = format!("packages/{}", rec.filename);
        let mut sources = vec![repo.base_url.clone()];
        sources.extend(repo.mirrors.clone());

        let mut src_file = None;
        for base in &sources {
            if let Ok(p) = Self::resolve_source_path(base, &rel) {
                src_file = Some(p);
                break;
            }
        }
        let src_path = src_file.ok_or_else(|| {
            format!(
                "Failed to download {} from primary URL or configured mirrors",
                rec.filename
            )
        })?;

        let part_path = cache_dir.join(format!("{}.part", rec.filename));
        let mut input = fs::File::open(&src_path).map_err(|e| e.to_string())?;
        let mut out = fs::File::create(&part_path).map_err(|e| e.to_string())?;
        let mut buf = [0u8; 16 * 1024];
        let mut written = 0u64;

        loop {
            let n = input.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            if simulate_interrupt {
                let half = (n / 2).max(1);
                out.write_all(&buf[..half]).map_err(|e| e.to_string())?;
                return Err(format!(
                    "Interrupted download detected for {} (partial file preserved at {})",
                    rec.filename,
                    part_path.display()
                ));
            }
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            written += n as u64;
        }
        out.sync_all().map_err(|e| e.to_string())?;

        if written != rec.archive_size {
            let _ = fs::remove_file(&part_path);
            return Err(format!(
                "Incomplete download for {}: expected {} bytes, got {}",
                rec.filename, rec.archive_size, written
            ));
        }
        let actual_sha = sha256_file(&part_path).map_err(|e| e.to_string())?;
        if actual_sha != rec.archive_sha256 {
            let _ = fs::remove_file(&part_path);
            return Err(format!(
                "Downloaded package SHA-256 mismatch for {}: expected {}, got {}",
                rec.filename, rec.archive_sha256, actual_sha
            ));
        }
        fs::rename(&part_path, &final_path).map_err(|e| e.to_string())?;
        Ok(final_path)
    }

    fn begin_transaction(
        &self,
        operation: &str,
        db: &InstalledDatabase,
        files_to_backup: &[String],
        affected_packages: &[String],
        now_epoch: u64,
    ) -> Result<(TransactionJournal, PathBuf), String> {
        let seq = self.count_transactions() + 1;
        let tx_id = format!("tx-{now_epoch}-{seq:04}");
        let snap_dir = self.root_dir.join("var/lib/ypm/snapshots").join(&tx_id);
        let files_backup_root = snap_dir.join("files");
        fs::create_dir_all(&files_backup_root).map_err(|e| e.to_string())?;

        // Snapshot pre-transaction installed.json
        let db_bytes = serde_json::to_vec_pretty(db).map_err(|e| e.to_string())?;
        fs::write(snap_dir.join("installed.before.json"), db_bytes).map_err(|e| e.to_string())?;

        let mut existed = Vec::new();
        for rel in files_to_backup {
            let full = self.root_dir.join(rel);
            if full.exists() && full.is_file() {
                let dst = files_backup_root.join(rel);
                if let Some(p) = dst.parent() {
                    fs::create_dir_all(p).map_err(|e| e.to_string())?;
                }
                fs::copy(&full, &dst).map_err(|e| e.to_string())?;
                existed.push(rel.clone());
            }
        }
        fs::write(
            snap_dir.join("existed_files.json"),
            serde_json::to_vec_pretty(&existed).unwrap(),
        )
        .map_err(|e| e.to_string())?;

        let journal = TransactionJournal {
            tx_id,
            operation: operation.to_string(),
            started_at_epoch: now_epoch,
            state: JournalState::InProgress,
            snapshot_dir: snap_dir.to_string_lossy().to_string(),
            newly_created_files: Vec::new(),
            affected_packages: affected_packages.to_vec(),
        };
        self.write_active_journal(&journal)?;
        Ok((journal, snap_dir))
    }

    fn write_active_journal(&self, journal: &TransactionJournal) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(journal).map_err(|e| e.to_string())?;
        fs::write(self.active_journal_path(), bytes).map_err(|e| e.to_string())
    }

    fn commit_transaction(&self, mut journal: TransactionJournal, snap_dir: &Path) -> Result<(), String> {
        journal.state = JournalState::Committed;
        fs::write(
            snap_dir.join("journal.committed.json"),
            serde_json::to_vec_pretty(&journal).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        self.append_tx_log(&journal)?;
        if self.active_journal_path().exists() {
            fs::remove_file(self.active_journal_path()).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn append_tx_log(&self, journal: &TransactionJournal) -> Result<(), String> {
        let line = serde_json::to_string(journal).map_err(|e| e.to_string())?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.tx_log_path())
            .map_err(|e| e.to_string())?;
        writeln!(f, "{line}").map_err(|e| e.to_string())
    }

    fn count_transactions(&self) -> usize {
        fs::read_to_string(self.tx_log_path())
            .map(|s| s.lines().count())
            .unwrap_or(0)
    }

    /// Install one or more requested packages (e.g., `["htop", "curl>=8.0"]`) from synced repositories.
    pub fn install(
        &self,
        specs: &[(String, String)],
        opts: &ExecutionOptions,
    ) -> Result<TransactionReport, String> {
        self.ensure_no_unrecovered_journal()?;
        let keyring = self.keyring()?;
        let mut db = self.load_db()?;
        let installed_meta: BTreeMap<String, PackageMetadata> = db
            .packages
            .iter()
            .map(|(k, v)| (k.clone(), v.metadata.clone()))
            .collect();

        let (catalog, lookup) = self.load_synced_catalog()?;
        let resolver = DependencyResolver::new(catalog)?;
        let plan = resolver
            .resolve(specs, &installed_meta, false)
            .map_err(|e| e.to_string())?;

        if plan.is_empty() {
            return Ok(TransactionReport {
                tx_id: "noop".into(),
                dry_run: opts.dry_run,
                installed: vec![],
                upgraded: vec![],
                removed: vec![],
                total_download_bytes: 0,
            });
        }

        let mut total_download_bytes = 0u64;
        for item in &plan {
            let key = (item.metadata.name.clone(), item.metadata.version.clone());
            let (_, rec) = lookup
                .get(&key)
                .ok_or_else(|| format!("Resolved package {:?} missing from lookup", key))?;
            total_download_bytes += rec.archive_size;
        }

        if opts.dry_run {
            let mut installed = Vec::new();
            let mut upgraded = Vec::new();
            for item in &plan {
                if db.packages.contains_key(&item.metadata.name) {
                    upgraded.push(format!("{}-{}", item.metadata.name, item.metadata.version));
                } else {
                    installed.push(format!("{}-{}", item.metadata.name, item.metadata.version));
                }
            }
            return Ok(TransactionReport {
                tx_id: "dry-run".into(),
                dry_run: true,
                installed,
                upgraded,
                removed: vec![],
                total_download_bytes,
            });
        }

        // Phase 1: Download & cryptographically verify ALL packages BEFORE touching target root
        let mut verified_plan = Vec::new();
        for item in &plan {
            let key = (item.metadata.name.clone(), item.metadata.version.clone());
            let (repo, rec) = &lookup[&key];
            let cached =
                self.download_to_cache(repo, rec, opts.simulate_interrupted_download)?;
            let (verified, payloads) = verify_package_archive(
                &cached,
                &keyring,
                Some(&rec.archive_sha256),
                Some(&repo.pinned_key_id),
            )?;
            verified_plan.push((item.clone(), repo.name.clone(), verified, payloads));
        }

        self.apply_verified_install_plan("install", &mut db, verified_plan, opts)
    }

    /// Install a standalone local `.ypm` package archive while verifying its Ed25519 signature and dependencies.
    pub fn install_offline(
        &self,
        archive_path: &Path,
        opts: &ExecutionOptions,
    ) -> Result<TransactionReport, String> {
        self.ensure_no_unrecovered_journal()?;
        let keyring = self.keyring()?;
        let mut db = self.load_db()?;
        let (verified, payloads) = verify_package_archive(archive_path, &keyring, None, None)?;

        // Check downgrade protection
        if let Some(inst) = db.packages.get(&verified.metadata.name) {
            let iv = inst.metadata.parsed_version()?;
            let cv = verified.metadata.parsed_version()?;
            if cv < iv {
                return Err(format!(
                    "Downgrade rejected for '{}': installed {} > offline package {}",
                    verified.metadata.name, inst.metadata.version, verified.metadata.version
                ));
            }
        }

        // Check dependencies against installed DB
        for dep in &verified.metadata.dependencies {
            let c = VersionConstraint::parse(&dep.constraint)?;
            let satisfied = db.packages.values().any(|p| {
                (p.metadata.name == dep.name || p.metadata.provides.contains(&dep.name))
                    && p.metadata
                        .parsed_version()
                        .map(|v| c.matches(&v))
                        .unwrap_or(false)
            });
            if !satisfied {
                return Err(format!(
                    "Offline package '{}' has missing dependency '{}' ({})",
                    verified.metadata.name, dep.name, dep.constraint
                ));
            }
        }

        // Check conflicts against installed DB
        for (other_name, other_rec) in &db.packages {
            if other_name == &verified.metadata.name {
                continue;
            }
            if verified.metadata.conflicts.contains(other_name)
                || other_rec.metadata.conflicts.contains(&verified.metadata.name)
            {
                return Err(format!(
                    "Offline package '{}' conflicts with installed package '{}'",
                    verified.metadata.name, other_name
                ));
            }
        }

        if opts.dry_run {
            return Ok(TransactionReport {
                tx_id: "dry-run-offline".into(),
                dry_run: true,
                installed: vec![format!(
                    "{}-{}",
                    verified.metadata.name, verified.metadata.version
                )],
                upgraded: vec![],
                removed: vec![],
                total_download_bytes: 0,
            });
        }

        let item = ResolvedItem {
            metadata: verified.metadata.clone(),
            explicit: true,
        };
        self.apply_verified_install_plan(
            "install-offline",
            &mut db,
            vec![(item, "offline".to_string(), verified, payloads)],
            opts,
        )
    }

    fn apply_verified_install_plan(
        &self,
        op_name: &str,
        db: &mut InstalledDatabase,
        verified_plan: Vec<(
            ResolvedItem,
            String,
            ypm_core::VerifiedPackageArchive,
            BTreeMap<String, (Vec<u8>, u32)>,
        )>,
        opts: &ExecutionOptions,
    ) -> Result<TransactionReport, String> {
        // Check file collisions against unrelated installed packages
        let upgrading_names: BTreeSet<String> = verified_plan
            .iter()
            .map(|(it, _, _, _)| it.metadata.name.clone())
            .collect();
        let mut owned_files: BTreeMap<String, String> = BTreeMap::new();
        for (pkg_name, rec) in &db.packages {
            if !upgrading_names.contains(pkg_name) {
                for f in &rec.files {
                    owned_files.insert(f.path.clone(), pkg_name.clone());
                }
            }
        }

        let mut backup_paths = Vec::new();
        let mut affected = Vec::new();
        for (item, _, verified, _) in &verified_plan {
            affected.push(item.metadata.name.clone());
            if let Some(old) = db.packages.get(&item.metadata.name) {
                for f in &old.files {
                    backup_paths.push(f.path.clone());
                }
            }
            for f in &verified.files {
                if let Some(owner) = owned_files.get(&f.path) {
                    return Err(format!(
                        "File collision: '{}' in '{}' is already owned by '{}'",
                        f.path, item.metadata.name, owner
                    ));
                }
                backup_paths.push(f.path.clone());
            }
        }
        backup_paths.sort();
        backup_paths.dedup();

        let (mut journal, snap_dir) =
            self.begin_transaction(op_name, db, &backup_paths, &affected, opts.now_epoch)?;

        let mut installed_out = Vec::new();
        let mut upgraded_out = Vec::new();
        let mut wrote_any = false;

        for (item, source_repo, verified, payloads) in verified_plan {
            let previous = db.packages.get(&item.metadata.name).cloned();
            let new_paths: BTreeSet<String> =
                verified.files.iter().map(|f| f.path.clone()).collect();

            for (rel_path, (bytes, mode)) in &payloads {
                let existed_before = self.root_dir.join(rel_path).exists();
                write_payload_file(&self.root_dir, rel_path, bytes, *mode)?;
                if !existed_before {
                    journal.newly_created_files.push(rel_path.clone());
                    self.write_active_journal(&journal)?;
                }
                if opts.simulate_interrupt_after_first_file && !wrote_any {
                    return Err(
                        "Simulated mid-transaction interruption (active journal left IN_PROGRESS)"
                            .into(),
                    );
                }
                wrote_any = true;
            }

            if let Some(prev) = &previous {
                for old_f in &prev.files {
                    if !new_paths.contains(&old_f.path) {
                        let p = self.root_dir.join(&old_f.path);
                        if p.exists() {
                            let _ = fs::remove_file(p);
                        }
                    }
                }
                upgraded_out.push(format!("{}-{}", item.metadata.name, item.metadata.version));
            } else {
                installed_out.push(format!("{}-{}", item.metadata.name, item.metadata.version));
            }

            let preserve_explicit = previous.map(|p| p.explicit).unwrap_or(item.explicit);
            db.packages.insert(
                item.metadata.name.clone(),
                InstalledPackageRecord {
                    metadata: verified.metadata,
                    files: verified.files,
                    explicit: preserve_explicit,
                    installed_at_epoch: opts.now_epoch,
                    source_repo,
                    signature_key_id: verified.signature.key_id,
                },
            );
        }

        self.save_db(db)?;
        let tx_id = journal.tx_id.clone();
        self.commit_transaction(journal, &snap_dir)?;

        Ok(TransactionReport {
            tx_id,
            dry_run: false,
            installed: installed_out,
            upgraded: upgraded_out,
            removed: vec![],
            total_download_bytes: 0,
        })
    }

    /// Upgrade specific package(s), or all installed packages if `names` is empty.
    pub fn upgrade(
        &self,
        names: &[String],
        opts: &ExecutionOptions,
    ) -> Result<TransactionReport, String> {
        let db = self.load_db()?;
        let targets: Vec<(String, String)> = if names.is_empty() {
            db.packages
                .keys()
                .map(|n| (n.clone(), "*".to_string()))
                .collect()
        } else {
            for n in names {
                if !db.packages.contains_key(n) {
                    return Err(format!("Cannot upgrade '{n}': package is not installed"));
                }
            }
            names.iter().map(|n| (n.clone(), "*".to_string())).collect()
        };
        if targets.is_empty() {
            return Ok(TransactionReport {
                tx_id: "noop".into(),
                dry_run: opts.dry_run,
                installed: vec![],
                upgraded: vec![],
                removed: vec![],
                total_download_bytes: 0,
            });
        }
        self.install(&targets, opts)
    }

    /// Remove installed package(s), checking that no remaining installed package depends on them.
    pub fn remove(
        &self,
        names: &[String],
        opts: &ExecutionOptions,
    ) -> Result<TransactionReport, String> {
        self.ensure_no_unrecovered_journal()?;
        let mut db = self.load_db()?;
        let removing: BTreeSet<String> = names.iter().cloned().collect();

        for name in &removing {
            if !db.packages.contains_key(name) {
                return Err(format!("Package '{name}' is not installed"));
            }
        }

        for (other_name, rec) in &db.packages {
            if removing.contains(other_name) {
                continue;
            }
            for dep in &rec.metadata.dependencies {
                if removing.contains(&dep.name) {
                    return Err(format!(
                        "Cannot remove '{}': required by installed package '{}'",
                        dep.name, other_name
                    ));
                }
            }
        }

        if opts.dry_run {
            return Ok(TransactionReport {
                tx_id: "dry-run-remove".into(),
                dry_run: true,
                installed: vec![],
                upgraded: vec![],
                removed: removing.into_iter().collect(),
                total_download_bytes: 0,
            });
        }

        let mut backup_paths = Vec::new();
        for name in &removing {
            for f in &db.packages[name].files {
                backup_paths.push(f.path.clone());
            }
        }
        let affected: Vec<String> = removing.iter().cloned().collect();
        let (journal, snap_dir) =
            self.begin_transaction("remove", &db, &backup_paths, &affected, opts.now_epoch)?;

        for name in &removing {
            if let Some(rec) = db.packages.remove(name) {
                for f in &rec.files {
                    let full = self.root_dir.join(&f.path);
                    if full.exists() {
                        let _ = fs::remove_file(&full);
                    }
                }
            }
        }

        self.save_db(&db)?;
        let tx_id = journal.tx_id.clone();
        self.commit_transaction(journal, &snap_dir)?;

        Ok(TransactionReport {
            tx_id,
            dry_run: false,
            installed: vec![],
            upgraded: vec![],
            removed: affected,
            total_download_bytes: 0,
        })
    }

    /// Remove orphaned auto-installed dependencies no longer needed by any explicit package.
    pub fn autoremove(&self, opts: &ExecutionOptions) -> Result<TransactionReport, String> {
        let db = self.load_db()?;
        let mut reachable: BTreeSet<String> = BTreeSet::new();
        let mut queue: Vec<String> = db
            .packages
            .values()
            .filter(|p| p.explicit)
            .map(|p| p.metadata.name.clone())
            .collect();

        while let Some(curr) = queue.pop() {
            if !reachable.insert(curr.clone()) {
                continue;
            }
            if let Some(rec) = db.packages.get(&curr) {
                for dep in &rec.metadata.dependencies {
                    if db.packages.contains_key(&dep.name) {
                        queue.push(dep.name.clone());
                    }
                }
            }
        }

        let orphans: Vec<String> = db
            .packages
            .keys()
            .filter(|name| !reachable.contains(*name))
            .cloned()
            .collect();

        if orphans.is_empty() {
            return Ok(TransactionReport {
                tx_id: "noop".into(),
                dry_run: opts.dry_run,
                installed: vec![],
                upgraded: vec![],
                removed: vec![],
                total_download_bytes: 0,
            });
        }
        self.remove(&orphans, opts)
    }

    /// Recover automatically from an interrupted `IN_PROGRESS` transaction journal.
    pub fn recover(&self) -> Result<String, String> {
        let jp = self.active_journal_path();
        if !jp.exists() {
            return Ok("No interrupted transaction found; database is clean.".into());
        }
        let text = fs::read_to_string(&jp).map_err(|e| e.to_string())?;
        let mut journal: TransactionJournal =
            serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let snap_dir = PathBuf::from(&journal.snapshot_dir);
        self.restore_snapshot(&snap_dir, &journal.newly_created_files)?;

        journal.state = JournalState::RolledBack;
        self.append_tx_log(&journal)?;
        fs::remove_file(&jp).map_err(|e| e.to_string())?;
        Ok(format!(
            "Recovered interrupted transaction {} cleanly from snapshot.",
            journal.tx_id
        ))
    }

    /// Roll back a committed transaction (defaults to the most recent committed transaction).
    pub fn rollback(&self, target_tx_id: Option<&str>) -> Result<String, String> {
        self.ensure_no_unrecovered_journal()?;
        let log_text = fs::read_to_string(self.tx_log_path())
            .map_err(|_| "No committed transactions available to roll back".to_string())?;
        let mut entries: Vec<TransactionJournal> = log_text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect();

        let chosen = match target_tx_id {
            Some(id) => entries
                .iter()
                .rev()
                .find(|j| j.tx_id == id && j.state == JournalState::Committed)
                .cloned(),
            None => entries
                .iter()
                .rev()
                .find(|j| j.state == JournalState::Committed)
                .cloned(),
        }
        .ok_or_else(|| "Requested transaction snapshot not found or already rolled back".to_string())?;

        let snap_dir = PathBuf::from(&chosen.snapshot_dir);
        self.restore_snapshot(&snap_dir, &chosen.newly_created_files)?;

        for entry in &mut entries {
            if entry.tx_id == chosen.tx_id {
                entry.state = JournalState::RolledBack;
            }
        }
        let mut serialized = String::new();
        for e in &entries {
            serialized.push_str(&serde_json::to_string(e).unwrap());
            serialized.push('\n');
        }
        fs::write(self.tx_log_path(), serialized).map_err(|e| e.to_string())?;
        Ok(format!("Rolled back transaction {} successfully.", chosen.tx_id))
    }

    fn restore_snapshot(&self, snap_dir: &Path, newly_created: &[String]) -> Result<(), String> {
        for rel in newly_created {
            let p = self.root_dir.join(rel);
            if p.exists() {
                let _ = fs::remove_file(p);
            }
        }
        let existed_path = snap_dir.join("existed_files.json");
        if existed_path.exists() {
            let existed: Vec<String> =
                serde_json::from_str(&fs::read_to_string(&existed_path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            let backup_root = snap_dir.join("files");
            for rel in existed {
                let src = backup_root.join(&rel);
                let dst = self.root_dir.join(&rel);
                if src.exists() {
                    if let Some(p) = dst.parent() {
                        fs::create_dir_all(p).map_err(|e| e.to_string())?;
                    }
                    fs::copy(&src, &dst).map_err(|e| e.to_string())?;
                }
            }
        }
        let prev_db_path = snap_dir.join("installed.before.json");
        if prev_db_path.exists() {
            fs::copy(&prev_db_path, self.db_path()).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn clean_cache(&self) -> Result<u64, String> {
        let dir = self.root_dir.join("var/cache/ypm/packages");
        let mut freed = 0u64;
        if dir.exists() {
            for entry in fs::read_dir(&dir).map_err(|e| e.to_string())?.flatten() {
                let p = entry.path();
                if p.is_file() {
                    freed += fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    fs::remove_file(&p).map_err(|e| e.to_string())?;
                }
            }
        }
        Ok(freed)
    }
}
