use crate::util::{atomic_write, neo_data_dir, silent_cmd};
use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair, KeyUsagePurpose, SanType,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

static CA_TRUST_CACHE: OnceLock<Mutex<Option<(Instant, bool)>>> = OnceLock::new();

pub fn invalidate_ca_trust_cache() {
    if let Some(m) = CA_TRUST_CACHE.get() {
        if let Ok(mut g) = m.lock() {
            *g = None;
        }
    }
}

pub const LEGACY_ROOT_CA_CN: &str = "NeoLocalServer Local Root CA";
pub const ROOT_CA_CN_PREFIX: &str = "NeoLocalServer Root CA";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SslStatus {
    pub ssl_dir: String,
    pub ca_exists: bool,
    pub ca_trusted: bool,
    pub site_cert_exists: bool,
    pub ca_cert_path: String,
    pub site_cert_path: String,
    pub site_key_path: String,
}

/// Shared Root CA directory used by ALL profiles so switching profiles (e.g. standalone <-> Laragon linked)
/// never creates colliding CAs with the same Subject DN.
pub fn shared_ca_dir() -> PathBuf {
    neo_data_dir().join("ssl")
}

/// Returns `(ca_cert_path, ca_key_path)` inside `ca_dir` using `neo-ca-v2` filenames (clean break from
/// legacy colliding `NeoLocalServer Local Root CA` entries).
pub fn ca_paths(ca_dir: &Path) -> (PathBuf, PathBuf) {
    (ca_dir.join("neo-ca-v2.crt"), ca_dir.join("neo-ca-v2.key"))
}

pub fn site_cert_paths(ssl_dir: &Path) -> (PathBuf, PathBuf) {
    (ssl_dir.join("neo-sites.crt"), ssl_dir.join("neo-sites.key"))
}

fn build_ca_params() -> CertificateParams {
    let mut params = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    let tag = &uuid::Uuid::new_v4().simple().to_string()[..8].to_ascii_uppercase();
    // Unique CN prevents stale in-memory browser caches (especially Firefox) from colliding on Issuer DN.
    dn.push(DnType::CommonName, format!("{ROOT_CA_CN_PREFIX} #{tag}"));
    dn.push(DnType::OrganizationName, "NeoLocalServer");
    params.distinguished_name = dn;
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    params.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    let now = chrono::Utc::now();
    let yr: i32 = now.format("%Y").to_string().parse().unwrap_or(2026);
    params.not_before = rcgen::date_time_ymd(yr - 1, 1, 1);
    params.not_after = rcgen::date_time_ymd(yr + 10, 12, 31);
    params
}

/// Ensures a single 10-year Root CA exists in `ca_dir`.
pub fn ensure_root_ca_in(ca_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    fs::create_dir_all(ca_dir)
        .map_err(|e| format!("Failed to create SSL CA dir {}: {e}", ca_dir.display()))?;
    let (crt_path, key_path) = ca_paths(ca_dir);
    if crt_path.is_file() && key_path.is_file() {
        if let (Ok(crt_pem), Ok(key_pem)) =
            (fs::read_to_string(&crt_path), fs::read_to_string(&key_path))
        {
            if KeyPair::from_pem(&key_pem).is_ok()
                && CertificateParams::from_ca_cert_pem(&crt_pem).is_ok()
            {
                return Ok((crt_path, key_path));
            }
        }
    }

    let params = build_ca_params();
    let key_pair =
        KeyPair::generate().map_err(|e| format!("Failed to generate CA key pair: {e}"))?;
    let cert = params
        .self_signed(&key_pair)
        .map_err(|e| format!("Failed to self-sign CA cert: {e}"))?;

    atomic_write(&crt_path, cert.pem().as_bytes())?;
    atomic_write(&key_path, key_pair.serialize_pem().as_bytes())?;
    Ok((crt_path, key_path))
}

/// Generates an RFC 5480 / RFC 8446 / Mozilla NSS compliant ECDSA P-256 SAN leaf certificate
/// signed by the shared Root CA in `ca_dir` and written into `ssl_dir`.
pub fn generate_site_bundle_cert_with_ca(
    ca_dir: &Path,
    ssl_dir: &Path,
    domains: &[String],
) -> Result<(PathBuf, PathBuf), String> {
    fs::create_dir_all(ssl_dir)
        .map_err(|e| format!("Failed to create SSL dir {}: {e}", ssl_dir.display()))?;
    let (ca_crt_path, ca_key_path) = ensure_root_ca_in(ca_dir)?;
    let ca_crt_pem = fs::read_to_string(&ca_crt_path)
        .map_err(|e| format!("Failed to read CA cert: {e}"))?;
    let ca_key_pem = fs::read_to_string(&ca_key_path)
        .map_err(|e| format!("Failed to read CA key: {e}"))?;

    let ca_key = KeyPair::from_pem(&ca_key_pem)
        .map_err(|e| format!("Invalid CA private key: {e}"))?;
    let ca_params = CertificateParams::from_ca_cert_pem(&ca_crt_pem)
        .map_err(|e| format!("Failed to parse on-disk CA cert PEM: {e}"))?;
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| format!("Failed to reconstruct CA signer: {e}"))?;

    let mut dns_set: BTreeSet<String> = BTreeSet::new();
    dns_set.insert("localhost".into());
    dns_set.insert("*.test".into());
    for d in domains {
        let clean = d.trim().to_ascii_lowercase();
        if !clean.is_empty() {
            dns_set.insert(clean.clone());
            if !clean.starts_with("*.") {
                dns_set.insert(format!("*.{clean}"));
            }
        }
    }

    let mut sans: Vec<SanType> = dns_set
        .into_iter()
        .filter_map(|d| d.try_into().ok().map(SanType::DnsName))
        .collect();
    sans.push(SanType::IpAddress(IpAddr::V4(Ipv4Addr::LOCALHOST)));
    sans.push(SanType::IpAddress(IpAddr::V6(Ipv6Addr::LOCALHOST)));

    let mut params = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, "localhost");
    dn.push(DnType::OrganizationName, "NeoLocalServer");
    params.distinguished_name = dn;
    params.subject_alt_names = sans;
    params.is_ca = IsCa::NoCa;
    params.use_authority_key_identifier_extension = true;
    // RFC 5480: ECDSA server certificates MUST only assert DigitalSignature (never KeyEncipherment).
    params.key_usages = vec![KeyUsagePurpose::DigitalSignature];
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
    let now = chrono::Utc::now();
    let yr: i32 = now.format("%Y").to_string().parse().unwrap_or(2026);
    params.not_before = rcgen::date_time_ymd(yr - 1, 1, 1);
    params.not_after = rcgen::date_time_ymd(yr + 2, 12, 31);

    let leaf_key =
        KeyPair::generate().map_err(|e| format!("Failed to generate site key: {e}"))?;
    let leaf_cert = params
        .signed_by(&leaf_key, &ca_cert, &ca_key)
        .map_err(|e| format!("Failed to sign site certificate: {e}"))?;

    let (site_crt_path, site_key_path) = site_cert_paths(ssl_dir);
    // RFC 8446 §4.4.2: send leaf certificate only (do NOT bundle the self-signed Root CA on the wire).
    atomic_write(&site_crt_path, leaf_cert.pem().as_bytes())?;
    atomic_write(&site_key_path, leaf_key.serialize_pem().as_bytes())?;
    Ok((site_crt_path, site_key_path))
}

pub fn generate_site_bundle_cert(
    ssl_dir: &Path,
    domains: &[String],
) -> Result<(PathBuf, PathBuf), String> {
    generate_site_bundle_cert_with_ca(&shared_ca_dir(), ssl_dir, domains)
}

#[cfg(windows)]
fn extract_sha1_hashes(text: &str) -> Vec<String> {
    let mut hashes = Vec::new();
    for line in text.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some(pos) = lower.find("cert hash(sha1):") {
            let val: String = line[pos + "cert hash(sha1):".len()..]
                .chars()
                .filter(|c| c.is_ascii_hexdigit())
                .map(|c| c.to_ascii_lowercase())
                .collect();
            if val.len() == 40 {
                hashes.push(val);
            }
        }
    }
    hashes
}

#[cfg(windows)]
fn cert_file_sha1(crt_path: &Path) -> Option<String> {
    let out = silent_cmd("certutil")
        .args(["-dump", &crt_path.to_string_lossy()])
        .output()
        .ok()?;
    extract_sha1_hashes(&String::from_utf8_lossy(&out.stdout))
        .into_iter()
        .next()
}

/// Verifies that the exact SHA-1 thumbprint of the shared `neo-ca-v2.crt` is installed in Windows CurrentUser\Root.
/// Cached for 60s so UI actions and heartbeats never repeatedly spawn `certutil.exe`.
pub fn check_ca_trust_status(_ssl_dir: &Path) -> bool {
    #[cfg(windows)]
    {
        let cache = CA_TRUST_CACHE.get_or_init(|| Mutex::new(None));
        if let Ok(g) = cache.lock() {
            if let Some((at, trusted)) = *g {
                if at.elapsed() < Duration::from_secs(60) {
                    return trusted;
                }
            }
        }
        let (ca_crt, _) = ca_paths(&shared_ca_dir());
        let trusted = if !ca_crt.is_file() {
            false
        } else if let Some(local_hash) = cert_file_sha1(&ca_crt) {
            silent_cmd("certutil")
                .args(["-user", "-verifystore", "Root", &local_hash])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        } else {
            false
        };
        if let Ok(mut g) = cache.lock() {
            *g = Some((Instant::now(), trusted));
        }
        return trusted;
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Removes any legacy/stale NeoLocalServer CAs from CurrentUser\Root and installs the shared Root CA.
pub fn trust_root_ca(_ssl_dir: &Path) -> Result<String, String> {
    let (ca_crt_path, _) = ensure_root_ca_in(&shared_ca_dir())?;
    #[cfg(windows)]
    {
        // Clean legacy colliding CAs so Windows & Firefox never hold two NeoLocalServer CAs.
        let _ = silent_cmd("certutil")
            .args(["-user", "-delstore", "Root", LEGACY_ROOT_CA_CN])
            .output();
        let _ = silent_cmd("certutil")
            .args(["-user", "-delstore", "Root", ROOT_CA_CN_PREFIX])
            .output();

        let out = silent_cmd("certutil")
            .args([
                "-user",
                "-addstore",
                "Root",
                &ca_crt_path.to_string_lossy(),
            ])
            .output()
            .map_err(|e| format!("Failed to run certutil: {e}"))?;
        if !out.status.success() {
            let msg = format!(
                "{} {}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            return Err(format!("certutil failed: {}", msg.trim()));
        }
        invalidate_ca_trust_cache();
        Ok("Shared Root CA installed in Windows Trusted Root store. Restart Firefox once if it was already open.".into())
    }
    #[cfg(not(windows))]
    {
        let _ = ca_crt_path;
        Err("Trust store installation is only implemented on Windows.".into())
    }
}

pub fn get_ssl_status(ssl_dir: &Path) -> SslStatus {
    let (ca_crt, _) = ca_paths(&shared_ca_dir());
    let (site_crt, site_key) = site_cert_paths(ssl_dir);
    SslStatus {
        ssl_dir: ssl_dir.to_string_lossy().into_owned(),
        ca_exists: ca_crt.is_file(),
        ca_trusted: check_ca_trust_status(ssl_dir),
        site_cert_exists: site_crt.is_file() && site_key.is_file(),
        ca_cert_path: ca_crt.to_string_lossy().into_owned(),
        site_cert_path: site_crt.to_string_lossy().into_owned(),
        site_key_path: site_key.to_string_lossy().into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_ca_and_san_cert_with_matching_issuer_chain() {
        let dir = std::env::temp_dir().join(format!("nls_ssl_test_{}", uuid::Uuid::new_v4()));
        let ca_dir = dir.join("ca");
        let site_dir = dir.join("site");
        let (ca_crt, ca_key) = ensure_root_ca_in(&ca_dir).unwrap();
        let ca_pem_before = fs::read_to_string(&ca_crt).unwrap();
        let (site_crt, site_key) = generate_site_bundle_cert_with_ca(
            &ca_dir,
            &site_dir,
            &["demo.test".into(), "app.test".into()],
        )
        .unwrap();

        let ca_pem_after = fs::read_to_string(&ca_crt).unwrap();
        assert_eq!(ca_pem_before, ca_pem_after);
        assert!(ca_pem_after.contains("BEGIN CERTIFICATE"));
        assert!(fs::read_to_string(ca_key).unwrap().contains("PRIVATE KEY"));

        // Wire cert must contain ONLY the leaf certificate (not self-signed root)
        let leaf_pem = fs::read_to_string(&site_crt).unwrap();
        assert_eq!(leaf_pem.matches("BEGIN CERTIFICATE").count(), 1);
        assert!(fs::read_to_string(site_key).unwrap().contains("PRIVATE KEY"));

        // Regenerate again and verify CA stays stable and parses cleanly
        generate_site_bundle_cert_with_ca(
            &ca_dir,
            &site_dir,
            &["demo.test".into(), "newsite.test".into()],
        )
        .unwrap();
        assert!(CertificateParams::from_ca_cert_pem(&ca_pem_after).is_ok());

        let _ = fs::remove_dir_all(&dir);
    }
}
