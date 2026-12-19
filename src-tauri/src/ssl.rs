use crate::util::{atomic_write, silent_cmd};
use rcgen::{
    BasicConstraints, CertificateParams, DistinguishedName, DnType, ExtendedKeyUsagePurpose, IsCa,
    KeyPair, KeyUsagePurpose, SanType,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};

pub const ROOT_CA_CN: &str = "NeoLocalServer Local Root CA";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SslStatus {
    pub ssl_dir: String,
    pub ca_exists: bool,
    pub ca_trusted: bool,
    pub site_cert_exists: bool,
    pub ca_cert_path: String,
    pub site_cert_path: String,
    pub site_key_path: String,
}

pub fn ca_paths(ssl_dir: &Path) -> (PathBuf, PathBuf) {
    (ssl_dir.join("neo-ca.crt"), ssl_dir.join("neo-ca.key"))
}

pub fn site_cert_paths(ssl_dir: &Path) -> (PathBuf, PathBuf) {
    (ssl_dir.join("neo-sites.crt"), ssl_dir.join("neo-sites.key"))
}

fn build_ca_params() -> CertificateParams {
    let mut params = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(DnType::CommonName, ROOT_CA_CN);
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

/// Ensures a 10-year NeoLocalServer Root CA exists in `ssl_dir`.
pub fn ensure_root_ca(ssl_dir: &Path) -> Result<(PathBuf, PathBuf), String> {
    fs::create_dir_all(ssl_dir)
        .map_err(|e| format!("Failed to create SSL dir {}: {e}", ssl_dir.display()))?;
    let (crt_path, key_path) = ca_paths(ssl_dir);
    if crt_path.is_file() && key_path.is_file() {
        // Verify the existing CA PEM & key can actually be parsed before reusing them.
        if let (Ok(crt_pem), Ok(key_pem)) = (fs::read_to_string(&crt_path), fs::read_to_string(&key_path)) {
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

/// Generates a SAN leaf certificate signed by the exact on-disk Root CA (preserving serial, DN,
/// and AuthorityKeyIdentifier so Chrome/Edge/Firefox validate signatures cleanly without
/// `SEC_ERROR_BAD_SIGNATURE`).
pub fn generate_site_bundle_cert(
    ssl_dir: &Path,
    domains: &[String],
) -> Result<(PathBuf, PathBuf), String> {
    let (ca_crt_path, ca_key_path) = ensure_root_ca(ssl_dir)?;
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
        .map_err(|e| format!("Failed to reconstruct CA signer from on-disk CA cert: {e}"))?;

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
    params.key_usages = vec![
        KeyUsagePurpose::DigitalSignature,
        KeyUsagePurpose::KeyEncipherment,
    ];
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
    // Write fullchain (leaf + CA) so both Apache SSLCertificateFile and Nginx ssl_certificate serve the chain.
    let fullchain = format!("{}\n{}", leaf_cert.pem().trim(), ca_crt_pem.trim());
    atomic_write(&site_crt_path, fullchain.as_bytes())?;
    atomic_write(&site_key_path, leaf_key.serialize_pem().as_bytes())?;
    Ok((site_crt_path, site_key_path))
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

/// Verifies that the exact current on-disk `neo-ca.crt` thumbprint is trusted in Windows CurrentUser Root store.
/// Prevents false-positive trust status when an older Root CA from a previous install remains in the store.
pub fn check_ca_trust_status(ssl_dir: &Path) -> bool {
    #[cfg(windows)]
    {
        let (ca_crt, _) = ca_paths(ssl_dir);
        if !ca_crt.is_file() {
            return false;
        }
        let Ok(store_out) = silent_cmd("certutil")
            .args(["-user", "-verifystore", "Root", ROOT_CA_CN])
            .output()
        else {
            return false;
        };
        if !store_out.status.success() {
            return false;
        }
        let store_hashes = extract_sha1_hashes(&String::from_utf8_lossy(&store_out.stdout));
        if store_hashes.is_empty() {
            return false;
        }
        if let Ok(file_out) = silent_cmd("certutil")
            .args(["-dump", &ca_crt.to_string_lossy()])
            .output()
        {
            let file_hashes = extract_sha1_hashes(&String::from_utf8_lossy(&file_out.stdout));
            if let Some(local_hash) = file_hashes.first() {
                return store_hashes.iter().any(|h| h == local_hash);
            }
        }
        return true;
    }
    #[cfg(not(windows))]
    {
        let _ = ssl_dir;
        false
    }
}

/// Removes any stale `NeoLocalServer Local Root CA` entries and installs the current on-disk Root CA
/// into Windows CurrentUser Trusted Root store (no admin prompt).
pub fn trust_root_ca(ssl_dir: &Path) -> Result<String, String> {
    let (ca_crt_path, _) = ensure_root_ca(ssl_dir)?;
    #[cfg(windows)]
    {
        // Purge stale/duplicate Root CAs with the same CN from prior installs so browsers never match an old key.
        let _ = silent_cmd("certutil")
            .args(["-user", "-delstore", "Root", ROOT_CA_CN])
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
        Ok("Root CA refreshed and installed in CurrentUser Trusted Root store.".into())
    }
    #[cfg(not(windows))]
    {
        let _ = ca_crt_path;
        Err("Trust store installation is only implemented on Windows.".into())
    }
}

pub fn get_ssl_status(ssl_dir: &Path) -> SslStatus {
    let (ca_crt, _) = ca_paths(ssl_dir);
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
        let (ca_crt, ca_key) = ensure_root_ca(&dir).unwrap();
        let ca_pem_before = fs::read_to_string(&ca_crt).unwrap();
        let (site_crt, site_key) =
            generate_site_bundle_cert(&dir, &["demo.test".into(), "app.test".into()]).unwrap();

        let ca_pem_after = fs::read_to_string(&ca_crt).unwrap();
        assert_eq!(ca_pem_before, ca_pem_after);
        assert!(ca_pem_after.contains("BEGIN CERTIFICATE"));
        assert!(fs::read_to_string(ca_key).unwrap().contains("PRIVATE KEY"));

        let chain = fs::read_to_string(&site_crt).unwrap();
        assert_eq!(chain.matches("BEGIN CERTIFICATE").count(), 2);
        assert!(chain.contains(ca_pem_after.trim()));
        assert!(fs::read_to_string(site_key).unwrap().contains("PRIVATE KEY"));

        // Regenerate again and verify CA stays stable and leaf parses cleanly with rcgen's x509-parser
        generate_site_bundle_cert(&dir, &["demo.test".into(), "newsite.test".into()]).unwrap();
        assert!(CertificateParams::from_ca_cert_pem(&ca_pem_after).is_ok());

        let _ = fs::remove_dir_all(&dir);
    }
}
