//! The atlas displays editable stock, not historical specimens. Bind its
//! resolved appearances only while painting the active session's catalogue.
use crate::storage::{self, atlas::Models};
use guppy_garden::{
    Sex,
    breeding_room::Origin,
    lineage::{Appearance, Genome, GenotypeSpec, Strain},
};
use std::{cell::RefCell, collections::HashMap, io, sync::Arc};

type Looks = HashMap<(Strain, usize), Appearance>;
thread_local! {
    static ACTIVE:RefCell<Option<Arc<Looks>>>=const {RefCell::new(None)};
}

pub(crate) struct Catalogue {
    pub(crate) models: Models,
    looks: Arc<Looks>,
}

impl Catalogue {
    pub(crate) fn load(slot: Option<&storage::Slot>, writable: bool) -> Self {
        let models = Models::load(slot, writable);
        let looks = models
            .entries()
            .filter_map(|(strain, sex, spec)| {
                Some(((strain, sex.slot()), spec.build().ok()?.appearance(sex)))
            })
            .collect();
        Self {
            models,
            looks: Arc::new(looks),
        }
    }

    pub(crate) fn write(
        &mut self,
        strain: Strain,
        sex: Sex,
        spec: Option<GenotypeSpec>,
    ) -> io::Result<()> {
        let look = spec
            .map(|s| s.build().map(|g| g.appearance(sex)))
            .transpose()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        self.models.write(strain, sex, spec)?;
        let looks = Arc::make_mut(&mut self.looks);
        let key = (strain, sex.slot());
        if let Some(value) = look {
            looks.insert(key, value);
        } else {
            looks.remove(&key);
        }
        Ok(())
    }

    pub(crate) fn spec(&self, strain: Strain, sex: Sex) -> GenotypeSpec {
        self.models
            .get(strain, sex)
            .unwrap_or_else(|| GenotypeSpec::from_strain(strain, sex))
    }

    pub(crate) fn enter<T>(&self, draw: impl FnOnce() -> T) -> T {
        struct Restore(Option<Arc<Looks>>);
        impl Drop for Restore {
            fn drop(&mut self) {
                ACTIVE.set(self.0.take());
            }
        }
        let _restore = Restore(ACTIVE.replace(Some(Arc::clone(&self.looks))));
        draw()
    }
}

pub(crate) fn custom(strain: Strain, sex: Sex) -> Option<Appearance> {
    ACTIVE.with_borrow(|looks| looks.as_ref()?.get(&(strain, sex.slot())).copied())
}

pub(crate) fn stock(strain: Strain, sex: Sex) -> Appearance {
    custom(strain, sex).unwrap_or_else(|| Genome::founder(strain, sex).appearance(sex))
}

pub(crate) fn origin(origin: Origin, sex: Sex) -> Appearance {
    if let Origin::Stock(strain) = origin
        && let Some(look) = custom(strain, sex)
    {
        return look;
    }
    origin.appearance(sex)
}
