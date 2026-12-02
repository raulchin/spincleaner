use std::{
    collections::{BTreeMap, HashSet},
    path::MAIN_SEPARATOR,
};

use crate::domain::duplicates::{DuplicateReport, ExactGroup, MetadataGroup};

use super::Analyzed;

pub(super) fn build(
    rows: Vec<Analyzed>,
    indexed: usize,
    omitted: u64,
    aliases: usize,
    root_copyable: bool,
) -> DuplicateReport {
    let exact = exact_groups(&rows);
    let possible = possible_groups(&rows);
    let recoverable_bytes = cfg!(unix).then(|| {
        exact
            .iter()
            .filter_map(|group| group.recoverable_bytes)
            .fold(0_u64, u64::saturating_add)
    });
    DuplicateReport {
        separator: MAIN_SEPARATOR,
        root_copyable,
        indexed,
        omitted,
        aliases,
        analyzed: rows.len(),
        hashed: rows.iter().filter(|row| row.digest.is_some()).count(),
        exact,
        possible,
        recoverable_bytes,
    }
}

fn exact_groups(rows: &[Analyzed]) -> Vec<ExactGroup> {
    let mut groups = BTreeMap::new();
    for file in rows {
        if let Some(hash) = file.digest {
            groups
                .entry((file.row.size_bytes, *hash.as_bytes()))
                .or_insert_with(Vec::new)
                .push(file);
        }
    }
    let mut exact: Vec<_> = groups
        .into_values()
        .filter(|group| group.len() > 1)
        .map(|group| ExactGroup {
            recoverable_bytes: estimate(&group),
            files: group.into_iter().map(|file| file.row.clone()).collect(),
        })
        .collect();
    exact.sort_unstable_by_key(|group| group.files.first().map(|row| row.id));
    exact
}

fn estimate(group: &[&Analyzed]) -> Option<u64> {
    // Reservar la mayor contribución da el menor ahorro sin elegir qué archivo conservar.
    let mut keep = 0_u64;
    let mut surplus = 0_u64;
    for file in group {
        let eligible = file.eligible_bytes?;
        surplus = surplus.saturating_add(eligible.min(keep));
        keep = keep.max(eligible);
    }
    Some(surplus)
}

fn possible_groups(rows: &[Analyzed]) -> Vec<MetadataGroup> {
    let mut groups = BTreeMap::new();
    for file in rows {
        if let Some(key) = file.row.metadata.matching_key() {
            groups.entry(key).or_insert_with(Vec::new).push(file);
        }
    }
    groups.into_values().filter_map(metadata_group).collect()
}

fn metadata_group(mut files: Vec<&Analyzed>) -> Option<MetadataGroup> {
    let mut seen = HashSet::new();
    files.retain(|file| {
        file.digest
            .is_none_or(|hash| seen.insert((file.row.size_bytes, hash)))
    });
    (files.len() > 1).then(|| MetadataGroup {
        files: files.into_iter().map(|file| file.row.clone()).collect(),
    })
}
