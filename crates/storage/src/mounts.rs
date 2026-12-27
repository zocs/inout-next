//! Linux bind mounts preserve inode/link counts. Compare their filesystem paths
//! using the bounded mount table, without enumerating unrelated shared files.
use share_domain::Error;
use std::io::Read;
use std::path::{Path, PathBuf};

const MAX_TABLE_BYTES: u64 = 4 * 1024 * 1024;
const MAX_MOUNTS: usize = 16_384;

struct Mount {
    device: String,
    root: PathBuf,
    point: PathBuf,
}

fn decode(value: &str) -> Result<PathBuf, Error> {
    use std::os::unix::ffi::OsStringExt;
    let input = value.as_bytes();
    let mut bytes = Vec::new();
    let mut i = 0;
    while i < input.len() {
        if input[i] == 92 {
            let code = input.get(i + 1..i + 4).ok_or(Error::Forbidden)?;
            bytes.push(match code {
                b"040" => b' ',
                b"011" => b'\t',
                b"012" => b'\n',
                b"134" => 92,
                _ => return Err(Error::Forbidden),
            });
            i += 4;
        } else {
            bytes.push(input[i]);
            i += 1;
        }
    }
    let path = PathBuf::from(std::ffi::OsString::from_vec(bytes));
    if !path.is_absolute() {
        return Err(Error::Forbidden);
    }
    Ok(path)
}

fn parse(table: &str) -> Result<Vec<Mount>, Error> {
    let mut mounts = Vec::new();
    for line in table.lines() {
        if mounts.len() == MAX_MOUNTS {
            return Err(Error::TooLarge);
        }
        let fields: Vec<_> = line.split_whitespace().take(6).collect();
        if fields.len() != 6 {
            return Err(Error::Forbidden);
        }
        mounts.push(Mount {
            device: fields[2].to_owned(),
            root: decode(fields[3])?,
            point: decode(fields[4])?,
        });
    }
    Ok(mounts)
}

fn projections<'a>(mounts: &'a [Mount], path: &Path) -> Result<Vec<(&'a str, PathBuf)>, Error> {
    let containing = mounts
        .iter()
        .filter(|mount| path.starts_with(&mount.point))
        .max_by_key(|mount| mount.point.components().count())
        .ok_or(Error::Forbidden)?;
    let mut result = vec![(
        containing.device.as_str(),
        containing.root.join(
            path.strip_prefix(&containing.point)
                .map_err(|_| Error::Forbidden)?,
        ),
    )];
    for mount in mounts {
        if mount.point.starts_with(path) {
            result.push((mount.device.as_str(), mount.root.clone()));
        }
    }
    Ok(result)
}

fn isolated(mounts: &[Mount], shared: &Path, assets: &Path) -> Result<(), Error> {
    let shared = projections(mounts, shared)?;
    let assets = projections(mounts, assets)?;
    for (shared_device, shared_path) in &shared {
        for (asset_device, asset_path) in &assets {
            if shared_device == asset_device
                && (shared_path.starts_with(asset_path) || asset_path.starts_with(shared_path))
            {
                return Err(Error::Forbidden);
            }
        }
    }
    Ok(())
}

pub(crate) fn validate(shared: &Path, assets: &Path) -> Result<(), Error> {
    let mut table = String::new();
    std::fs::File::open("/proc/self/mountinfo")
        .map_err(crate::io_error)?
        .take(MAX_TABLE_BYTES + 1)
        .read_to_string(&mut table)
        .map_err(crate::io_error)?;
    if table.len() as u64 > MAX_TABLE_BYTES {
        return Err(Error::TooLarge);
    }
    isolated(&parse(&table)?, shared, assets)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check(extra: &str, shared: &str, assets: &str) -> Result<(), Error> {
        let table = format!("1 0 8:1 / / rw - ext4 /dev/root rw\n{extra}");
        isolated(&parse(&table)?, Path::new(shared), Path::new(assets))
    }
    #[test]
    fn rejects_file_and_directory_bind_aliases_in_either_namespace() {
        for extra in [
            "2 1 8:1 /share/secret /web/index.html rw - ext4 /dev/root rw",
            "2 1 8:1 /share/private /web/nested rw - ext4 /dev/root rw",
            "2 1 8:1 /web /share/nested rw - ext4 /dev/root rw",
        ] {
            assert!(matches!(
                check(extra, "/share", "/web"),
                Err(Error::Forbidden)
            ));
        }
    }
    #[test]
    fn compares_containing_mounts_and_allows_independent_bind_roots() {
        let table = "2 1 8:1 /data /share rw - ext4 /dev/root rw\n3 1 8:1 /data/ui /web rw - ext4 /dev/root rw";
        assert!(check(table, "/share", "/web").is_err());
        let table = "2 1 8:1 /data/files /share rw - ext4 /dev/root rw\n3 1 8:1 /data/assets /web rw - ext4 /dev/root rw";
        assert!(check(table, "/share", "/web").is_ok());
        assert!(check("", "/share", "/web").is_ok());
    }
    #[test]
    fn decodes_mount_names_and_rejects_malformed_tables() {
        assert_eq!(
            decode(r"/folder\040name\134suffix").unwrap(),
            Path::new("/folder name\\suffix")
        );
        assert!(decode(r"/bad\123").is_err());
        assert!(parse("broken").is_err());
    }
}
