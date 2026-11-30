use crate::database::error;
use crate::models::StorageError;

pub(super) enum Operation {
    Protect,
    Unprotect,
}

#[cfg(not(windows))]
pub(super) fn transform(_: &[u8], _: Operation) -> Result<Vec<u8>, StorageError> {
    Err(error("DPAPI", "密钥需要在 Windows 账户中读取与保存"))
}

#[cfg(windows)]
pub(super) fn transform(bytes: &[u8], operation: Operation) -> Result<Vec<u8>, StorageError> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes
            .len()
            .try_into()
            .map_err(|_| error("DPAPI", "密钥数据过长"))?,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // Both calls borrow the input during the call and allocate the result with LocalAlloc.
    // Without CRYPTPROTECT_LOCAL_MACHINE the blob is bound to the current Windows user.
    let ok = unsafe {
        match operation {
            Operation::Protect => CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            ),
            Operation::Unprotect => CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            ),
        }
    };
    if ok == 0 {
        let message = match operation {
            Operation::Protect => "无法使用当前 Windows 账户保护密钥",
            Operation::Unprotect => "无法使用当前 Windows 账户读取密钥，请重新填写",
        };
        return Err(error("DPAPI", message));
    }
    // A successful call supplies cbData readable bytes. A zero-length result
    // needs no slice (the Windows allocation may then be null).
    unsafe {
        let result = if output.cbData == 0 {
            vec![]
        } else {
            std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec()
        };
        LocalFree(output.pbData.cast());
        Ok(result)
    }
}
