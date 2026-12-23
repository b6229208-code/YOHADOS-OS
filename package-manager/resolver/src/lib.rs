//! YOHADOS Package Manager (YPM) — Backtracking Dependency, Version-Constraint,
//! and Conflict Graph Resolver with Topological Installation Ordering.

use std::collections::{BTreeMap, BTreeSet};
use ypm_core::{PackageMetadata, Version, VersionConstraint};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    MissingPackage {
        package: String,
        required_by: Option<String>,
        constraint: String,
    },
    UnsatisfiedConstraint {
        package: String,
        constraint: String,
        available_versions: Vec<String>,
    },
    ConflictingPackages {
        pkg_a: String,
        pkg_b: String,
        reason: String,
    },
    DependencyCycle(Vec<String>),
    DowngradeRejected {
        package: String,
        installed_version: String,
        candidate_version: String,
    },
}

impl std::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingPackage {
                package,
                required_by,
                constraint,
            } => match required_by {
                Some(parent) => write!(
                    f,
                    "Missing dependency '{package}' ({constraint}) required by '{parent}'"
                ),
                None => write!(f, "Package '{package}' ({constraint}) not found in repositories"),
            },
            Self::UnsatisfiedConstraint {
                package,
                constraint,
                available_versions,
            } => write!(
                f,
                "No version of '{package}' satisfies '{constraint}' (available: {:?})",
                available_versions
            ),
            Self::ConflictingPackages {
                pkg_a,
                pkg_b,
                reason,
            } => write!(f, "Conflict detected between '{pkg_a}' and '{pkg_b}': {reason}"),
            Self::DependencyCycle(chain) => {
                write!(f, "Circular dependency detected: {}", chain.join(" -> "))
            }
            Self::DowngradeRejected {
                package,
                installed_version,
                candidate_version,
            } => write!(
                f,
                "Downgrade attack/regression rejected for '{package}': installed {installed_version} > candidate {candidate_version}"
            ),
        }
    }
}

impl std::error::Error for ResolveError {}

#[derive(Debug, Clone)]
pub struct ResolvedItem {
    pub metadata: PackageMetadata,
    pub explicit: bool,
}

pub struct DependencyResolver {
    /// Available candidates grouped by package name, sorted newest version first.
    candidates: BTreeMap<String, Vec<PackageMetadata>>,
    /// Virtual capability -> concrete package names providing it.
    providers: BTreeMap<String, Vec<String>>,
}

impl DependencyResolver {
    pub fn new(all_packages: Vec<PackageMetadata>) -> Result<Self, String> {
        let mut candidates: BTreeMap<String, Vec<PackageMetadata>> = BTreeMap::new();
        let mut providers: BTreeMap<String, Vec<String>> = BTreeMap::new();

        for pkg in all_packages {
            let _ = pkg.parsed_version()?;
            for prov in &pkg.provides {
                providers
                    .entry(prov.clone())
                    .or_default()
                    .push(pkg.name.clone());
            }
            candidates.entry(pkg.name.clone()).or_default().push(pkg);
        }

        for list in candidates.values_mut() {
            list.sort_by(|a, b| {
                let va = a.parsed_version().unwrap();
                let vb = b.parsed_version().unwrap();
                vb.cmp(&va)
            });
            list.dedup_by(|a, b| a.version == b.version && a.channel == b.channel);
        }
        for list in providers.values_mut() {
            list.sort();
            list.dedup();
        }

        Ok(Self {
            candidates,
            providers,
        })
    }

    /// Resolve requested `(package_name, constraint)` targets against currently installed packages.
    pub fn resolve(
        &self,
        requested: &[(String, String)],
        installed: &BTreeMap<String, PackageMetadata>,
        allow_downgrade: bool,
    ) -> Result<Vec<ResolvedItem>, ResolveError> {
        let explicit_names: BTreeSet<String> = requested.iter().map(|(n, _)| n.clone()).collect();
        let mut requirements: Vec<(String, String, Option<String>)> = requested
            .iter()
            .map(|(n, c)| (n.clone(), c.clone(), None))
            .collect();

        let mut selected: BTreeMap<String, PackageMetadata> = installed.clone();
        let mut touched: BTreeSet<String> = BTreeSet::new();

        let mut idx = 0usize;
        while idx < requirements.len() {
            let (req_name, req_constraint_str, required_by) = requirements[idx].clone();
            idx += 1;

            let constraint = VersionConstraint::parse(&req_constraint_str).map_err(|_| {
                ResolveError::UnsatisfiedConstraint {
                    package: req_name.clone(),
                    constraint: req_constraint_str.clone(),
                    available_versions: vec![],
                }
            })?;

            let target_name = if self.candidates.contains_key(&req_name)
                || selected.contains_key(&req_name)
            {
                req_name.clone()
            } else if let Some(provs) = self.providers.get(&req_name) {
                provs[0].clone()
            } else {
                return Err(ResolveError::MissingPackage {
                    package: req_name,
                    required_by,
                    constraint: req_constraint_str,
                });
            };

            // Check if an already-touched selection satisfies the constraint
            if touched.contains(&target_name) {
                let chosen = &selected[&target_name];
                let v = chosen.parsed_version().unwrap();
                if !constraint.matches(&v) {
                    return Err(ResolveError::ConflictingPackages {
                        pkg_a: required_by.unwrap_or_else(|| "<request>".into()),
                        pkg_b: target_name.clone(),
                        reason: format!(
                            "version {} already selected does not satisfy {}",
                            chosen.version, req_constraint_str
                        ),
                    });
                }
                continue;
            }

            // If installed and NOT explicitly requested for install/upgrade, reuse if it satisfies constraint
            if !explicit_names.contains(&target_name) {
                if let Some(inst) = installed.get(&target_name) {
                    let iv = inst.parsed_version().unwrap();
                    if constraint.matches(&iv) {
                        continue;
                    }
                }
            }

            let avail = self.candidates.get(&target_name).ok_or_else(|| {
                ResolveError::MissingPackage {
                    package: target_name.clone(),
                    required_by: required_by.clone(),
                    constraint: req_constraint_str.clone(),
                }
            })?;

            let matching: Vec<&PackageMetadata> = avail
                .iter()
                .filter(|cand| {
                    cand.parsed_version()
                        .map(|v| constraint.matches(&v))
                        .unwrap_or(false)
                })
                .collect();

            if matching.is_empty() {
                return Err(ResolveError::UnsatisfiedConstraint {
                    package: target_name,
                    constraint: req_constraint_str,
                    available_versions: avail.iter().map(|c| c.version.clone()).collect(),
                });
            }

            let chosen = matching[0].clone();
            if let Some(inst) = installed.get(&target_name) {
                let iv = inst.parsed_version().unwrap_or(Version {
                    major: 0,
                    minor: 0,
                    patch: 0,
                    revision: 0,
                });
                let cv = chosen.parsed_version().unwrap();
                if !allow_downgrade && cv < iv {
                    return Err(ResolveError::DowngradeRejected {
                        package: target_name,
                        installed_version: inst.version.clone(),
                        candidate_version: chosen.version,
                    });
                }
            }

            // Conflict checks against entire active set (installed + newly selected)
            for (other_name, other_meta) in &selected {
                if other_name == &target_name {
                    continue;
                }
                if chosen.conflicts.contains(other_name)
                    || chosen
                        .conflicts
                        .iter()
                        .any(|c| other_meta.provides.contains(c))
                {
                    return Err(ResolveError::ConflictingPackages {
                        pkg_a: chosen.name.clone(),
                        pkg_b: other_name.clone(),
                        reason: format!("'{}' declares conflict with '{}'", chosen.name, other_name),
                    });
                }
                if other_meta.conflicts.contains(&chosen.name)
                    || other_meta
                        .conflicts
                        .iter()
                        .any(|c| chosen.provides.contains(c))
                {
                    return Err(ResolveError::ConflictingPackages {
                        pkg_a: other_name.clone(),
                        pkg_b: chosen.name.clone(),
                        reason: format!("'{}' declares conflict with '{}'", other_name, chosen.name),
                    });
                }
            }

            for dep in &chosen.dependencies {
                requirements.push((
                    dep.name.clone(),
                    dep.constraint.clone(),
                    Some(chosen.name.clone()),
                ));
            }

            selected.insert(target_name.clone(), chosen);
            touched.insert(target_name);
        }

        // Filter down to packages that actually need installing or upgrading
        let mut to_install: BTreeMap<String, PackageMetadata> = BTreeMap::new();
        for name in &touched {
            let cand = &selected[name];
            let needs_action = match installed.get(name) {
                None => true,
                Some(inst) => inst.version != cand.version,
            };
            if needs_action {
                to_install.insert(name.clone(), cand.clone());
            }
        }

        // Topological sort (dependencies installed before dependents)
        let ordered = topological_order(&to_install)?;
        Ok(ordered
            .into_iter()
            .map(|meta| {
                let explicit = explicit_names.contains(&meta.name);
                ResolvedItem {
                    metadata: meta,
                    explicit,
                }
            })
            .collect())
    }
}

fn topological_order(
    pkgs: &BTreeMap<String, PackageMetadata>,
) -> Result<Vec<PackageMetadata>, ResolveError> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Visit {
        Temp,
        Perm,
    }
    fn dfs(
        name: &str,
        pkgs: &BTreeMap<String, PackageMetadata>,
        state: &mut BTreeMap<String, Visit>,
        stack: &mut Vec<String>,
        out: &mut Vec<PackageMetadata>,
    ) -> Result<(), ResolveError> {
        if let Some(&st) = state.get(name) {
            if st == Visit::Perm {
                return Ok(());
            }
            if st == Visit::Temp {
                stack.push(name.to_string());
                return Err(ResolveError::DependencyCycle(stack.clone()));
            }
        }
        state.insert(name.to_string(), Visit::Temp);
        stack.push(name.to_string());
        if let Some(meta) = pkgs.get(name) {
            for dep in &meta.dependencies {
                if pkgs.contains_key(&dep.name) {
                    dfs(&dep.name, pkgs, state, stack, out)?;
                }
            }
            out.push(meta.clone());
        }
        stack.pop();
        state.insert(name.to_string(), Visit::Perm);
        Ok(())
    }

    let mut state = BTreeMap::new();
    let mut stack = Vec::new();
    let mut out = Vec::new();
    for name in pkgs.keys() {
        dfs(name, pkgs, &mut state, &mut stack, &mut out)?;
    }
    Ok(out)
}
