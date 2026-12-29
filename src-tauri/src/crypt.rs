//! Encryption with DPAPI: Windows keeps the key, tied to the user's account, so
//! there is no password to ask for and copied files are useless elsewhere.

use windows::{
    core::{Result, PCWSTR},
    Win32::{
        Foundation::{LocalFree, HLOCAL},
        Security::Cryptography::{
            CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        },
    },
};

pub fn encrypt(bytes: &[u8]) -> Result<Vec<u8>> {
    run(bytes, |input, output| unsafe {
        let flags = CRYPTPROTECT_UI_FORBIDDEN;
        CryptProtectData(input, PCWSTR::null(), None, None, None, flags, output)
    })
}

pub fn decrypt(bytes: &[u8]) -> Result<Vec<u8>> {
    run(bytes, |input, output| unsafe {
        let flags = CRYPTPROTECT_UI_FORBIDDEN;
        CryptUnprotectData(input, None, None, None, None, flags, output)
    })
}

fn run(
    bytes: &[u8],
    call: impl FnOnce(&CRYPT_INTEGER_BLOB, &mut CRYPT_INTEGER_BLOB) -> Result<()>,
) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        // Windows only reads the input, whatever the type says.
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    call(&input, &mut output)?;
    unsafe {
        let result = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(Some(HLOCAL(output.pbData.cast())));
        Ok(result)
    }
}
