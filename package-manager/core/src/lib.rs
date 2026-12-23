//! YOHADOS Package Manager (YPM) — Core Data Structures, Version Constraints,
//! Reproducible `.ypm` Container Builder, and Integrity Verifier.

use flate2::read::GzDecoder;
use flate2::GzBuilder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use ypm_signatures::{sha256_bytes, sign_bytes, DetachedSignature, TrustedKeyring};

pub const YPM_FORMAT_MAGIC: &str = "ypm-v1\n";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub revision: u64,
}

impl Version {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("Empty version string".into());
        }
        let (ver_part, rev_part) = match trimmed.split_once('-') {
            Some((v, r)) => (v, Some(r)),
            None => (trimmed, None),
        };
        let nums: Vec<&str> = ver_part.split('.').collect();
        if nums.is_empty() || nums.len() > 3 {
            return Err(format!("Invalid version format '{trimmed}'"));
        }
        let major = nums[0]
            .parse::<u64>()
            .map_err(|_| format!("Invalid major version in '{trimmed}'"))?;
        let minor = if nums.len() >= 2 {
            nums[1]
                .parse::<u64>()
                .map_err(|_| format!("Invalid minor version in '{trimmed}'"))?
        } else {
            0
        };
        let patch = if nums.len() == 3 {
            nums[2]
                .parse::<u64>()
                .map_err(|_| format!("Invalid patch version in '{trimmed}'"))?
        } else {
            0
        };
        let revision = match rev_part {
            Some(r) => r
                .parse::<u64>()
                .map_err(|_| format!("Invalid package revision in '{trimmed}'"))?,
            None => 1,
        };
        Ok(Self {
            major,
            minor,
            patch,
            revision,
        })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch, self.revision).cmp(&(
            other.major,
            other.minor,
            other.patch,
            other.revision,
        ))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}.{}.{}-{}",
            self.major, self.minor, self.patch, self.revision
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ConstraintOp {
    Any,
    Eq(Version),
    Gt(Version),
    Ge(Version),
    Lt(Version),
    Le(Version),
    Caret(Version),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionConstraint {
    clauses: Vec<ConstraintOp>,
}

impl VersionConstraint {
    pub fn parse(expr: &str) -> Result<Self, String> {
        let trimmed = expr.trim();
        if trimmed.is_empty() || trimmed == "*" {
            return Ok(Self {
                clauses: vec![ConstraintOp::Any],
            });
        }
        let mut clauses = Vec::new();
        for part in trimmed.split(',') {
            let p = part.trim();
            if p.is_empty() || p == "*" {
                clauses.push(ConstraintOp::Any);
            } else if let Some(rest) = p.strip_prefix(">=") {
                clauses.push(ConstraintOp::Ge(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix("<=") {
                clauses.push(ConstraintOp::Le(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('>') {
                clauses.push(ConstraintOp::Gt(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('<') {
                clauses.push(ConstraintOp::Lt(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('=') {
                clauses.push(ConstraintOp::Eq(Version::parse(rest)?));
            } else if let Some(rest) = p.strip_prefix('^') {
                clauses.push(ConstraintOp::Caret(Version::parse(rest)?));
            } else {
                clauses.push(ConstraintOp::Eq(Version::parse(p)?));
            }
        }
        Ok(Self { clauses })
    }

    pub fn matches(&self, v: &Version) -> bool {
        self.clauses.iter().all(|c| match c {
            ConstraintOp::Any => true,
            ConstraintOp::Eq(t) => v == t,
            ConstraintOp::Gt(t) => v > t,
            ConstraintOp::Ge(t) => v >= t,
            ConstraintOp::Lt(t) => v < t,
            ConstraintOp::Le(t) => v <= t,
            ConstraintOp::Caret(t) => {
                if t.major > 0 {
                    v >= t && v.major == t.major
                } else {
                    v >= t && v.major == 0 && v.minor == t.minor
                }
            }
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DependencySpec {
    pub name: String,
    #[serde(default = "default_any_constraint")]
    pub constraint: String,
}

fn default_any_constraint() -> String {
    "*".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileManifestEntry {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    pub mode: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackageMetadata {
    pub name: String,
    pub version: String,
    pub architecture: String,
    pub channel: String,
    pub category: String,
    pub summary: String,
    pub description: String,
    pub license: String,
    pub installed_size: u64,
    #[serde(default)]
    pub dependencies: Vec<DependencySpec>,
    #[serde(default)]
    pub conflicts: Vec<String>,
    #[serde(default)]
    pub provides: Vec<String>,
    #[serde(default)]
    pub declarative_hooks: Vec<String>,
}

impl PackageMetadata {
    pub fn parsed_version(&self) -> Result<Version, String> {
        Version::parse(&self.version)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedPackageArchive {
    pub metadata: PackageMetadata,
    pub files: Vec<FileManifestEntry>,
    pub signature: DetachedSignature,
    pub archive_sha256: String,
    pub archive_size: u64,
}

fn collect_sorted_files(root: &Path, current: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if !current.exists() {
        return Ok(());
    }
    let mut entries: Vec<_> = fs::read_dir(current)
        .map_err(|e| format!("Failed reading {}: {e}", current.display()))?
        .filter_map(Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let p = entry.path();
        let ft = entry
            .file_type()
            .map_err(|e| format!("Failed stat {}: {e}", p.display()))?;
        if ft.is_dir() {
            collect_sorted_files(root, &p, out)?;
        } else if ft.is_file() {
            let rel = p
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_path_buf();
            out.push(rel);
        }
    }
    Ok(())
}

fn sanitize_relative_path(rel: &Path) -> Result<String, String> {
    let mut parts = Vec::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(os) => {
                let s = os
                    .to_str()
                    .ok_or_else(|| "Non-UTF8 path inside package".to_string())?;
                if s.is_empty() {
                    continue;
                }
                parts.push(s);
            }
            _ => {
                return Err(format!(
                    "Unsafe path component in package entry: {}",
                    rel.display()
                ))
            }
        }
    }
    if parts.is_empty() {
        return Err("Empty relative file path in package".into());
    }
    Ok(parts.join("/"))
}

pub fn signed_envelope_bytes(metadata_json: &[u8], files_manifest_json: &[u8]) -> Vec<u8> {
    let mut combined = Vec::with_capacity(metadata_json.len() + files_manifest_json.len() + 1);
    combined.extend_from_slice(metadata_json);
    combined.push(b'\n');
    combined.extend_from_slice(files_manifest_json);
    combined
}

fn append_deterministic_bytes<W: Write>(
    builder: &mut tar::Builder<W>,
    archive_path: &str,
    data: &[u8],
    mode: u32,
) -> Result<(), String> {
    let mut header = tar::Header::new_gnu();
    header.set_size(data.len() as u64);
    header.set_mode(mode);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header
        .set_username("root")
        .map_err(|e| format!("tar header username: {e}"))?;
    header
        .set_groupname("root")
        .map_err(|e| format!("tar header groupname: {e}"))?;
    header.set_cksum();
    builder
        .append_data(&mut header, archive_path, data)
        .map_err(|e| format!("tar append {archive_path}: {e}"))
}

/// Build a bit-for-bit reproducible, Ed25519-signed `.ypm` package archive.
pub fn build_package_archive(
    mut metadata: PackageMetadata,
    payload_dir: &Path,
    output_ypm: &Path,
    secret_key_hex: &str,
    signed_at_epoch: u64,
) -> Result<VerifiedPackageArchive, String> {
    let _ = metadata.parsed_version()?;
    let mut rel_files = Vec::new();
    collect_sorted_files(payload_dir, payload_dir, &mut rel_files)?;

    let mut manifest = Vec::new();
    let mut payload_blobs: Vec<(String, Vec<u8>, u32)> = Vec::new();
    let mut total_size = 0u64;

    for rel in rel_files {
        let norm = sanitize_relative_path(&rel)?;
        let full = payload_dir.join(&rel);
        let bytes = fs::read(&full).map_err(|e| format!("Read {}: {e}", full.display()))?;
        let digest = sha256_bytes(&bytes);
        let size = bytes.len() as u64;
        total_size += size;
        #[cfg(unix)]
        let mode = {
            use std::os::unix::fs::PermissionsExt;
            let m = fs::metadata(&full)
                .map(|md| md.permissions().mode() & 0o777)
                .unwrap_or(0o644);
            if m & 0o111 != 0 { 0o755 } else { 0o644 }
        };
        #[cfg(not(unix))]
        let mode = if norm.starts_with("usr/bin/") || norm.starts_with("bin/") || norm.ends_with(".sh") {
            0o755
        } else {
            0o644
        };
        manifest.push(FileManifestEntry {
            path: norm.clone(),
            sha256: digest,
            size,
            mode,
        });
        payload_blobs.push((norm, bytes, mode));
    }

    payload_blobs.sort_by(|a, b| a.0.cmp(&b.0));
    manifest.sort_by(|a, b| a.path.cmp(&b.path));
    metadata.installed_size = total_size;

    let metadata_bytes =
        serde_json::to_vec_pretty(&metadata).map_err(|e| format!("Serialize metadata: {e}"))?;
    let files_bytes =
        serde_json::to_vec_pretty(&manifest).map_err(|e| format!("Serialize manifest: {e}"))?;
    let envelope = signed_envelope_bytes(&metadata_bytes, &files_bytes);
    let signature = sign_bytes(secret_key_hex, &envelope, signed_at_epoch)
        .map_err(|e| format!("Sign package: {e}"))?;
    let sig_bytes =
        serde_json::to_vec_pretty(&signature).map_err(|e| format!("Serialize sig: {e}"))?;

    if let Some(parent) = output_ypm.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Create output dir: {e}"))?;
    }

    let mut raw_gz = Vec::new();
    {
        let gz = GzBuilder::new()
            .mtime(0)
            .write(&mut raw_gz, Compression::default());
        let mut tar_builder = tar::Builder::new(gz);

        append_deterministic_bytes(
            &mut tar_builder,
            "YPM_FORMAT",
            YPM_FORMAT_MAGIC.as_bytes(),
            0o644,
        )?;
        append_deterministic_bytes(&mut tar_builder, "METADATA.json", &metadata_bytes, 0o644)?;
        append_deterministic_bytes(&mut tar_builder, "FILES.sha256", &files_bytes, 0o644)?;
        append_deterministic_bytes(&mut tar_builder, "SIGNATURE.ed25519", &sig_bytes, 0o644)?;

        for (norm, bytes, mode) in &payload_blobs {
            let entry_path = format!("payload/{norm}");
            append_deterministic_bytes(&mut tar_builder, &entry_path, bytes, *mode)?;
        }

        let gz_finished = tar_builder
            .into_inner()
            .map_err(|e| format!("Finalize tar: {e}"))?;
        gz_finished
            .finish()
            .map_err(|e| format!("Finalize gzip: {e}"))?;
    }

    fs::write(output_ypm, &raw_gz)
        .map_err(|e| format!("Write {}: {e}", output_ypm.display()))?;

    let archive_sha256 = sha256_bytes(&raw_gz);
    let archive_size = raw_gz.len() as u64;

    Ok(VerifiedPackageArchive {
        metadata,
        files: manifest,
        signature,
        archive_sha256,
        archive_size,
    })
}

/// Inspect, cryptographically verify, and integrity-check every payload file inside a `.ypm` archive.
pub fn verify_package_archive(
    archive_path: &Path,
    keyring: &TrustedKeyring,
    expected_archive_sha256: Option<&str>,
    pinned_key_id: Option<&str>,
) -> Result<(VerifiedPackageArchive, BTreeMap<String, (Vec<u8>, u32)>), String> {
    let raw = fs::read(archive_path)
        .map_err(|e| format!("Failed reading archive {}: {e}", archive_path.display()))?;
    let archive_sha256 = sha256_bytes(&raw);
    if let Some(exp) = expected_archive_sha256 {
        if archive_sha256 != exp {
            return Err(format!(
                "Corrupted package archive SHA-256: expected {exp}, got {archive_sha256}"
            ));
        }
    }

    let gz = GzDecoder::new(raw.as_slice());
    let mut archive = tar::Archive::new(gz);

    let mut magic_ok = false;
    let mut metadata_bytes: Option<Vec<u8>> = None;
    let mut files_bytes: Option<Vec<u8>> = None;
    let mut sig_bytes: Option<Vec<u8>> = None;
    let mut payloads: BTreeMap<String, (Vec<u8>, u32)> = BTreeMap::new();

    let entries = archive
        .entries()
        .map_err(|e| format!("Corrupted tar header: {e}"))?;

    for entry_res in entries {
        let mut entry = entry_res.map_err(|e| format!("Corrupted tar stream: {e}"))?;
        let path = entry
            .path()
            .map_err(|e| format!("Invalid entry path: {e}"))?
            .into_owned();
        let clean = sanitize_relative_path(&path)?;
        let mode = entry.header().mode().unwrap_or(0o644) & 0o777;
        let mut buf = Vec::new();
        entry
            .read_to_end(&mut buf)
            .map_err(|e| format!("Corrupted compressed payload in {clean}: {e}"))?;

        match clean.as_str() {
            "YPM_FORMAT" => {
                if buf == YPM_FORMAT_MAGIC.as_bytes() {
                    magic_ok = true;
                } else {
                    return Err("Unsupported YPM_FORMAT magic header".into());
                }
            }
            "METADATA.json" => metadata_bytes = Some(buf),
            "FILES.sha256" => files_bytes = Some(buf),
            "SIGNATURE.ed25519" => sig_bytes = Some(buf),
            other if other.starts_with("payload/") => {
                let rel = other.trim_start_matches("payload/").to_string();
                let _ = sanitize_relative_path(Path::new(&rel))?;
                payloads.insert(rel, (buf, mode));
            }
            other => return Err(format!("Unexpected entry in .ypm container: {other}")),
        }
    }

    if !magic_ok {
        return Err("Missing YPM_FORMAT magic header".into());
    }
    let meta_raw = metadata_bytes.ok_or_else(|| "Missing METADATA.json".to_string())?;
    let files_raw = files_bytes.ok_or_else(|| "Missing FILES.sha256".to_string())?;
    let sig_raw = sig_bytes.ok_or_else(|| "Missing SIGNATURE.ed25519".to_string())?;

    let signature: DetachedSignature = serde_json::from_slice(&sig_raw)
        .map_err(|e| format!("Malformed SIGNATURE.ed25519: {e}"))?;
    let envelope = signed_envelope_bytes(&meta_raw, &files_raw);
    keyring
        .verify_bytes(&envelope, &signature, pinned_key_id)
        .map_err(|e| format!("Package signature verification failed: {e}"))?;

    let metadata: PackageMetadata = serde_json::from_slice(&meta_raw)
        .map_err(|e| format!("Malformed METADATA.json: {e}"))?;
    let _ = metadata.parsed_version()?;
    let files: Vec<FileManifestEntry> = serde_json::from_slice(&files_raw)
        .map_err(|e| format!("Malformed FILES.sha256: {e}"))?;

    if files.len() != payloads.len() {
        return Err(format!(
            "File count mismatch in package {}: manifest lists {}, archive contains {}",
            metadata.name,
            files.len(),
            payloads.len()
        ));
    }

    for f in &files {
        let (blob, _) = payloads
            .get(&f.path)
            .ok_or_else(|| format!("Missing payload file declared in manifest: {}", f.path))?;
        if blob.len() as u64 != f.size {
            return Err(format!(
                "File size mismatch for {}: expected {}, got {}",
                f.path,
                f.size,
                blob.len()
            ));
        }
        let actual_sha = sha256_bytes(blob);
        if actual_sha != f.sha256 {
            return Err(format!(
                "File SHA-256 mismatch for {}: expected {}, got {}",
                f.path, f.sha256, actual_sha
            ));
        }
    }

    let verified = VerifiedPackageArchive {
        metadata,
        files,
        signature,
        archive_sha256,
        archive_size: raw.len() as u64,
    };
    Ok((verified, payloads))
}

pub fn write_payload_file(target_root: &Path, rel_path: &str, data: &[u8], mode: u32) -> Result<(), String> {
    let clean = sanitize_relative_path(Path::new(rel_path))?;
    let dest = target_root.join(&clean);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Create parent dir {}: {e}", parent.display()))?;
    }
    let tmp = dest.with_extension("ypm-tmp");
    {
        let mut f = File::create(&tmp)
            .map_err(|e| format!("Create temp file {}: {e}", tmp.display()))?;
        f.write_all(data)
            .map_err(|e| format!("Write temp file {}: {e}", tmp.display()))?;
        f.sync_all()
            .map_err(|e| format!("Sync temp file {}: {e}", tmp.display()))?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp, fs::Permissions::from_mode(mode));
    }
    #[cfg(not(unix))]
    let _ = mode;
    fs::rename(&tmp, &dest)
        .map_err(|e| format!("Atomic rename {} -> {}: {e}", tmp.display(), dest.display()))?;
    Ok(())
}
