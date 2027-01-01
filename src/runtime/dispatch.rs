use crate::boot::{self, BootManager, BootTarget, StorageManager, x86_64::serial};

use super::{
    console, error::RuntimeResult, menu, native::NativeBootRequest, secure::SecureBootManager,
};

pub(super) fn run(
    mut manager: BootManager,
    mut storage: StorageManager,
    policy: SecureBootManager,
) -> RuntimeResult<NativeBootRequest> {
    let mut timeout = manager.timeout_seconds();

    let mut message = "";

    loop {
        menu::run(&mut manager, &storage, timeout, message)?;

        timeout = 0;

        let entry = manager.selected_entry();

        serial::write_line(format_args!(
            "[BOOT] ID={} BUTTON={} TARGET={:?}",
            entry.id().value(),
            entry.button(),
            entry.kind(),
        ));

        policy.__sios_revalidate()?;

        match entry.target() {
            BootTarget::LinuxNative(target) => {
                match NativeBootRequest::load(&mut storage, target, entry.id().value(), &policy) {
                    Ok(request) => {
                        return Ok(request);
                    }

                    Err(error) => {
                        serial::write_line(format_args!("[NATIVE] {}", error,));

                        message = error.stage;
                    }
                }
            }

            BootTarget::LinuxEfiStub(_) if policy.enabled() => {
                message = "Secure Boot: use native Linux instead of stub";
            }

            BootTarget::EfiChainload(target)
                if policy.enabled() && target.load_options().is_some() =>
            {
                message = "Secure Boot: EFI load options blocked";
            }

            BootTarget::LinuxEfiStub(target) | BootTarget::EfiChainload(target) => {
                console::clear();

                message = match boot::chainload(&mut storage, target) {
                    Ok(()) => "EFI APPLICATION RETURNED",

                    Err(error) => {
                        serial::write_line(format_args!(
                            "[EFI] {:?}: {:?}",
                            error.stage(),
                            error.status(),
                        ));

                        "EFI CHAINLOAD FAILED"
                    }
                };

                console::clear();
            }
        }
    }
}
