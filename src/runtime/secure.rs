use alloc::vec::Vec;

use ed25519_dalek::VerifyingKey;

use uefi::{
    CStr16, Status, cstr16,
    runtime::{self, VariableVendor},
};

use crate::{
    boot::{LinuxNativeTarget, SecureBootMode, StorageVolume},
    policy,
};

use super::error::{RuntimeError, RuntimeResult};

fn __sios_denied(stage: &'static str) -> RuntimeError {
    RuntimeError::new(stage, Status::SECURITY_VIOLATION)
}

fn __sios_uefi_flag(name: &CStr16) -> RuntimeResult<u8> {
    let mut buffer = [0u8];

    let (value, _) = runtime::get_variable(name, &VariableVendor::GLOBAL_VARIABLE, &mut buffer)
        .map_err(|_| __sios_denied("Cannot read Secure Boot state"))?;

    match value {
        [value @ 0..=1] => Ok(*value),

        _ => Err(__sios_denied("Invalid Secure Boot flag")),
    }
}

fn __sios_uefi_mode(secure: u8, setup: u8) -> RuntimeResult<SecureBootMode> {
    match (secure, setup) {
        (1, 0) => Ok(SecureBootMode::Enabled),

        (0, 0 | 1) => Ok(SecureBootMode::Disabled),

        _ => Err(__sios_denied("Inconsistent Secure Boot state")),
    }
}

pub(super) fn __sios_uefi_secure_boot() -> RuntimeResult<SecureBootMode> {
    __sios_uefi_mode(
        __sios_uefi_flag(cstr16!("SecureBoot"))?,
        __sios_uefi_flag(cstr16!("SetupMode"))?,
    )
}

pub(super) struct SecureBootManager(Option<Vec<u8>>);

impl SecureBootManager {
    pub(super) fn enabled(&self) -> bool {
        self.0.is_some()
    }

    pub(super) fn __sios_revalidate(&self) -> RuntimeResult<()> {
        let enabled = __sios_uefi_secure_boot()? == SecureBootMode::Enabled;

        if enabled != self.enabled() {
            return Err(__sios_denied("Secure Boot state changed"));
        }

        Ok(())
    }

    pub(super) fn __sios_open(
        volume: &mut StorageVolume,
        mode: SecureBootMode,
        config: &[u8],
    ) -> RuntimeResult<Self> {
        if mode == SecureBootMode::Disabled {
            return Ok(Self(None));
        }

        let err = || __sios_denied("Invalid SIOS public key");

        let hex = option_env!("SIOS_PUBLIC_KEY")
            .filter(|s| s.len() == 64 && s.is_ascii())
            .ok_or_else(err)?;

        let mut bytes = [0; 32];

        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).map_err(|_| err())?;
        }

        let key = VerifyingKey::from_bytes(&bytes).map_err(|_| err())?;

        let data = volume
            .read_file(r"\EFI\SIOS\cfg\boot.sig", policy::MAX)
            .map_err(|_| __sios_denied("Cannot read boot.sig"))?;

        if !policy::verify(&key, config, &data) {
            return Err(__sios_denied("Invalid boot.sig or config.sios"));
        }

        Ok(Self(Some(data)))
    }

    pub(super) fn __sios_verify_native(
        &self,

        target: &LinuxNativeTarget,

        id: u32,

        kernel: &[u8],
        initrd: &[u8],
    ) -> RuntimeResult<SecureBootMode> {
        let Some(data) = &self.0 else {
            return Ok(SecureBootMode::Disabled);
        };

        let expected = policy::record(id, kernel, initrd, target.command_line());

        if !data[40..data.len() - 64]
            .chunks_exact(36)
            .any(|record| record == expected)
        {
            return Err(__sios_denied("Linux boot signature mismatch"));
        }

        __sios_x86_64_validate_candidate(kernel)?;

        Ok(SecureBootMode::Enabled)
    }
}

fn __sios_x86_64_validate_candidate(data: &[u8]) -> RuntimeResult<()> {
    use super::error::RuntimeContext;

    let image = crate::boot::LinuxKernelImage::parse(data).context("Invalid bzImage")?;

    image
        .validate_native_x86_64()
        .context("Unsupported x86_64 image")
}
