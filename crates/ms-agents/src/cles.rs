//! Keys live in the credential store of Windows. Never in a file, a journal or a film.

#[cfg(windows)]
mod coffre {
    use ms_core::langue::l;
    use windows_sys::Win32::Security::Credentials::{
        CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
        CRED_TYPE_GENERIC,
    };

    fn large(nom: &str) -> Vec<u16> {
        format!("MotionStudio/{nom}")
            .encode_utf16()
            .chain([0])
            .collect()
    }
    pub fn garde(nom: &str, cle: &str) -> Result<(), String> {
        let (mut cible, mut qui) = (large(nom), large("cle"));
        // SAFETY: a structure of plain numbers and pointers, for which zero is « nothing ».
        let mut c: CREDENTIALW = unsafe { std::mem::zeroed() };
        c.Type = CRED_TYPE_GENERIC;
        c.TargetName = cible.as_mut_ptr();
        c.UserName = qui.as_mut_ptr();
        c.CredentialBlobSize = cle.len() as u32;
        c.CredentialBlob = cle.as_ptr().cast_mut();
        c.Persist = CRED_PERSIST_LOCAL_MACHINE;
        // SAFETY: every pointer above outlives the call, and Windows copies what they show.
        if unsafe { CredWriteW(&c, 0) } == 0 {
            Err(l(
                "Windows n'a pas gardé la clé.",
                "Windows did not keep the key.",
            )
            .into())
        } else {
            Ok(())
        }
    }
    pub fn lis(nom: &str) -> Option<String> {
        let mut c: *mut CREDENTIALW = std::ptr::null_mut();
        // SAFETY: on success Windows gives one structure, read here then given back with `CredFree`.
        unsafe {
            if CredReadW(large(nom).as_ptr(), CRED_TYPE_GENERIC, 0, &mut c) == 0 {
                return None;
            }
            let b =
                std::slice::from_raw_parts((*c).CredentialBlob, (*c).CredentialBlobSize as usize)
                    .to_vec();
            CredFree(c.cast());
            String::from_utf8(b).ok()
        }
    }
    pub fn oublie(nom: &str) {
        // SAFETY: the name ends with a zero. A key that is not there changes nothing.
        unsafe { CredDeleteW(large(nom).as_ptr(), CRED_TYPE_GENERIC, 0) };
    }
}
#[cfg(not(windows))]
mod coffre {
    use ms_core::langue::l;
    pub fn garde(_: &str, _: &str) -> Result<(), String> {
        Err(l(
            "Le coffre à clés n'existe pour l'instant que sous Windows.",
            "For now, keys can only be kept on Windows.",
        )
        .into())
    }
    pub fn lis(_: &str) -> Option<String> {
        None
    }
    pub fn oublie(_: &str) {}
}
pub use coffre::{garde, lis, oublie};

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn a_key_is_kept_then_forgotten() {
        let nom = format!("essai-{}", std::process::id());
        super::garde(&nom, "pas-une-vraie-clé").unwrap();
        assert_eq!(super::lis(&nom).as_deref(), Some("pas-une-vraie-clé"));
        super::oublie(&nom);
        assert_eq!(super::lis(&nom), None);
    }
}
