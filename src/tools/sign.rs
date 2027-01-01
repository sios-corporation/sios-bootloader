use ed25519_dalek::{Signer, SigningKey, VerifyingKey};

use sha2::{Digest, Sha256};

use sios_bootloader::{
    boot::{BootConfig, BootTarget, LinuxKernelImage, VolumeSelector, config::MAX_CONFIG_SIZE},
    policy,
};

use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
};

use zeroize::Zeroizing;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn init(dir: &Path) -> Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(dir)?;

    if fs::metadata(dir)?.permissions().mode() & 0o022 != 0 {
        return Err("Unsafe key directory".into());
    }

    let mut seed = Zeroizing::new([0u8; 32]);

    File::open("/dev/urandom")?.read_exact(&mut *seed)?;

    let key = SigningKey::from_bytes(&seed);

    let public = dir.join("public.key");

    if public.try_exists()? {
        return Err("Public key already exists".into());
    }

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(dir.join("private.key"))?;

    file.write_all(&*seed)?;

    file.sync_all()?;

    let mut file = File::create_new(public)?;

    file.write_all(key.verifying_key().as_bytes())?;

    file.sync_all()?;

    Ok(())
}

fn read(root: &Path, name: &str, limit: usize) -> Result<Vec<u8>> {
    let rel = name.replace('\\', "/");

    let path = root.join(rel.trim_start_matches('/')).canonicalize()?;

    if !path.starts_with(root) || !path.is_file() {
        return Err(format!("Invalid path: {name}",).into());
    }

    let mut data = Vec::new();

    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut data)?;

    if data.is_empty() || data.len() > limit {
        return Err(format!("Invalid size: {name}",).into());
    }

    Ok(data)
}

fn manifest(root: &Path, config: &[u8]) -> Result<Vec<u8>> {
    let parsed =
        BootConfig::parse(std::str::from_utf8(config)?).map_err(|_| "Invalid config.sios")?;

    let mut body = policy::TAG.to_vec();

    body.extend(Sha256::digest(config));

    for entry in parsed.entries() {
        let BootTarget::LinuxNative(target) = entry.target() else {
            continue;
        };

        if matches!(target.volume_selector(), VolumeSelector::PartUuid(_),) {
            return Err("Explicit PARTUUID needs a volume mapping".into());
        }

        let kernel = read(root, target.kernel_path().as_str(), 128 << 20)?;

        LinuxKernelImage::parse(&kernel)
            .and_then(|image| image.validate_native_x86_64())
            .map_err(|_| "Invalid x86_64 bzImage")?;

        let mut initrd = Vec::new();

        for path in target.initrd_paths() {
            initrd.extend(read(root, path.as_str(), (512 << 20) - initrd.len())?);
        }

        body.extend(policy::record(
            entry.id().value(),
            &kernel,
            &initrd,
            target.command_line(),
        ));
    }

    Ok(body)
}

fn write_manifest(cfg: &Path, data: &[u8]) -> Result<()> {
    let tmp = cfg.join(format!(".boot-{}.tmp", std::process::id(),));

    let mut file = File::create_new(&tmp)?;

    let result = (|| -> Result<()> {
        file.write_all(data)?;

        file.sync_all()?;

        drop(file);

        fs::rename(&tmp, cfg.join("boot.sig"))?;

        File::open(cfg)?.sync_all()?;

        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }

    result
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);

    let cmd = args.next().unwrap_or_default();

    let esp = args.next();

    if args.next().is_some()
        || !matches!(cmd.as_str(), "init" | "sign" | "verify" | "public",)
        || (esp.is_some() && matches!(cmd.as_str(), "init" | "public",))
    {
        return Err("Usage: sios-sign init | public | sign [ESP] | verify [ESP]".into());
    }

    let dir = PathBuf::from(env::var_os("SIOS_KEYS").unwrap_or_else(|| "/etc/sios/keys".into()));

    if cmd == "init" {
        init(&dir)?;

        println!("Created {}", dir.display(),);

        return Ok(());
    }

    let public = VerifyingKey::from_bytes(fs::read(dir.join("public.key"))?.as_slice().try_into()?)
        .map_err(|_| "Invalid public key")?;

    if cmd == "public" {
        for byte in public.as_bytes() {
            print!("{byte:02x}");
        }

        println!();

        return Ok(());
    }

    let root = fs::canonicalize(esp.as_deref().unwrap_or("/boot"))?;

    if dir.canonicalize()?.starts_with(&root) {
        return Err("Keep keys outside ESP".into());
    }

    let cfg = root.join("EFI/SIOS/cfg").canonicalize()?;

    if !cfg.starts_with(&root) {
        return Err("Invalid cfg directory".into());
    }

    let config = read(&root, "EFI/SIOS/cfg/config.sios", MAX_CONFIG_SIZE)?;

    if cmd == "verify" {
        let data = read(&root, "EFI/SIOS/cfg/boot.sig", policy::MAX)?;

        if !policy::verify(&public, &config, &data) {
            return Err("Invalid signature or config.sios".into());
        }

        if data[..data.len() - 64] != manifest(&root, &config)? {
            return Err("Linux boot components changed".into());
        }

        println!("Verified {}", cfg.join("boot.sig").display(),);
    } else {
        let mut body = manifest(&root, &config)?;

        let path = dir.join("private.key");

        let meta = fs::symlink_metadata(&path)?;

        if !meta.is_file() || meta.permissions().mode() & 0o077 != 0 || meta.len() != 32 {
            return Err("Expected private.key mode 0600 and 32 bytes".into());
        }

        let mut seed = Zeroizing::new([0u8; 32]);

        File::open(path)?.read_exact(&mut *seed)?;

        let key = SigningKey::from_bytes(&seed);

        if key.verifying_key() != public {
            return Err("Key mismatch".into());
        }

        body.extend(key.sign(&body).to_bytes());

        if !policy::verify(&public, &config, &body) {
            return Err("Self-check failed".into());
        }

        write_manifest(&cfg, &body)?;

        println!("Signed {}", cfg.join("boot.sig").display(),);
    }

    Ok(())
}
