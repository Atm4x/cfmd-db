use std::collections::{BTreeMap, BTreeSet, HashMap};

use kernel_persistent::{PersistentOrdMap, PersistentOrdSet};
use kernel_types::{EqClassId, RevisionObservableId, SemanticRevision};

use crate::observable::{
    ObservableClassSignature, ObservableError, RevisionObservableCatalog,
    SemanticObservableDefinition,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportAtomError<RowId> {
    Observable(ObservableError),
    CatalogMismatch,
    ProductObservableMismatch,
    ArityMismatch {
        expected: usize,
        actual: usize,
    },
    ForeignEqClass {
        class: EqClassId,
        expected: RevisionObservableId,
        actual: RevisionObservableId,
    },
    InvalidProductClass(EqClassId),
    DuplicateRow(RowId),
    UnknownRow(RowId),
}

impl<RowId> From<ObservableError> for SupportAtomError<RowId> {
    fn from(value: ObservableError) -> Self {
        Self::Observable(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SupportAtom<RowId: Ord + Clone> {
    signature: Vec<EqClassId>,
    rows: PersistentOrdSet<RowId>,
}

/// Finite partition of physical support by one revision-local product observable.
///
/// `EqClassId` of the product observable is the atom identity. No atom identifier
/// is durable semantic authority: the whole structure is reconstructible from the
/// pinned revision, observable recipe, and authoritative relation rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportAtomFabric<RowId: Ord + Clone> {
    revision: SemanticRevision,
    catalog_instance: u64,
    product: RevisionObservableId,
    coordinates: Vec<RevisionObservableId>,
    signature_to_atom: PersistentOrdMap<Vec<EqClassId>, EqClassId>,
    atoms: PersistentOrdMap<EqClassId, SupportAtom<RowId>>,
    row_to_atom: PersistentOrdMap<RowId, EqClassId>,
    inverse: Vec<PersistentOrdMap<EqClassId, PersistentOrdSet<EqClassId>>>,
}

impl<RowId: Ord + Clone> SupportAtomFabric<RowId> {
    pub fn new(
        catalog: &RevisionObservableCatalog,
        product: RevisionObservableId,
        coordinates: Vec<RevisionObservableId>,
    ) -> Result<Self, SupportAtomError<RowId>> {
        for coordinate in &coordinates {
            catalog.definition(*coordinate)?;
        }
        match catalog.definition(product)? {
            SemanticObservableDefinition::Product(components) if components == &coordinates => {}
            _ => return Err(SupportAtomError::ProductObservableMismatch),
        }
        Ok(Self {
            revision: catalog.revision(),
            catalog_instance: catalog.catalog_instance(),
            product,
            inverse: vec![PersistentOrdMap::default(); coordinates.len()],
            coordinates,
            signature_to_atom: PersistentOrdMap::default(),
            atoms: PersistentOrdMap::default(),
            row_to_atom: PersistentOrdMap::default(),
        })
    }

    #[must_use]
    pub const fn revision(&self) -> SemanticRevision {
        self.revision
    }

    #[must_use]
    pub const fn product(&self) -> RevisionObservableId {
        self.product
    }

    #[must_use]
    pub fn coordinates(&self) -> &[RevisionObservableId] {
        &self.coordinates
    }

    #[must_use]
    pub fn row_count(&self) -> usize {
        self.row_to_atom.len()
    }

    #[must_use]
    pub fn atom_count(&self) -> usize {
        self.atoms.len()
    }

    pub fn atom_masses(&self) -> impl Iterator<Item = (EqClassId, usize)> + '_ {
        self.atoms
            .iter()
            .map(|(&atom, support)| (atom, support.rows.len()))
    }

    #[must_use]
    pub fn projection_atom_reference_count(&self) -> usize {
        self.inverse
            .iter()
            .map(|classes| classes.values().map(PersistentOrdSet::len).sum::<usize>())
            .sum()
    }

    #[must_use]
    pub fn projected_class_count(&self) -> usize {
        self.inverse.iter().map(PersistentOrdMap::len).sum()
    }

    pub fn insert(
        &mut self,
        catalog: &RevisionObservableCatalog,
        row: RowId,
        atom_class: EqClassId,
        signature: &[EqClassId],
    ) -> Result<(), SupportAtomError<RowId>> {
        self.ensure_catalog(catalog)?;
        self.validate_signature(catalog, signature)?;
        self.validate_product_class(catalog, atom_class, signature)?;
        if self.row_to_atom.contains_key(&row) {
            return Err(SupportAtomError::DuplicateRow(row));
        }

        if let Some(mut atom) = self.atoms.get(&atom_class).cloned() {
            if atom.signature != signature {
                return Err(SupportAtomError::InvalidProductClass(atom_class));
            }
            atom.rows.insert(row.clone());
            self.atoms.insert(atom_class, atom);
        } else {
            if let Some(existing) = self
                .signature_to_atom
                .insert(signature.to_owned(), atom_class)
                && existing != atom_class
            {
                return Err(SupportAtomError::InvalidProductClass(atom_class));
            }
            for (slot, class) in signature.iter().copied().enumerate() {
                let mut atom_classes = self.inverse[slot].get(&class).cloned().unwrap_or_default();
                atom_classes.insert(atom_class);
                self.inverse[slot].insert(class, atom_classes);
            }
            self.atoms.insert(
                atom_class,
                SupportAtom {
                    signature: signature.to_owned(),
                    rows: [row.clone()].into_iter().collect(),
                },
            );
        }
        self.row_to_atom.insert(row, atom_class);
        Ok(())
    }

    pub fn remove(&mut self, row: &RowId) -> Result<Vec<EqClassId>, SupportAtomError<RowId>> {
        let atom_class = self
            .row_to_atom
            .remove(row)
            .ok_or_else(|| SupportAtomError::UnknownRow(row.clone()))?;
        let mut atom = self
            .atoms
            .get(&atom_class)
            .cloned()
            .expect("row-to-atom map references an existing atom");
        atom.rows.remove(row);
        let signature = atom.signature.clone();
        if atom.rows.is_empty() {
            self.atoms.remove(&atom_class);
            self.signature_to_atom.remove(&signature);
            for (slot, class) in signature.iter().copied().enumerate() {
                let mut atom_classes = self.inverse[slot]
                    .get(&class)
                    .cloned()
                    .expect("inverse projection contains every live atom");
                atom_classes.remove(&atom_class);
                if atom_classes.is_empty() {
                    self.inverse[slot].remove(&class);
                } else {
                    self.inverse[slot].insert(class, atom_classes);
                }
            }
        } else {
            self.atoms.insert(atom_class, atom);
        }
        Ok(signature)
    }

    #[must_use]
    pub fn row_signature(&self, row: &RowId) -> Option<&[EqClassId]> {
        let atom_class = self.row_to_atom.get(row)?;
        self.atoms
            .get(atom_class)
            .map(|atom| atom.signature.as_slice())
    }

    #[must_use]
    pub fn joint_fiber(&self, signature: &[EqClassId]) -> Option<&PersistentOrdSet<RowId>> {
        let atom_class = self.signature_to_atom.get(&signature.to_vec())?;
        self.atoms.get(atom_class).map(|atom| &atom.rows)
    }

    pub fn projected_fiber(
        &self,
        slot: usize,
        class: EqClassId,
    ) -> Result<BTreeSet<RowId>, SupportAtomError<RowId>> {
        if slot >= self.coordinates.len() {
            return Err(SupportAtomError::ArityMismatch {
                expected: self.coordinates.len(),
                actual: slot.saturating_add(1),
            });
        }
        let mut rows = BTreeSet::new();
        if let Some(atom_classes) = self.inverse[slot].get(&class) {
            for atom_class in atom_classes {
                rows.extend(
                    self.atoms
                        .get(atom_class)
                        .expect("inverse projection references an existing atom")
                        .rows
                        .iter()
                        .cloned(),
                );
            }
        }
        Ok(rows)
    }

    pub fn projected_count(
        &self,
        slot: usize,
        class: EqClassId,
    ) -> Result<usize, SupportAtomError<RowId>> {
        if slot >= self.coordinates.len() {
            return Err(SupportAtomError::ArityMismatch {
                expected: self.coordinates.len(),
                actual: slot.saturating_add(1),
            });
        }
        Ok(self.inverse[slot]
            .get(&class)
            .into_iter()
            .flatten()
            .map(|atom_class| {
                self.atoms
                    .get(atom_class)
                    .expect("inverse projection references an existing atom")
                    .rows
                    .len()
            })
            .sum())
    }

    pub fn distinct_classes(
        &self,
        slot: usize,
    ) -> Result<BTreeSet<EqClassId>, SupportAtomError<RowId>> {
        if slot >= self.coordinates.len() {
            return Err(SupportAtomError::ArityMismatch {
                expected: self.coordinates.len(),
                actual: slot.saturating_add(1),
            });
        }
        Ok(self.inverse[slot].keys().copied().collect())
    }

    fn ensure_catalog(
        &self,
        catalog: &RevisionObservableCatalog,
    ) -> Result<(), SupportAtomError<RowId>> {
        if self.revision != catalog.revision()
            || self.catalog_instance != catalog.catalog_instance()
        {
            return Err(SupportAtomError::CatalogMismatch);
        }
        Ok(())
    }

    fn validate_signature(
        &self,
        catalog: &RevisionObservableCatalog,
        signature: &[EqClassId],
    ) -> Result<(), SupportAtomError<RowId>> {
        if signature.len() != self.coordinates.len() {
            return Err(SupportAtomError::ArityMismatch {
                expected: self.coordinates.len(),
                actual: signature.len(),
            });
        }
        for (&expected, &class) in self.coordinates.iter().zip(signature) {
            let actual = catalog.class_record(class)?.observable;
            if expected != actual {
                return Err(SupportAtomError::ForeignEqClass {
                    class,
                    expected,
                    actual,
                });
            }
        }
        Ok(())
    }

    fn validate_product_class(
        &self,
        catalog: &RevisionObservableCatalog,
        atom_class: EqClassId,
        signature: &[EqClassId],
    ) -> Result<(), SupportAtomError<RowId>> {
        let record = catalog.class_record(atom_class)?;
        if record.observable != self.product
            || record.signature != ObservableClassSignature::Product(signature.to_owned())
        {
            return Err(SupportAtomError::InvalidProductClass(atom_class));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SemanticSupportAtomId(u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemanticSupportFabricError<RowId> {
    ArityMismatch { expected: usize, actual: usize },
    AtomIdExhausted,
    DuplicateRow(RowId),
    UnknownRow(RowId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemanticSupportAtom<RowId: Ord + Clone> {
    signature: Vec<EqClassId>,
    rows: PersistentOrdSet<RowId>,
}

/// Catalog-free support partition over already-authoritative atomic semantic classes.
///
/// Coordinate `EqClassId`s are supplied by a store/revision semantic class authority. Product
/// atoms are deliberately local physical identities: the exact product class is the signature
/// itself, and `SemanticSupportAtomId` is only a compact routing token inside this fabric.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticSupportFabric<RowId: Ord + Clone> {
    revision: SemanticRevision,
    arity: usize,
    next_atom: u64,
    signature_to_atom: PersistentOrdMap<Vec<EqClassId>, SemanticSupportAtomId>,
    atoms: PersistentOrdMap<SemanticSupportAtomId, SemanticSupportAtom<RowId>>,
    row_to_atom: PersistentOrdMap<RowId, SemanticSupportAtomId>,
    inverse: Vec<PersistentOrdMap<EqClassId, PersistentOrdSet<SemanticSupportAtomId>>>,
}

impl<RowId: Ord + Clone> SemanticSupportFabric<RowId> {
    #[must_use]
    pub fn new(revision: SemanticRevision, arity: usize) -> Self {
        Self {
            revision,
            arity,
            next_atom: 1,
            signature_to_atom: PersistentOrdMap::default(),
            atoms: PersistentOrdMap::default(),
            row_to_atom: PersistentOrdMap::default(),
            inverse: vec![PersistentOrdMap::default(); arity],
        }
    }

    /// Builds a complete fabric without repeatedly path-copying persistent
    /// maps for every recovered row. Atom ids preserve first-occurrence order,
    /// matching repeated `insert` construction over the same row stream.
    pub fn from_rows_bulk(
        revision: SemanticRevision,
        arity: usize,
        rows: Vec<(RowId, Vec<EqClassId>)>,
    ) -> Result<Self, SemanticSupportFabricError<RowId>> {
        Self::from_rows_bulk_iter(revision, arity, rows)
    }

    /// Builds the same semantic partition from a contiguous row-major class matrix.
    /// Reuses the existing authority and preserves first-occurrence atom numbering
    /// without allocating a separate signature vector for every physical row.
    pub fn from_rows_bulk_flat(
        revision: SemanticRevision,
        arity: usize,
        rows: Vec<RowId>,
        classes: Vec<EqClassId>,
    ) -> Result<Self, SemanticSupportFabricError<RowId>> {
        let expected =
            rows.len()
                .checked_mul(arity)
                .ok_or(SemanticSupportFabricError::ArityMismatch {
                    expected: arity,
                    actual: usize::MAX,
                })?;
        if expected != classes.len() {
            return Err(SemanticSupportFabricError::ArityMismatch {
                expected,
                actual: classes.len(),
            });
        }
        if arity == 0 {
            return Self::from_rows_bulk_iter(
                revision,
                arity,
                rows.into_iter().map(|row| (row, &[][..])),
            );
        }
        Self::from_rows_bulk_iter(
            revision,
            arity,
            rows.into_iter().zip(classes.chunks_exact(arity)),
        )
    }

    fn from_rows_bulk_iter<I, S>(
        revision: SemanticRevision,
        arity: usize,
        rows: I,
    ) -> Result<Self, SemanticSupportFabricError<RowId>>
    where
        I: IntoIterator<Item = (RowId, S)>,
        S: AsRef<[EqClassId]>,
    {
        let mut signature_ids = HashMap::<Vec<EqClassId>, SemanticSupportAtomId>::new();
        let mut atom_rows = BTreeMap::<SemanticSupportAtomId, (Vec<EqClassId>, Vec<RowId>)>::new();
        let mut row_to_atom = Vec::<(RowId, SemanticSupportAtomId)>::new();
        let mut inverse =
            vec![BTreeMap::<EqClassId, BTreeSet<SemanticSupportAtomId>>::new(); arity];
        let mut next_atom = 1u64;

        for (row, signature) in rows {
            let signature = signature.as_ref();
            if signature.len() != arity {
                let mut seen = BTreeSet::new();
                for (previous_row, _) in &row_to_atom {
                    if !seen.insert(previous_row) {
                        return Err(SemanticSupportFabricError::DuplicateRow(
                            (*previous_row).clone(),
                        ));
                    }
                }
                return Err(SemanticSupportFabricError::ArityMismatch {
                    expected: arity,
                    actual: signature.len(),
                });
            }
            let atom_id = if let Some(atom_id) = signature_ids.get(signature).copied() {
                atom_id
            } else {
                let atom_id = SemanticSupportAtomId(next_atom);
                next_atom = next_atom
                    .checked_add(1)
                    .ok_or(SemanticSupportFabricError::AtomIdExhausted)?;
                for (slot, class) in signature.iter().copied().enumerate() {
                    inverse[slot].entry(class).or_default().insert(atom_id);
                }
                signature_ids.insert(signature.to_vec(), atom_id);
                atom_rows.insert(atom_id, (signature.to_vec(), Vec::new()));
                atom_id
            };
            atom_rows
                .get_mut(&atom_id)
                .expect("newly assigned semantic support atom exists")
                .1
                .push(row.clone());
            row_to_atom.push((row, atom_id));
        }

        row_to_atom.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        if let Some((row, _)) = row_to_atom
            .windows(2)
            .find_map(|window| (window[0].0 == window[1].0).then_some(&window[1]))
        {
            return Err(SemanticSupportFabricError::DuplicateRow(row.clone()));
        }
        let row_to_atom = PersistentOrdMap::from_sorted_unique_owned(row_to_atom)
            .expect("duplicate row IDs were rejected before freeze");
        let mut ordered_signatures = signature_ids.into_iter().collect::<Vec<_>>();
        ordered_signatures.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        let signature_to_atom = PersistentOrdMap::from_sorted_unique_owned(ordered_signatures)
            .expect("temporary signature lookup contains unique keys");
        let atoms = PersistentOrdMap::from_sorted_unique_owned(
            atom_rows
                .into_iter()
                .map(|(id, (signature, mut rows))| {
                    rows.sort_unstable();
                    let rows = PersistentOrdSet::from_sorted_unique(rows)
                        .expect("the row-to-atom directory rejects duplicates");
                    (id, SemanticSupportAtom { signature, rows })
                })
                .collect(),
        )
        .expect("BTreeMap entries are sorted and unique");
        let inverse = inverse
            .into_iter()
            .map(|classes| {
                PersistentOrdMap::from_sorted_unique_owned(
                    classes
                        .into_iter()
                        .map(|(class, atoms)| {
                            let atoms =
                                PersistentOrdSet::from_sorted_unique(atoms.into_iter().collect())
                                    .expect("BTreeSet atom ids are sorted and unique");
                            (class, atoms)
                        })
                        .collect(),
                )
                .expect("BTreeMap entries are sorted and unique")
            })
            .collect();

        Ok(Self {
            revision,
            arity,
            next_atom,
            signature_to_atom,
            atoms,
            row_to_atom,
            inverse,
        })
    }

    #[must_use]
    pub const fn revision(&self) -> SemanticRevision {
        self.revision
    }

    #[must_use]
    pub const fn arity(&self) -> usize {
        self.arity
    }

    #[must_use]
    pub fn row_count(&self) -> usize {
        self.row_to_atom.len()
    }

    #[must_use]
    pub fn atom_count(&self) -> usize {
        self.atoms.len()
    }

    pub fn atom_masses(&self) -> impl Iterator<Item = (&[EqClassId], usize)> + '_ {
        self.atoms
            .values()
            .map(|atom| (atom.signature.as_slice(), atom.rows.len()))
    }

    #[must_use]
    pub fn projection_atom_reference_count(&self) -> usize {
        self.inverse
            .iter()
            .map(|classes| classes.values().map(PersistentOrdSet::len).sum::<usize>())
            .sum()
    }

    #[must_use]
    pub fn projected_class_count(&self) -> usize {
        self.inverse.iter().map(PersistentOrdMap::len).sum()
    }

    pub fn insert(
        &mut self,
        row: RowId,
        signature: &[EqClassId],
    ) -> Result<SemanticSupportAtomId, SemanticSupportFabricError<RowId>> {
        self.validate_arity(signature)?;
        if self.row_to_atom.contains_key(&row) {
            return Err(SemanticSupportFabricError::DuplicateRow(row));
        }

        let atom_id =
            if let Some(atom_id) = self.signature_to_atom.get(&signature.to_vec()).copied() {
                let mut atom = self
                    .atoms
                    .get(&atom_id)
                    .cloned()
                    .expect("signature routing references an existing semantic support atom");
                atom.rows.insert(row.clone());
                self.atoms.insert(atom_id, atom);
                atom_id
            } else {
                let atom_id = SemanticSupportAtomId(self.next_atom);
                self.next_atom = self
                    .next_atom
                    .checked_add(1)
                    .ok_or(SemanticSupportFabricError::AtomIdExhausted)?;
                self.signature_to_atom.insert(signature.to_vec(), atom_id);
                for (slot, class) in signature.iter().copied().enumerate() {
                    let mut atom_ids = self.inverse[slot].get(&class).cloned().unwrap_or_default();
                    atom_ids.insert(atom_id);
                    self.inverse[slot].insert(class, atom_ids);
                }
                self.atoms.insert(
                    atom_id,
                    SemanticSupportAtom {
                        signature: signature.to_vec(),
                        rows: [row.clone()].into_iter().collect(),
                    },
                );
                atom_id
            };
        self.row_to_atom.insert(row, atom_id);
        Ok(atom_id)
    }

    pub fn remove(
        &mut self,
        row: &RowId,
    ) -> Result<Vec<EqClassId>, SemanticSupportFabricError<RowId>> {
        let atom_id = self
            .row_to_atom
            .remove(row)
            .ok_or_else(|| SemanticSupportFabricError::UnknownRow(row.clone()))?;
        let mut atom = self
            .atoms
            .get(&atom_id)
            .cloned()
            .expect("row routing references an existing semantic support atom");
        atom.rows.remove(row);
        let signature = atom.signature.clone();
        if atom.rows.is_empty() {
            self.atoms.remove(&atom_id);
            self.signature_to_atom.remove(&signature);
            for (slot, class) in signature.iter().copied().enumerate() {
                let mut atom_ids = self.inverse[slot]
                    .get(&class)
                    .cloned()
                    .expect("inverse projection references every live semantic support atom");
                atom_ids.remove(&atom_id);
                if atom_ids.is_empty() {
                    self.inverse[slot].remove(&class);
                } else {
                    self.inverse[slot].insert(class, atom_ids);
                }
            }
        } else {
            self.atoms.insert(atom_id, atom);
        }
        Ok(signature)
    }

    #[must_use]
    pub fn row_signature(&self, row: &RowId) -> Option<&[EqClassId]> {
        let atom_id = self.row_to_atom.get(row)?;
        self.atoms
            .get(atom_id)
            .map(|atom| atom.signature.as_slice())
    }

    #[must_use]
    pub fn joint_fiber(&self, signature: &[EqClassId]) -> Option<&PersistentOrdSet<RowId>> {
        let atom_id = self.signature_to_atom.get(&signature.to_vec())?;
        self.atoms.get(atom_id).map(|atom| &atom.rows)
    }

    pub fn projected_fiber(
        &self,
        slot: usize,
        class: EqClassId,
    ) -> Result<BTreeSet<RowId>, SemanticSupportFabricError<RowId>> {
        self.validate_slot(slot)?;
        let mut rows = BTreeSet::new();
        if let Some(atom_ids) = self.inverse[slot].get(&class) {
            for atom_id in atom_ids {
                rows.extend(
                    self.atoms
                        .get(atom_id)
                        .expect("inverse projection references an existing semantic support atom")
                        .rows
                        .iter()
                        .cloned(),
                );
            }
        }
        Ok(rows)
    }

    pub fn projected_count(
        &self,
        slot: usize,
        class: EqClassId,
    ) -> Result<usize, SemanticSupportFabricError<RowId>> {
        self.validate_slot(slot)?;
        Ok(self.inverse[slot]
            .get(&class)
            .into_iter()
            .flatten()
            .map(|atom_id| {
                self.atoms
                    .get(atom_id)
                    .expect("inverse projection references an existing semantic support atom")
                    .rows
                    .len()
            })
            .sum())
    }

    pub fn distinct_classes(
        &self,
        slot: usize,
    ) -> Result<BTreeSet<EqClassId>, SemanticSupportFabricError<RowId>> {
        self.validate_slot(slot)?;
        Ok(self.inverse[slot].keys().copied().collect())
    }

    fn validate_arity(
        &self,
        signature: &[EqClassId],
    ) -> Result<(), SemanticSupportFabricError<RowId>> {
        if signature.len() == self.arity {
            Ok(())
        } else {
            Err(SemanticSupportFabricError::ArityMismatch {
                expected: self.arity,
                actual: signature.len(),
            })
        }
    }

    fn validate_slot(&self, slot: usize) -> Result<(), SemanticSupportFabricError<RowId>> {
        if slot < self.arity {
            Ok(())
        } else {
            Err(SemanticSupportFabricError::ArityMismatch {
                expected: self.arity,
                actual: slot.saturating_add(1),
            })
        }
    }
}

/// Reconstructible per-atom annotations layered over one support fabric.
///
/// The annotation payload is physical/derived state. Atom identity remains revision-local and
/// cannot be persisted as semantic authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportAtomAnnotationOverlay<A> {
    revision: SemanticRevision,
    catalog_instance: u64,
    product: RevisionObservableId,
    annotations: BTreeMap<EqClassId, A>,
}

impl<A> SupportAtomAnnotationOverlay<A> {
    #[must_use]
    pub fn new<RowId: Ord + Clone>(fabric: &SupportAtomFabric<RowId>) -> Self {
        Self {
            revision: fabric.revision,
            catalog_instance: fabric.catalog_instance,
            product: fabric.product,
            annotations: BTreeMap::new(),
        }
    }

    pub fn insert<RowId: Ord + Clone>(
        &mut self,
        fabric: &SupportAtomFabric<RowId>,
        atom: EqClassId,
        annotation: A,
    ) -> Result<Option<A>, SupportAtomOverlayError<RowId>> {
        self.ensure_fabric(fabric)?;
        if !fabric.atoms.contains_key(&atom) {
            return Err(SupportAtomOverlayError::UnknownAtom(atom));
        }
        Ok(self.annotations.insert(atom, annotation))
    }

    #[must_use]
    pub fn get(&self, atom: EqClassId) -> Option<&A> {
        self.annotations.get(&atom)
    }

    pub fn retain_live<RowId: Ord + Clone>(
        &mut self,
        fabric: &SupportAtomFabric<RowId>,
    ) -> Result<(), SupportAtomOverlayError<RowId>> {
        self.ensure_fabric(fabric)?;
        self.annotations
            .retain(|atom, _| fabric.atoms.contains_key(atom));
        Ok(())
    }

    fn ensure_fabric<RowId: Ord + Clone>(
        &self,
        fabric: &SupportAtomFabric<RowId>,
    ) -> Result<(), SupportAtomOverlayError<RowId>> {
        if self.revision != fabric.revision
            || self.catalog_instance != fabric.catalog_instance
            || self.product != fabric.product
        {
            return Err(SupportAtomOverlayError::FabricMismatch);
        }
        Ok(())
    }
}

/// Ordered overlay over SAMF atoms.
///
/// Construction consumes one order-class key per live row and proves that the key is constant on
/// each equality atom. That is exactly the physical congruence condition needed to use equality
/// atoms as WITH-TIES order classes; any disagreement is rejected rather than tie-broken away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportAtomOrderedOverlay<K> {
    revision: SemanticRevision,
    catalog_instance: u64,
    product: RevisionObservableId,
    atom_key: BTreeMap<EqClassId, K>,
    ordered_atoms: BTreeMap<K, BTreeSet<EqClassId>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SupportAtomOverlayError<RowId> {
    FabricMismatch,
    UnknownAtom(EqClassId),
    UnknownRow(RowId),
    DuplicateRow(RowId),
    MissingRows { expected: usize, actual: usize },
    IncongruentOrderKey(EqClassId),
}

impl<K: Ord + Clone> SupportAtomOrderedOverlay<K> {
    pub fn build<RowId: Ord + Clone>(
        fabric: &SupportAtomFabric<RowId>,
        row_keys: impl IntoIterator<Item = (RowId, K)>,
    ) -> Result<Self, SupportAtomOverlayError<RowId>> {
        let mut atom_key = BTreeMap::<EqClassId, K>::new();
        let mut seen = BTreeSet::new();
        for (row, key) in row_keys {
            if !seen.insert(row.clone()) {
                return Err(SupportAtomOverlayError::DuplicateRow(row));
            }
            let atom = fabric
                .row_to_atom
                .get(&row)
                .copied()
                .ok_or_else(|| SupportAtomOverlayError::UnknownRow(row.clone()))?;
            if let Some(existing) = atom_key.get(&atom) {
                if existing != &key {
                    return Err(SupportAtomOverlayError::IncongruentOrderKey(atom));
                }
            } else {
                atom_key.insert(atom, key);
            }
        }
        if seen.len() != fabric.row_count() {
            return Err(SupportAtomOverlayError::MissingRows {
                expected: fabric.row_count(),
                actual: seen.len(),
            });
        }
        let mut ordered_atoms = BTreeMap::<K, BTreeSet<EqClassId>>::new();
        for (&atom, key) in &atom_key {
            ordered_atoms.entry(key.clone()).or_default().insert(atom);
        }
        Ok(Self {
            revision: fabric.revision,
            catalog_instance: fabric.catalog_instance,
            product: fabric.product,
            atom_key,
            ordered_atoms,
        })
    }

    #[must_use]
    pub fn order_key(&self, atom: EqClassId) -> Option<&K> {
        self.atom_key.get(&atom)
    }

    #[must_use]
    pub fn classes_in_order(&self) -> impl DoubleEndedIterator<Item = (&K, &BTreeSet<EqClassId>)> {
        self.ordered_atoms.iter()
    }

    #[must_use]
    pub fn compatible_with<RowId: Ord + Clone>(&self, fabric: &SupportAtomFabric<RowId>) -> bool {
        self.revision == fabric.revision
            && self.catalog_instance == fabric.catalog_instance
            && self.product == fabric.product
    }
}

#[cfg(test)]
mod tests {
    use kernel_model::Value;
    use kernel_schema::{Schema, SemanticContext, SemanticEnvironment};
    use kernel_types::{SchemaRevisionId, SemanticEnvId, SemanticId};

    use super::*;
    use crate::{EquivalenceModule, SemanticRegistry};

    fn fixture() -> (SemanticContext, SemanticRegistry, SemanticId, SemanticId) {
        let left = SemanticId::new(10);
        let right = SemanticId::new(11);
        let mut registry = SemanticRegistry::default();
        let digest = registry.install_equivalence(EquivalenceModule::I64Exact);
        let mut environment = SemanticEnvironment::new(SemanticEnvId::new(9));
        environment.pin_module(left, digest);
        environment.pin_module(right, digest);
        (
            SemanticContext {
                schema: Schema::new(SchemaRevisionId::new(7)),
                environment,
            },
            registry,
            left,
            right,
        )
    }

    #[test]
    #[ignore = "CONT889 isolated Release A/B for fabric construction"]
    fn cont889_fabric_flat_release_ab() {
        use std::hint::black_box;
        use std::time::Instant;

        fn median(mut values: Vec<f64>) -> f64 {
            values.sort_by(f64::total_cmp);
            values[values.len() / 2]
        }
        let (context, _, _, _) = fixture();
        for (count, arity, distinct) in [
            (8192usize, 1usize, 32usize),
            (8192, 1, 8192),
            (8192, 4, 32),
            (32768, 1, 32),
        ] {
            let source = (0..count)
                .map(|i| {
                    (
                        i as u64 + 1,
                        (0..arity)
                            .map(|slot| {
                                EqClassId::new(u128::from(
                                    (i % distinct + slot * 100_003 + 1) as u64,
                                ))
                            })
                            .collect::<Vec<_>>(),
                    )
                })
                .collect::<Vec<_>>();
            let flat_rows = source.iter().map(|(id, _)| *id).collect::<Vec<_>>();
            let flat_classes = source
                .iter()
                .flat_map(|(_, signature)| signature.iter().copied())
                .collect::<Vec<_>>();
            let mut old = Vec::new();
            let mut new = Vec::new();
            for iteration in 0..9 {
                for flat_first in [iteration % 2 == 0, iteration % 2 != 0] {
                    let start = Instant::now();
                    if flat_first {
                        let fabric = SemanticSupportFabric::from_rows_bulk_flat(
                            context.revision(),
                            arity,
                            flat_rows.clone(),
                            flat_classes.clone(),
                        )
                        .unwrap();
                        black_box(fabric.row_count());
                        new.push(start.elapsed().as_secs_f64() * 1_000_000.0);
                    } else {
                        let fabric = SemanticSupportFabric::from_rows_bulk(
                            context.revision(),
                            arity,
                            source.clone(),
                        )
                        .unwrap();
                        black_box(fabric.row_count());
                        old.push(start.elapsed().as_secs_f64() * 1_000_000.0);
                    }
                }
            }
            let left = median(old);
            let right = median(new);
            println!(
                "CONT889_FABRIC rows={count} arity={arity} distinct={distinct} legacy_us={left:.3} flat_us={right:.3} speedup={:.3}",
                left / right
            );
        }
    }

    #[test]
    fn cont889_flat_bulk_matches_legacy_full_fabric_across_bag_and_arity() {
        let (context, _, _, _) = fixture();
        for arity in [0usize, 1, 2, 4, 16] {
            for rows in [0usize, 1, 2, 97, 1_024] {
                let original = (0..rows)
                    .map(|position| {
                        let signature = (0..arity)
                            .map(|slot| {
                                EqClassId::new(u128::from((position % 7 + slot * 17 + 1) as u64))
                            })
                            .collect::<Vec<_>>();
                        (position as u64 * 2 + 1, signature)
                    })
                    .collect::<Vec<_>>();
                let original_fabric = SemanticSupportFabric::from_rows_bulk(
                    context.revision(),
                    arity,
                    original.clone(),
                )
                .unwrap();
                let row_ids = original.iter().map(|(row, _)| *row).collect();
                let classes = original
                    .into_iter()
                    .flat_map(|(_, signature)| signature)
                    .collect();
                let flat_fabric = SemanticSupportFabric::from_rows_bulk_flat(
                    context.revision(),
                    arity,
                    row_ids,
                    classes,
                )
                .unwrap();
                assert_eq!(original_fabric, flat_fabric, "arity={arity} rows={rows}");
            }
        }
    }

    #[test]
    fn cont889_flat_bulk_rejects_malformed_matrix_and_duplicate_rows() {
        let (context, _, _, _) = fixture();
        assert!(matches!(
            SemanticSupportFabric::from_rows_bulk_flat(
                context.revision(),
                2,
                vec![1u64, 2],
                vec![EqClassId::new(1)],
            ),
            Err(SemanticSupportFabricError::ArityMismatch { .. })
        ));
        assert!(matches!(
            SemanticSupportFabric::from_rows_bulk_flat(
                context.revision(),
                1,
                vec![1u64, 1],
                vec![EqClassId::new(1), EqClassId::new(1)],
            ),
            Err(SemanticSupportFabricError::DuplicateRow(1))
        ));
    }

    #[test]
    fn support_atoms_are_product_classes_and_factor_projected_fibers() {
        let (context, registry, left_eq, right_eq) = fixture();
        let mut catalog = RevisionObservableCatalog::new(&context).unwrap();
        let left = catalog
            .register_equivalence(&registry, &context, left_eq)
            .unwrap();
        let right = catalog
            .register_equivalence(&registry, &context, right_eq)
            .unwrap();
        let product = catalog.register_product(vec![left, right]).unwrap();
        let mut fabric = SupportAtomFabric::new(&catalog, product, vec![left, right]).unwrap();

        let l1 = catalog
            .observe_value(&registry, &context, left, &Value::I64(1))
            .unwrap();
        let l2 = catalog
            .observe_value(&registry, &context, left, &Value::I64(2))
            .unwrap();
        let r7 = catalog
            .observe_value(&registry, &context, right, &Value::I64(7))
            .unwrap();
        let a17 = catalog.intern_product_class(product, vec![l1, r7]).unwrap();
        let a27 = catalog.intern_product_class(product, vec![l2, r7]).unwrap();
        fabric.insert(&catalog, 1_u64, a17, &[l1, r7]).unwrap();
        fabric.insert(&catalog, 2_u64, a17, &[l1, r7]).unwrap();
        fabric.insert(&catalog, 3_u64, a27, &[l2, r7]).unwrap();

        assert_eq!(fabric.row_count(), 3);
        assert_eq!(fabric.atom_count(), 2);
        assert_eq!(fabric.joint_fiber(&[l1, r7]).unwrap().len(), 2);
        assert_eq!(fabric.projected_count(0, l1).unwrap(), 2);
        assert_eq!(fabric.projected_count(1, r7).unwrap(), 3);
        assert_eq!(fabric.projected_fiber(0, l2).unwrap(), BTreeSet::from([3]));
    }

    #[test]
    fn deletion_removes_empty_atoms_but_preserves_other_projection_members() {
        let (context, registry, left_eq, right_eq) = fixture();
        let mut catalog = RevisionObservableCatalog::new(&context).unwrap();
        let left = catalog
            .register_equivalence(&registry, &context, left_eq)
            .unwrap();
        let right = catalog
            .register_equivalence(&registry, &context, right_eq)
            .unwrap();
        let product = catalog.register_product(vec![left, right]).unwrap();
        let mut fabric = SupportAtomFabric::new(&catalog, product, vec![left, right]).unwrap();
        let l1 = catalog
            .observe_value(&registry, &context, left, &Value::I64(1))
            .unwrap();
        let l2 = catalog
            .observe_value(&registry, &context, left, &Value::I64(2))
            .unwrap();
        let r7 = catalog
            .observe_value(&registry, &context, right, &Value::I64(7))
            .unwrap();
        let a17 = catalog.intern_product_class(product, vec![l1, r7]).unwrap();
        let a27 = catalog.intern_product_class(product, vec![l2, r7]).unwrap();
        fabric.insert(&catalog, 1_u64, a17, &[l1, r7]).unwrap();
        fabric.insert(&catalog, 2_u64, a27, &[l2, r7]).unwrap();

        fabric.remove(&1).unwrap();
        assert_eq!(fabric.atom_count(), 1);
        assert!(fabric.joint_fiber(&[l1, r7]).is_none());
        assert_eq!(fabric.projected_count(1, r7).unwrap(), 1);
    }

    #[test]
    fn support_atom_snapshot_path_copies_only_touched_atom_and_row_directories() {
        let (context, registry, left_eq, right_eq) = fixture();
        let mut catalog = RevisionObservableCatalog::new(&context).unwrap();
        let left = catalog
            .register_equivalence(&registry, &context, left_eq)
            .unwrap();
        let right = catalog
            .register_equivalence(&registry, &context, right_eq)
            .unwrap();
        let product = catalog.register_product(vec![left, right]).unwrap();
        let mut fabric = SupportAtomFabric::new(&catalog, product, vec![left, right]).unwrap();

        let l1 = catalog
            .observe_value(&registry, &context, left, &Value::I64(1))
            .unwrap();
        let l2 = catalog
            .observe_value(&registry, &context, left, &Value::I64(2))
            .unwrap();
        let r7 = catalog
            .observe_value(&registry, &context, right, &Value::I64(7))
            .unwrap();
        let a17 = catalog.intern_product_class(product, vec![l1, r7]).unwrap();
        let a27 = catalog.intern_product_class(product, vec![l2, r7]).unwrap();

        for row in 0..2048_u64 {
            fabric.insert(&catalog, row, a17, &[l1, r7]).unwrap();
            fabric
                .insert(&catalog, 10_000 + row, a27, &[l2, r7])
                .unwrap();
        }
        let snapshot = fabric.clone();
        fabric.remove(&1024).unwrap();

        let old_untouched = snapshot.atoms.get(&a27).unwrap();
        let new_untouched = fabric.atoms.get(&a27).unwrap();
        assert!(old_untouched.rows.shares_root_with(&new_untouched.rows));
        assert!(
            snapshot
                .signature_to_atom
                .shares_root_with(&fabric.signature_to_atom)
        );
        assert!(snapshot.inverse[0].shares_root_with(&fabric.inverse[0]));
        assert!(snapshot.row_signature(&1024).is_some());
        assert!(fabric.row_signature(&1024).is_none());
    }

    #[test]
    fn foreign_catalog_product_class_is_rejected_even_for_same_revision() {
        let (context, registry, left_eq, _) = fixture();
        let mut first = RevisionObservableCatalog::new(&context).unwrap();
        let mut second = RevisionObservableCatalog::new(&context).unwrap();
        let first_observable = first
            .register_equivalence(&registry, &context, left_eq)
            .unwrap();
        let first_product = first.register_product(vec![first_observable]).unwrap();
        let second_observable = second
            .register_equivalence(&registry, &context, left_eq)
            .unwrap();
        let second_product = second.register_product(vec![second_observable]).unwrap();
        let foreign_component = second
            .observe_value(&registry, &context, second_observable, &Value::I64(1))
            .unwrap();
        let foreign_atom = second
            .intern_product_class(second_product, vec![foreign_component])
            .unwrap();
        let mut fabric =
            SupportAtomFabric::new(&first, first_product, vec![first_observable]).unwrap();

        assert!(matches!(
            fabric.insert(&first, 1_u64, foreign_atom, &[foreign_component]),
            Err(SupportAtomError::Observable(
                ObservableError::UnknownEqClass(_)
            ))
        ));
    }

    #[test]
    fn ordered_overlay_rejects_order_keys_that_split_one_equality_atom() {
        let (context, registry, left_eq, _) = fixture();
        let mut catalog = RevisionObservableCatalog::new(&context).unwrap();
        let left = catalog
            .register_equivalence(&registry, &context, left_eq)
            .unwrap();
        let product = catalog.register_product(vec![left]).unwrap();
        let mut fabric = SupportAtomFabric::new(&catalog, product, vec![left]).unwrap();
        let class = catalog
            .observe_value(&registry, &context, left, &Value::I64(7))
            .unwrap();
        let atom = catalog.intern_product_class(product, vec![class]).unwrap();
        fabric.insert(&catalog, 10_u64, atom, &[class]).unwrap();
        fabric.insert(&catalog, 11_u64, atom, &[class]).unwrap();

        assert!(matches!(
            SupportAtomOrderedOverlay::build(&fabric, [(10_u64, 1_i64), (11_u64, 2_i64)]),
            Err(SupportAtomOverlayError::IncongruentOrderKey(candidate)) if candidate == atom
        ));
        let overlay =
            SupportAtomOrderedOverlay::build(&fabric, [(10_u64, 1_i64), (11_u64, 1_i64)]).unwrap();
        assert_eq!(overlay.order_key(atom), Some(&1));
        assert!(overlay.compatible_with(&fabric));
    }

    #[test]
    fn semantic_support_fabric_factors_global_atomic_classes_without_observable_catalog() {
        let (context, _, _, _) = fixture();
        let left_a = EqClassId::new(10_001);
        let left_b = EqClassId::new(10_002);
        let right_x = EqClassId::new(20_001);
        let right_y = EqClassId::new(20_002);
        let mut fabric = SemanticSupportFabric::new(context.revision(), 2);

        fabric.insert(1_u64, &[left_a, right_x]).unwrap();
        fabric.insert(2_u64, &[left_a, right_y]).unwrap();
        fabric.insert(3_u64, &[left_b, right_x]).unwrap();
        fabric.insert(4_u64, &[left_a, right_x]).unwrap();

        assert_eq!(fabric.row_count(), 4);
        assert_eq!(fabric.atom_count(), 3);
        assert_eq!(fabric.row_signature(&1_u64), Some(&[left_a, right_x][..]));
        assert_eq!(
            fabric
                .joint_fiber(&[left_a, right_x])
                .unwrap()
                .iter()
                .copied()
                .collect::<Vec<_>>(),
            vec![1, 4]
        );
        assert_eq!(fabric.projected_count(0, left_a).unwrap(), 3);
        assert_eq!(
            fabric
                .projected_fiber(1, right_x)
                .unwrap()
                .into_iter()
                .collect::<Vec<_>>(),
            vec![1, 3, 4]
        );
        assert_eq!(fabric.distinct_classes(0).unwrap(), [left_a, left_b].into());

        assert_eq!(fabric.remove(&1_u64).unwrap(), vec![left_a, right_x]);
        assert_eq!(fabric.atom_count(), 3);
        assert_eq!(fabric.remove(&4_u64).unwrap(), vec![left_a, right_x]);
        assert_eq!(fabric.atom_count(), 2);
        assert!(fabric.joint_fiber(&[left_a, right_x]).is_none());
    }

    #[test]
    fn cont892_bulk_permuted_rows_and_snapshot_match_incremental_authority() {
        let (context, _, _, _) = fixture();
        for arity in [0usize, 1, 4] {
            for distinct in [1usize, 13, 4096] {
                let rows = (0..4096usize)
                    .map(|ordinal| {
                        let physical = ((ordinal * 353) % 4096) as u64;
                        let classes = (0..arity)
                            .map(|slot| {
                                EqClassId::new((1 + (ordinal % distinct) * arity + slot) as u128)
                            })
                            .collect::<Vec<_>>();
                        (physical, classes)
                    })
                    .collect::<Vec<_>>();
                let mut reference = SemanticSupportFabric::new(context.revision(), arity);
                for (row, classes) in &rows {
                    reference.insert(*row, classes).unwrap();
                }
                let flat = SemanticSupportFabric::from_rows_bulk_flat(
                    context.revision(),
                    arity,
                    rows.iter().map(|(row, _)| *row).collect(),
                    rows.iter()
                        .flat_map(|(_, classes)| classes.iter().copied())
                        .collect(),
                )
                .unwrap();
                assert_eq!(flat, reference, "arity={arity} distinct={distinct}");
                let pinned = flat.clone();
                let mut mutated = flat;
                for (row, _) in rows.iter().take(16) {
                    assert_eq!(mutated.remove(row).unwrap(), reference.remove(row).unwrap());
                }
                assert_ne!(mutated.row_count(), pinned.row_count());
                assert_eq!(pinned.row_count(), 4096);
            }
        }
    }

    #[test]
    fn cont893_bulk_error_precedence_matches_streaming_validation() {
        let (context, _, _, _) = fixture();
        let class = EqClassId::new(893_001);
        let duplicate_first = vec![
            (9_u64, vec![class]),
            (9, vec![class]),
            (17, vec![class, class]),
        ];
        assert!(matches!(
            SemanticSupportFabric::from_rows_bulk(context.revision(), 1, duplicate_first),
            Err(SemanticSupportFabricError::DuplicateRow(9))
        ));
        let arity_first = vec![
            (9_u64, vec![class]),
            (9, vec![class, class]),
            (9, vec![class]),
        ];
        assert!(matches!(
            SemanticSupportFabric::from_rows_bulk(context.revision(), 1, arity_first),
            Err(SemanticSupportFabricError::ArityMismatch {
                expected: 1,
                actual: 2
            })
        ));
    }

    #[test]
    fn semantic_support_fabric_bulk_build_matches_incremental_insert_exactly() {
        let (context, _, _, _) = fixture();
        let classes = [
            EqClassId::new(30_001),
            EqClassId::new(30_002),
            EqClassId::new(40_001),
            EqClassId::new(40_002),
        ];
        let rows = (0..4096_u64)
            .map(|row| {
                let signature = vec![
                    classes[usize::try_from(row).expect("test row fits usize") & 1],
                    classes[2 + ((usize::try_from(row).expect("test row fits usize") / 3) & 1)],
                ];
                (row, signature)
            })
            .collect::<Vec<_>>();

        let mut incremental = SemanticSupportFabric::new(context.revision(), 2);
        for (row, signature) in &rows {
            incremental.insert(*row, signature).unwrap();
        }
        let bulk = SemanticSupportFabric::from_rows_bulk(context.revision(), 2, rows).unwrap();

        assert_eq!(bulk, incremental);
        assert_eq!(
            bulk.projected_class_count(),
            incremental.projected_class_count()
        );
        assert_eq!(
            bulk.projection_atom_reference_count(),
            incremental.projection_atom_reference_count()
        );
    }

    #[test]
    fn semantic_support_fabric_bulk_preserves_first_unused_and_rejects_invalid_inputs() {
        let (context, _, _, _) = fixture();
        let class_a = EqClassId::new(50_001);
        let class_b = EqClassId::new(50_002);
        let rows = vec![
            (9_u64, vec![class_a]),
            (2, vec![class_b]),
            (7, vec![class_a]),
        ];
        let mut reference = SemanticSupportFabric::new(context.revision(), 1);
        for (row, signature) in &rows {
            reference.insert(*row, signature).unwrap();
        }
        let mut bulk = SemanticSupportFabric::from_rows_bulk(context.revision(), 1, rows).unwrap();
        let retained = bulk.clone();
        assert_eq!(bulk, reference);
        assert_eq!(
            bulk.remove(&9_u64).unwrap(),
            reference.remove(&9_u64).unwrap()
        );
        assert_eq!(bulk, reference);
        assert_eq!(
            bulk.remove(&7_u64).unwrap(),
            reference.remove(&7_u64).unwrap()
        );
        assert_eq!(bulk, reference);
        bulk.insert(11, &[class_a]).unwrap();
        reference.insert(11, &[class_a]).unwrap();
        assert_eq!(bulk, reference);
        assert_eq!(retained.row_count(), 3);

        assert!(matches!(
            SemanticSupportFabric::from_rows_bulk(
                context.revision(),
                1,
                vec![(1_u64, vec![class_a]), (1, vec![class_b])]
            ),
            Err(SemanticSupportFabricError::DuplicateRow(1))
        ));
        assert!(matches!(
            SemanticSupportFabric::from_rows_bulk(
                context.revision(),
                1,
                vec![(1_u64, vec![class_a, class_b])]
            ),
            Err(SemanticSupportFabricError::ArityMismatch {
                expected: 1,
                actual: 2
            })
        ));
    }

    #[test]
    fn annotation_overlay_is_atom_scoped_and_drops_dead_atoms() {
        let (context, registry, left_eq, _) = fixture();
        let mut catalog = RevisionObservableCatalog::new(&context).unwrap();
        let left = catalog
            .register_equivalence(&registry, &context, left_eq)
            .unwrap();
        let product = catalog.register_product(vec![left]).unwrap();
        let mut fabric = SupportAtomFabric::new(&catalog, product, vec![left]).unwrap();
        let class = catalog
            .observe_value(&registry, &context, left, &Value::I64(7))
            .unwrap();
        let atom = catalog.intern_product_class(product, vec![class]).unwrap();
        fabric.insert(&catalog, 10_u64, atom, &[class]).unwrap();
        let mut overlay = SupportAtomAnnotationOverlay::new(&fabric);
        assert_eq!(overlay.insert(&fabric, atom, 99_u64).unwrap(), None);
        assert_eq!(overlay.get(atom), Some(&99));
        fabric.remove(&10_u64).unwrap();
        overlay.retain_live(&fabric).unwrap();
        assert_eq!(overlay.get(atom), None);
    }
}
