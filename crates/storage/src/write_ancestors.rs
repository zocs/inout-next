//! Active writes reserve ancestor identities against service-owned mutations.
use crate::{directory, identity::Identity, io_error, protected::ProtectedObjects};
use cap_std::fs::Dir;
use share_domain::{Error, RelativePath};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[derive(Default)]
pub(crate) struct WriteAncestors(Mutex<HashMap<Identity, usize>>);

pub(crate) struct Reservation {
    registry: Arc<WriteAncestors>,
    identities: Vec<Identity>,
}

fn identity(dir: &Dir) -> Result<Identity, Error> {
    Identity::of(&dir.try_clone().map_err(io_error)?.into_std_file())
}

impl WriteAncestors {
    /// Caller holds the mutation admission lock until the reservation is live.
    pub(crate) fn reserve_parent(
        self: &Arc<Self>,
        root: &Dir,
        protected: &ProtectedObjects,
        path: &RelativePath,
    ) -> Result<(Dir, String, Reservation), Error> {
        if path.as_str().is_empty() {
            return Err(Error::InvalidPath);
        }
        let (parent, name) = path
            .as_str()
            .rsplit_once('/')
            .unwrap_or(("", path.as_str()));
        let mut dir = root.try_clone().map_err(io_error)?;
        let mut identities = vec![identity(&dir)?];
        if !parent.is_empty() {
            for part in parent.split('/') {
                dir = directory(&dir, protected, part)?;
                identities.push(identity(&dir)?);
            }
        }
        let mut registry = self.0.lock().map_err(|_| Error::Conflict)?;
        for id in &identities {
            *registry.entry(*id).or_default() += 1;
        }
        Ok((
            dir,
            name.to_owned(),
            Reservation {
                registry: self.clone(),
                identities,
            },
        ))
    }

    pub(crate) fn check(&self, dir: &Dir) -> Result<(), Error> {
        let id = identity(dir)?;
        if self
            .0
            .lock()
            .map_err(|_| Error::Conflict)?
            .contains_key(&id)
        {
            Err(Error::Conflict)
        } else {
            Ok(())
        }
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        if let Ok(mut registry) = self.registry.0.lock() {
            for id in &self.identities {
                if let Some(count) = registry.get_mut(id) {
                    *count -= 1;
                    if *count == 0 {
                        registry.remove(id);
                    }
                }
            }
        }
    }
}
