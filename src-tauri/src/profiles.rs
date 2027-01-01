//! Only explicit profile edits are persisted. The scanner receives an immutable snapshot.
use crate::rules::profile::{Matcher, Profile};
use std::{
    fs,
    io::ErrorKind,
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[cfg(windows)]
fn crypt(input: &[u8], encrypt: bool) -> Result<Vec<u8>, &'static str> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::Cryptography::{
            CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        },
    };
    let source = CRYPT_INTEGER_BLOB {
        cbData: input.len().try_into().map_err(|_| "profile")?,
        pbData: input.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    // DPAPI reads source for this call only. Scope is the current Windows
    // user. Copy the returned blob before releasing the Windows allocation.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &source,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &source,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if ok == 0 || output.pbData.is_null() {
            return Err("profile");
        }
        let bytes = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
        let data = bytes.to_vec();
        bytes.fill(0);
        LocalFree(output.pbData.cast());
        Ok(data)
    }
}

#[cfg(not(windows))]
fn crypt(_: &[u8], _: bool) -> Result<Vec<u8>, &'static str> {
    Err("profile")
}

// Keep the encrypted revision from when the form was opened separate
// from the revision used for scans. A scan can see another window's save
// while this window still holds an old draft.
#[derive(Default)]
struct Cache {
    editing: Option<Vec<u8>>,
    observed: Option<Vec<u8>>,
    matcher: Option<Arc<Matcher>>,
}

fn read_profile(path: &std::path::Path) -> Result<Option<Vec<u8>>, &'static str> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err("profile"),
    }
}

fn decode(bytes: Option<&[u8]>) -> Result<Profile, &'static str> {
    let Some(bytes) = bytes else {
        return Ok(Profile::default());
    };
    let data = crypt(bytes, false)?;
    let (version, p): (u8, Profile) = serde_json::from_slice(&data).map_err(|_| "profile")?;
    if version != 1 {
        return Err("profile");
    }
    Ok(p)
}

pub(crate) struct Profiles {
    path: Option<PathBuf>,
    current: Mutex<Cache>,
}

impl Profiles {
    pub fn open(path: Option<PathBuf>) -> Self {
        let state = Self {
            path,
            current: Mutex::default(),
        };
        // Leave a damaged profile on disk for explicit recovery.
        let _ = state.begin_edit();
        state
    }

    fn read(&self, editing: bool) -> Result<Arc<Matcher>, &'static str> {
        let mut cache = self.current.lock().map_err(|_| "profile")?;
        let sealed = read_profile(self.path.as_ref().ok_or("profile")?)?;
        if editing {
            cache.editing = sealed.clone();
        }
        if cache.observed == sealed {
            if let Some(matcher) = &cache.matcher {
                return Ok(matcher.clone());
            }
        }
        let matcher = Arc::new(Matcher::new(decode(sealed.as_deref())?)?);
        cache.observed = sealed;
        cache.matcher = Some(matcher.clone());
        Ok(matcher)
    }

    pub fn snapshot(&self) -> Result<Arc<Matcher>, &'static str> {
        self.read(false)
    }
    pub fn begin_edit(&self) -> Result<Arc<Matcher>, &'static str> {
        self.read(true)
    }

    fn update(&self, profile: Option<Profile>) -> Result<(), &'static str> {
        let path = self.path.as_ref().ok_or("profile")?;
        let delete = profile.is_none();
        let next = Matcher::new(profile.unwrap_or_default())?;
        let mut cache = self.current.lock().map_err(|_| "profile")?;
        fs::create_dir_all(path.parent().ok_or("profile")?).map_err(|_| "profile")?;
        // Serialize the compare and replacement across running PrivacyBro
        // processes. The lock file contains no values and survives renames.
        let lock = fs::File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))
            .map_err(|_| "profile")?;
        lock.try_lock().map_err(|_| "profile_busy")?;
        let disk = read_profile(path)?;
        if disk != cache.editing {
            return Err("profile_changed");
        }
        if delete {
            if disk.is_some() {
                fs::remove_file(path).map_err(|_| "profile")?;
            }
        } else {
            // Never silently replace an unreadable file.
            decode(disk.as_deref())?;
            let bytes = serde_json::to_vec(&(1u8, &next.profile)).map_err(|_| "profile")?;
            let sealed = crypt(&bytes, true)?;
            let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
            let replace = || -> std::io::Result<()> {
                use std::io::Write;
                let mut file = fs::File::create(&tmp)?;
                file.write_all(&sealed)?;
                file.sync_all()?;
                drop(file);
                fs::rename(&tmp, path)
            };
            if replace().is_err() {
                let _ = fs::remove_file(tmp);
                return Err("profile");
            }
        }
        let saved = read_profile(path)?;
        if delete != saved.is_none() || decode(saved.as_deref())? != next.profile {
            return Err("profile_changed");
        }
        cache.editing = saved.clone();
        cache.observed = saved;
        cache.matcher = Some(Arc::new(next));
        Ok(())
    }
}

#[tauri::command]
pub(crate) fn get_profile(state: tauri::State<'_, Profiles>) -> Result<Profile, &'static str> {
    Ok(state.begin_edit()?.profile.clone())
}

#[tauri::command]
pub(crate) fn save_profile(
    state: tauri::State<'_, Profiles>,
    profile: Profile,
) -> Result<(), &'static str> {
    state.update(Some(profile))
}

#[tauri::command]
pub(crate) fn delete_profile(state: tauri::State<'_, Profiles>) -> Result<(), &'static str> {
    state.update(None)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn stale_editor_cannot_undo_saved_addresses_and_phrases() {
        let path = std::env::temp_dir().join(format!("pb-multi-{}.dpapi", std::process::id()));
        assert!(!path.exists());
        let open = || Profiles::open(Some(path.clone()));
        let a = open();
        a.update(Some(Profile {
            addresses: vec!["15 Cedar Lane".into()],
            ..Default::default()
        }))
        .unwrap();
        let b = open();
        let mut stale = b.begin_edit().unwrap().profile.clone();
        let mut edit = a.begin_edit().unwrap().profile.clone();
        edit.addresses.push("8 Oak Terrace".into());
        edit.custom.push("alpine".into());
        a.update(Some(edit.clone())).unwrap();
        // Scanning refreshes a stale copy without authorizing a stale save.
        assert!(b.snapshot().unwrap().profile == edit);
        stale.general_names = true;
        assert_eq!(b.update(Some(stale)), Err("profile_changed"));
        assert_eq!(b.update(None), Err("profile_changed"));
        assert!(open().snapshot().unwrap().profile == edit);
        let mut newer = b.begin_edit().unwrap().profile.clone();
        newer.general_names = true;
        b.update(Some(newer.clone())).unwrap();
        assert!(a.snapshot().unwrap().profile == newer);
        b.update(None).unwrap();
        assert!(a.snapshot().unwrap().profile.addresses.is_empty());
        fs::remove_file(path.with_extension("lock")).unwrap();
    }
    #[test]
    fn encrypted_save_reload_update_reject_corruption_and_delete() {
        let path =
            std::env::temp_dir().join(format!("privacybro-p063-{}.dpapi", std::process::id()));
        assert!(!path.exists());
        let open = || Profiles::open(Some(path.clone()));
        let state = open();
        assert!(!state.snapshot().unwrap().profile.general_names);
        let name = "Fabricated Quinn";
        state
            .update(Some(Profile {
                names: vec![name.into()],
                general_names: true,
                ..Default::default()
            }))
            .unwrap();
        let bytes = fs::read(&path).unwrap();
        assert!(!bytes.windows(name.len()).any(|w| w == name.as_bytes()));
        let reload = open();
        assert!(reload.snapshot().unwrap().profile.general_names);
        assert_eq!(reload.snapshot().unwrap().profile.names[0], name);
        assert!(reload
            .update(Some(Profile {
                phones: vec!["BAD".into()],
                ..Default::default()
            }))
            .is_err());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        reload.update(Some(Profile::default())).unwrap();
        assert!(open().snapshot().unwrap().profile.names.is_empty());
        fs::write(&path, b"corrupt").unwrap();
        let broken = open();
        assert!(broken.snapshot().is_err());
        assert!(broken.update(Some(Profile::default())).is_err());
        broken.update(None).unwrap();
        assert!(!path.exists());
        assert!(!broken.snapshot().unwrap().profile.general_names);
        fs::remove_file(path.with_extension("lock")).unwrap();
    }
}
