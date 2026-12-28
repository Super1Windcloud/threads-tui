use crate::error::{AppError, Result};
use colored::Colorize;
use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use std::path::PathBuf;

/// Returns the CA storage directory (~/.threads-cli/).
fn ca_dir() -> PathBuf {
    crate::config::Config::config_path()
        .parent()
        .expect("config dir")
        .to_path_buf()
}

/// Returns (ca_cert_path, ca_key_path).
fn ca_paths() -> (PathBuf, PathBuf) {
    let dir = ca_dir();
    (dir.join("ca.pem"), dir.join("ca-key.pem"))
}

pub(super) fn ca_params() -> Result<rcgen::CertificateParams> {
    let mut params = rcgen::CertificateParams::new(vec!["Threads CLI CA".to_string()])
        .map_err(|e| AppError::Auth(format!("CA params failed: {}", e)))?;
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    params.key_usages = vec![
        rcgen::KeyUsagePurpose::KeyCertSign,
        rcgen::KeyUsagePurpose::CrlSign,
    ];
    params
        .distinguished_name
        .push(rcgen::DnType::OrganizationName, "Threads CLI");
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, "Threads CLI Local CA");

    Ok(params)
}

fn build_ca_cert(key: &rcgen::KeyPair) -> Result<rcgen::Certificate> {
    ca_params()?
        .self_signed(key)
        .map_err(|e| AppError::Auth(format!("CA cert signing failed: {}", e)))
}

/// Load existing CA or generate a new one.
/// Returns (ca_cert_pem, ca_key_pem).
pub fn ensure_ca() -> Result<(String, String)> {
    let (ca_cert_path, ca_key_path) = ca_paths();

    // Try loading existing CA key
    if ca_key_path.exists() {
        let key_pem = std::fs::read_to_string(&ca_key_path)?;
        let key = rcgen::KeyPair::from_pem(&key_pem)
            .map_err(|e| AppError::Auth(format!("CA key parse failed: {}", e)))?;
        let cert = build_ca_cert(&key)?;

        // Re-save cert in case params changed
        std::fs::write(&ca_cert_path, cert.pem())?;

        return Ok((cert.pem(), key.serialize_pem()));
    }

    // Generate new root CA
    let key = rcgen::KeyPair::generate()
        .map_err(|e| AppError::Auth(format!("CA key generation failed: {}", e)))?;
    let cert = build_ca_cert(&key)?;

    let cert_pem = cert.pem();
    let key_pem = key.serialize_pem();

    // Save to disk
    std::fs::write(&ca_cert_path, &cert_pem)?;
    std::fs::write(&ca_key_path, &key_pem)?;

    // Restrict CA key permissions
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&ca_key_path, std::fs::Permissions::from_mode(0o600))?;
    }

    Ok((cert_pem, key_pem))
}

/// Load the local CA key to sign the HTTPS callback certificate.
pub fn load_ca_for_signing() -> Result<rcgen::Issuer<'static, rcgen::KeyPair>> {
    let (_, ca_key_path) = ca_paths();
    if !ca_key_path.exists() {
        return Err(AppError::Auth(
            "CA not initialized. Run `threads-cli setup` first.".into(),
        ));
    }

    let key_pem = std::fs::read_to_string(&ca_key_path)?;
    let key = rcgen::KeyPair::from_pem(&key_pem)
        .map_err(|e| AppError::Auth(format!("CA key parse failed: {}", e)))?;
    Ok(rcgen::Issuer::new(ca_params()?, key))
}

pub fn issue_cert(
    issuer: &rcgen::Issuer<'_, rcgen::KeyPair>,
) -> Result<(CertificateDer<'static>, PrivatePkcs8KeyDer<'static>)> {
    let mut params = rcgen::CertificateParams::new(vec!["localhost".into(), "127.0.0.1".into()])
        .map_err(|e| AppError::Auth(format!("Cert params failed: {}", e)))?;
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, "localhost");

    let end_key = rcgen::KeyPair::generate()
        .map_err(|e| AppError::Auth(format!("End-entity key generation failed: {}", e)))?;
    let end_cert = params
        .signed_by(&end_key, issuer)
        .map_err(|e| AppError::Auth(format!("End-entity cert signing failed: {}", e)))?;

    Ok((end_cert.der().clone(), end_key.serialize_der().into()))
}

/// Check if the CA certificate is trusted by the system.
pub fn is_ca_trusted() -> bool {
    let (ca_cert_path, _) = ca_paths();
    if !ca_cert_path.exists() {
        return false;
    }

    let path = ca_cert_path.to_string_lossy();

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("security")
            .args(["verify-cert", "-c", &path, "-L", "-l"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("openssl")
            .args(["x509", "-hash", "-noout", "-in", &path])
            .output();
        match output {
            Ok(hash_output) if hash_output.status.success() => {
                let hash = String::from_utf8_lossy(&hash_output.stdout)
                    .trim()
                    .to_string();
                let cert_dirs = [
                    "/etc/ssl/certs",
                    "/usr/local/share/ca-certificates",
                    "/etc/pki/tls/certs",
                ];
                for dir in cert_dirs {
                    let link = format!("{}/{}.0", dir, hash);
                    if std::path::Path::new(dir).exists()
                        && std::path::Path::new(&link).exists()
                    {
                        return true;
                    }
                }
                false
            }
            _ => false,
        }
    }

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("certutil")
            .args(["-verifyStore", "Root", "Threads CLI Local CA"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        false
    }
}

/// Install the CA certificate into the system trust store.
/// Requires elevated privileges (sudo/admin).
pub fn install_ca() -> Result<()> {
    let (ca_cert_path, _) = ca_paths();
    if !ca_cert_path.exists() {
        return Err(AppError::Auth(
            "CA certificate not found. Run ensure_ca() first.".into(),
        ));
    }

    let path = ca_cert_path.to_string_lossy().to_string();

    #[cfg(target_os = "macos")]
    {
        println!("\n  Installing CA into macOS Keychain...");
        println!("  This requires administrator privileges (sudo).\n");

        let status = std::process::Command::new("sudo")
            .args([
                "security",
                "add-trusted-cert",
                "-d",
                "-r",
                "trustRoot",
                "-k",
                "/Library/Keychains/System.keychain",
                &path,
            ])
            .status()
            .map_err(|e| AppError::Auth(format!("Failed to run security command: {}", e)))?;

        if !status.success() {
            return Err(AppError::Auth(
                "Failed to install CA certificate. Make sure you have administrator access."
                    .into(),
            ));
        }
    }

    #[cfg(target_os = "linux")]
    {
        println!("\n  Installing CA into system certificate store...");
        println!("  This requires root privileges (sudo).\n");

        let dest = "/usr/local/share/ca-certificates/threads-cli-ca.crt";
        let status = std::process::Command::new("sudo")
            .args(["cp", &path, dest])
            .status()
            .map_err(|e| AppError::Auth(format!("Failed to copy CA cert: {}", e)))?;

        if !status.success() {
            return Err(AppError::Auth("Failed to copy CA certificate.".into()));
        }

        let status = std::process::Command::new("sudo")
            .arg("update-ca-certificates")
            .status()
            .map_err(|e| AppError::Auth(format!("Failed to update CA certs: {}", e)))?;

        if !status.success() {
            return Err(AppError::Auth("Failed to update CA certificates.".into()));
        }
    }

    #[cfg(target_os = "windows")]
    {
        println!("\n  Installing CA into Windows certificate store...");
        println!("  This requires administrator privileges.\n");

        let status = std::process::Command::new("certutil")
            .args(["-addstore", "Root", &path])
            .status()
            .map_err(|e| AppError::Auth(format!("Failed to run certutil: {}", e)))?;

        if !status.success() {
            return Err(AppError::Auth(
                "Failed to install CA certificate. Run as administrator.".into(),
            ));
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        return Err(AppError::Auth(
            "Automatic CA installation is not supported on this platform.".into(),
        ));
    }

    println!("{}", "\n  CA certificate installed successfully! ✓".green());
    Ok(())
}
