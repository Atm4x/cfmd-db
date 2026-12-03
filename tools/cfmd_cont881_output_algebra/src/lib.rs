use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cell {
    I64(i64),
    Text(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Origin {
    pub relation: u64,
    pub revision: u64,
    pub slot: u64,
    pub generation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRow {
    pub origin: Origin,
    pub row: Vec<Cell>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRelation {
    pub revision: u64,
    pub rows: Vec<SourceRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinnedSources {
    pub epoch: u64,
    pub relations: BTreeMap<u64, SourceRelation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Scan(u64),
    FilterEqual {
        input: Box<Self>,
        column: usize,
        value: Cell,
    },
    FilterColumns {
        input: Box<Self>,
        left: usize,
        right: usize,
    },
    Project {
        input: Box<Self>,
        columns: Vec<usize>,
    },
    JoinEqual {
        left: Box<Self>,
        right: Box<Self>,
        left_column: usize,
        right_column: usize,
    },
    GroupCount {
        input: Box<Self>,
        columns: Vec<usize>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputEvent {
    pub sequence: u64,
    pub lineage: Vec<Origin>,
    pub row: Vec<Cell>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputImage {
    pub epoch: u64,
    pub query: Expr,
    pub events: Vec<OutputEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DerivedOccurrence {
    pub lineage: Vec<Origin>,
    pub row: Vec<Cell>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputDelta {
    pub removed: Vec<DerivedOccurrence>,
    pub inserted: Vec<DerivedOccurrence>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivationError {
    UnknownSource,
    InvalidSourceIdentity,
    InvalidColumn,
    Overflow,
    InvalidImage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Derived {
    lineage: Vec<Origin>,
    row: Vec<Cell>,
}

impl PinnedSources {
    fn validate(&self) -> Result<(), DerivationError> {
        let mut identities = BTreeSet::new();
        for (&relation, source) in &self.relations {
            if source.revision > self.epoch {
                return Err(DerivationError::InvalidSourceIdentity);
            }
            for occurrence in &source.rows {
                if occurrence.origin.relation != relation
                    || occurrence.origin.revision != source.revision
                    || !identities.insert(occurrence.origin)
                {
                    return Err(DerivationError::InvalidSourceIdentity);
                }
            }
        }
        Ok(())
    }

    fn eval(&self, query: &Expr) -> Result<Vec<Derived>, DerivationError> {
        match query {
            Expr::Scan(relation) => {
                let source = self
                    .relations
                    .get(relation)
                    .ok_or(DerivationError::UnknownSource)?;
                Ok(source
                    .rows
                    .iter()
                    .map(|row| Derived {
                        lineage: vec![row.origin],
                        row: row.row.clone(),
                    })
                    .collect())
            }
            Expr::FilterEqual {
                input,
                column,
                value,
            } => self
                .eval(input)?
                .into_iter()
                .filter_map(|event| match event.row.get(*column) {
                    Some(actual) if actual == value => Some(Ok(event)),
                    Some(_) => None,
                    None => Some(Err(DerivationError::InvalidColumn)),
                })
                .collect(),
            Expr::FilterColumns { input, left, right } => self
                .eval(input)?
                .into_iter()
                .filter_map(
                    |event| match (event.row.get(*left), event.row.get(*right)) {
                        (Some(a), Some(b)) if a == b => Some(Ok(event)),
                        (Some(_), Some(_)) => None,
                        _ => Some(Err(DerivationError::InvalidColumn)),
                    },
                )
                .collect(),
            Expr::Project { input, columns } => self
                .eval(input)?
                .into_iter()
                .map(|event| {
                    let row = columns
                        .iter()
                        .map(|&index| {
                            event
                                .row
                                .get(index)
                                .cloned()
                                .ok_or(DerivationError::InvalidColumn)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(Derived {
                        row,
                        lineage: event.lineage,
                    })
                })
                .collect(),
            Expr::JoinEqual {
                left,
                right,
                left_column,
                right_column,
            } => {
                let left_rows = self.eval(left)?;
                let right_rows = self.eval(right)?;
                let mut result = Vec::new();
                for left in left_rows {
                    let l = left
                        .row
                        .get(*left_column)
                        .ok_or(DerivationError::InvalidColumn)?;
                    for right in &right_rows {
                        let r = right
                            .row
                            .get(*right_column)
                            .ok_or(DerivationError::InvalidColumn)?;
                        if l == r {
                            let mut lineage = left.lineage.clone();
                            lineage.extend_from_slice(&right.lineage);
                            let mut row = left.row.clone();
                            row.extend_from_slice(&right.row);
                            result.push(Derived { lineage, row });
                        }
                    }
                }
                Ok(result)
            }
            Expr::GroupCount { input, columns } => {
                let mut groups = BTreeMap::<Vec<Cell>, (i64, Vec<Origin>)>::new();
                for event in self.eval(input)? {
                    let key = columns
                        .iter()
                        .map(|&index| {
                            event
                                .row
                                .get(index)
                                .cloned()
                                .ok_or(DerivationError::InvalidColumn)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let entry = groups.entry(key).or_insert((0, Vec::new()));
                    entry.0 = entry.0.checked_add(1).ok_or(DerivationError::Overflow)?;
                    entry.1.extend(event.lineage);
                }
                Ok(groups
                    .into_iter()
                    .map(|(mut row, (count, lineage))| {
                        row.push(Cell::I64(count));
                        Derived { lineage, row }
                    })
                    .collect())
            }
        }
    }

    /// Derive every represented output from pinned source occurrences, not row equality.
    /// This is an R&D reference law; it does not issue production WAL/415 events.
    pub fn issue(&self, query: Expr) -> Result<OutputImage, DerivationError> {
        self.validate()?;
        let events = self
            .eval(&query)?
            .into_iter()
            .enumerate()
            .map(|(index, event)| {
                Ok(OutputEvent {
                    sequence: u64::try_from(index).map_err(|_| DerivationError::Overflow)?,
                    lineage: event.lineage,
                    row: event.row,
                })
            })
            .collect::<Result<Vec<_>, DerivationError>>()?;
        Ok(OutputImage {
            epoch: self.epoch,
            query,
            events,
        })
    }

    /// Re-derive operator output under two independently pinned physical epochs.
    /// The delta is keyed by full source lineage and representation, never by
    /// output row equality alone. Aggregates changing support cause remove+insert.
    pub fn output_delta(
        &self,
        successor: &Self,
        query: &Expr,
    ) -> Result<OutputDelta, DerivationError> {
        if successor.epoch <= self.epoch {
            return Err(DerivationError::InvalidSourceIdentity);
        }
        let before = self.issue(query.clone())?;
        let after = successor.issue(query.clone())?;
        let mut old = BTreeMap::<DerivedOccurrence, usize>::new();
        let mut new = BTreeMap::<DerivedOccurrence, usize>::new();
        for event in before.events {
            let key = DerivedOccurrence {
                lineage: event.lineage,
                row: event.row,
            };
            *old.entry(key).or_default() += 1;
        }
        for event in after.events {
            let key = DerivedOccurrence {
                lineage: event.lineage,
                row: event.row,
            };
            *new.entry(key).or_default() += 1;
        }
        let mut removed = Vec::new();
        let mut inserted = Vec::new();
        for (key, amount) in &old {
            let difference = amount.saturating_sub(*new.get(key).unwrap_or(&0));
            removed.extend(std::iter::repeat_n(key.clone(), difference));
        }
        for (key, amount) in &new {
            let difference = amount.saturating_sub(*old.get(key).unwrap_or(&0));
            inserted.extend(std::iter::repeat_n(key.clone(), difference));
        }
        Ok(OutputDelta { removed, inserted })
    }

    /// Admission recomputes the complete identity+representation+order algebra.
    /// An image's own checksum or values cannot establish source authority.
    pub fn admit(&self, query: &Expr, candidate: &OutputImage) -> Result<(), DerivationError> {
        if candidate.epoch != self.epoch || &candidate.query != query {
            return Err(DerivationError::InvalidImage);
        }
        let expected = self.issue(query.clone())?;
        if &expected != candidate {
            return Err(DerivationError::InvalidImage);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned() -> PinnedSources {
        let create = |relation, slot, generation, n| SourceRow {
            origin: Origin {
                relation,
                revision: 17,
                slot,
                generation,
            },
            row: vec![Cell::I64(n), Cell::Text("opaque".into())],
        };
        PinnedSources {
            epoch: 17,
            relations: BTreeMap::from([
                (
                    1,
                    SourceRelation {
                        revision: 17,
                        rows: vec![create(1, 3, 1, 7), create(1, 8, 2, 7), create(1, 9, 1, 10)],
                    },
                ),
                (
                    2,
                    SourceRelation {
                        revision: 17,
                        rows: vec![create(2, 3, 5, 7), create(2, 4, 1, 7)],
                    },
                ),
            ]),
        }
    }

    fn projection() -> Expr {
        Expr::Project {
            input: Box::new(Expr::Scan(1)),
            columns: vec![0],
        }
    }

    #[test]
    fn projection_retains_distinct_bag_occurrences_under_identical_values() {
        let src = pinned();
        let image = src.issue(projection()).unwrap();
        assert_eq!(image.events.len(), 3);
        assert_eq!(image.events[0].row, image.events[1].row);
        assert_ne!(image.events[0].lineage, image.events[1].lineage);
        assert!(src.admit(&projection(), &image).is_ok());
    }

    #[test]
    fn changed_projected_representation_is_rejected() {
        let src = pinned();
        let mut image = src.issue(projection()).unwrap();
        image.events[1].row = vec![Cell::I64(19)];
        assert_eq!(
            src.admit(&projection(), &image),
            Err(DerivationError::InvalidImage)
        );
    }

    #[test]
    fn lost_duplicated_and_reordered_occurrences_are_rejected() {
        let src = pinned();
        let image = src.issue(projection()).unwrap();
        let mut removed = image.clone();
        removed.events.remove(1);
        let mut duplicate = image.clone();
        duplicate.events[1] = duplicate.events[0].clone();
        let mut reordered = image.clone();
        reordered.events.swap(0, 1);
        for bad in [removed, duplicate, reordered] {
            assert_eq!(
                src.admit(&projection(), &bad),
                Err(DerivationError::InvalidImage)
            );
        }
    }

    #[test]
    fn aba_generation_and_source_revision_are_bound_to_pinned_epoch() {
        let src = pinned();
        let original = src.issue(projection()).unwrap();
        let mut aba = src.clone();
        aba.relations.get_mut(&1).unwrap().rows[0].origin.generation += 1;
        assert_eq!(
            aba.admit(&projection(), &original),
            Err(DerivationError::InvalidImage)
        );
        let mut future = src.clone();
        future.relations.get_mut(&1).unwrap().revision += 1;
        assert_eq!(
            future.issue(projection()),
            Err(DerivationError::InvalidSourceIdentity)
        );
    }

    #[test]
    fn filter_after_project_preserves_physical_source_identity() {
        let query = Expr::FilterEqual {
            input: Box::new(projection()),
            column: 0,
            value: Cell::I64(7),
        };
        let src = pinned();
        let image = src.issue(query.clone()).unwrap();
        assert_eq!(image.events.len(), 2);
        assert_eq!(image.events[0].lineage[0].slot, 3);
        assert_eq!(image.events[1].lineage[0].slot, 8);
        src.admit(&query, &image).unwrap();
    }

    #[test]
    fn join_uses_cartesian_composite_lineage_for_equal_bag_occurrences() {
        let query = Expr::JoinEqual {
            left: Box::new(Expr::Scan(1)),
            right: Box::new(Expr::Scan(2)),
            left_column: 0,
            right_column: 0,
        };
        let src = pinned();
        let image = src.issue(query.clone()).unwrap();
        assert_eq!(image.events.len(), 4);
        let pairs = image
            .events
            .iter()
            .map(|event| (event.lineage[0].slot, event.lineage[1].slot))
            .collect::<BTreeSet<_>>();
        assert_eq!(pairs, BTreeSet::from([(3, 3), (3, 4), (8, 3), (8, 4)]));
        src.admit(&query, &image).unwrap();
    }

    #[test]
    fn group_count_has_complete_support_not_fake_single_origin() {
        let query = Expr::GroupCount {
            input: Box::new(projection()),
            columns: vec![0],
        };
        let src = pinned();
        let image = src.issue(query.clone()).unwrap();
        assert_eq!(image.events.len(), 2);
        assert_eq!(image.events[0].row, vec![Cell::I64(7), Cell::I64(2)]);
        assert_eq!(image.events[0].lineage.len(), 2);
        assert_eq!(image.events[1].row, vec![Cell::I64(10), Cell::I64(1)]);
        let mut forged = image.clone();
        forged.events[0].lineage.pop();
        assert_eq!(
            src.admit(&query, &forged),
            Err(DerivationError::InvalidImage)
        );
        src.admit(&query, &image).unwrap();
    }

    #[test]
    fn source_rejects_duplicate_full_occurrence_id() {
        let mut src = pinned();
        let row = src.relations.get(&1).unwrap().rows[0].clone();
        src.relations.get_mut(&1).unwrap().rows.push(row);
        assert_eq!(
            src.issue(Expr::Scan(1)),
            Err(DerivationError::InvalidSourceIdentity)
        );
    }

    #[test]
    fn source_born_delta_distinguishes_identical_bag_occurrences() {
        let before = pinned();
        let mut after = before.clone();
        after.epoch = 18;
        after.relations.get_mut(&1).unwrap().rows.remove(0);
        let delta = before.output_delta(&after, &projection()).unwrap();
        assert_eq!(delta.inserted.len(), 0);
        assert_eq!(delta.removed.len(), 1);
        assert_eq!(delta.removed[0].lineage[0].slot, 3);
        assert_eq!(delta.removed[0].row, vec![Cell::I64(7)]);
    }

    #[test]
    fn transformed_representation_change_has_remove_insert_not_identity_loss() {
        let before = pinned();
        let mut after = before.clone();
        after.epoch = 18;
        after.relations.get_mut(&1).unwrap().rows[0].row[0] = Cell::I64(11);
        let delta = before.output_delta(&after, &projection()).unwrap();
        assert_eq!(delta.removed.len(), 1);
        assert_eq!(delta.inserted.len(), 1);
        assert_eq!(delta.removed[0].lineage, delta.inserted[0].lineage);
        assert_eq!(delta.removed[0].row, vec![Cell::I64(7)]);
        assert_eq!(delta.inserted[0].row, vec![Cell::I64(11)]);
    }

    #[test]
    fn group_support_change_is_explicit_output_replacement() {
        let before = pinned();
        let mut after = before.clone();
        after.epoch = 18;
        after.relations.get_mut(&1).unwrap().rows.remove(0);
        let group = Expr::GroupCount {
            input: Box::new(projection()),
            columns: vec![0],
        };
        let delta = before.output_delta(&after, &group).unwrap();
        assert_eq!((delta.removed.len(), delta.inserted.len()), (1, 1));
        assert_eq!(delta.removed[0].row, vec![Cell::I64(7), Cell::I64(2)]);
        assert_eq!(delta.inserted[0].row, vec![Cell::I64(7), Cell::I64(1)]);
    }

    #[test]
    fn invalid_columns_and_unadmitted_sources_fail_closed() {
        let src = pinned();
        assert_eq!(
            src.issue(Expr::Project {
                input: Box::new(Expr::Scan(1)),
                columns: vec![5]
            }),
            Err(DerivationError::InvalidColumn)
        );
        assert_eq!(
            src.issue(Expr::Scan(999)),
            Err(DerivationError::UnknownSource)
        );
    }
}
