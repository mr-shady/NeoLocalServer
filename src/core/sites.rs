use crate::config::Profile;
use crate::discovery::discover_all;
use crate::services::find_mod_fcgid;
use crate::ssl::site_cert_paths;
use crate::util::{atomic_write, silent_cmd, to_unix_slashes, validate_safe_name};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteInfo {
    pub name: String,
    pub domain: String,
    pub path: String,
    pub doc_root: String,
    pub framework: String,
    pub git_branch: Option<String>,
    pub ssl_enabled: bool,
    pub php_version: Option<String>,
    pub url_http: String,
    pub url_https: String,
}

fn detect_framework(site_path: &Path) -> &'static str {
    if site_path.join("artisan").is_file() {
        "Laravel"
    } else if site_path.join("wp-config.php").is_file()
        || site_path.join("wp-includes").is_dir()
    {
        "WordPress"
    } else if site_path.join("bin").join("console").is_file() {
        "Symfony"
    } else if site_path.join("engine").join("engine.php").is_file() {
        "DLE"
    } else if site_path.join("package.json").is_file() {
        "Node / JS"
    } else if site_path.join("index.php").is_file() {
        "PHP"
    } else {
        "Static"
    }
}

fn detect_doc_root(site_path: &Path, framework: &str, override_rel: Option<&str>) -> PathBuf {
    if let Some(rel) = override_rel {
        let p = site_path.join(rel);
        if p.is_dir() {
            return p;
        }
    }
    if (framework == "Laravel" || framework == "Symfony") && site_path.join("public").is_dir() {
        return site_path.join("public");
    }
    site_path.to_path_buf()
}

/// Reads .git/HEAD directly without spawning git.exe.
fn read_git_branch(site_path: &Path) -> Option<String> {
    let head = fs::read_to_string(site_path.join(".git").join("HEAD")).ok()?;
    let trimmed = head.trim();
    if let Some(r) = trimmed.strip_prefix("ref: refs/heads/") {
        Some(r.to_string())
    } else if trimmed.len() >= 7 {
        Some(trimmed[..7].to_string())
    } else {
        None
    }
}

pub fn scan_sites(profile: &Profile) -> Vec<SiteInfo> {
    let root = Path::new(&profile.document_root);
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let ap_port = profile.services.get("apache").map(|s| s.port).unwrap_or(80);
    let ap_ssl = profile
        .services
        .get("apache")
        .and_then(|s| s.ssl_port)
        .unwrap_or(443);

    let mut sites: Vec<SiteInfo> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_dir() {
                return None;
            }
            let name = p.file_name()?.to_str()?.to_string();
            if name.starts_with('.') {
                return None;
            }
            let framework = detect_framework(&p).to_string();
            let ov = profile.site_overrides.get(&name);
            let doc_root = detect_doc_root(
                &p,
                &framework,
                ov.and_then(|o| o.doc_root_override.as_deref()),
            );
            let domain = profile.domain_for_site(&name);
            let ssl_enabled = ov.map(|o| o.ssl_enabled).unwrap_or(true);
            let port_suffix = if ap_port == 80 {
                String::new()
            } else {
                format!(":{ap_port}")
            };
            let ssl_suffix = if ap_ssl == 443 {
                String::new()
            } else {
                format!(":{ap_ssl}")
            };
            Some(SiteInfo {
                url_http: format!("http://{domain}{port_suffix}"),
                url_https: format!("https://{domain}{ssl_suffix}"),
                domain,
                git_branch: read_git_branch(&p),
                framework,
                doc_root: doc_root.to_string_lossy().into_owned(),
                path: p.to_string_lossy().into_owned(),
                name,
                ssl_enabled,
                php_version: ov.and_then(|o| o.php_version.clone()),
            })
        })
        .collect();

    sites.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    sites
}

/// Regenerates auto.<site>.conf Apache & Nginx vhost files inside profile.resolved_etc_dir().
pub fn regenerate_vhosts(profile: &Profile, sites: &[SiteInfo]) -> Result<usize, String> {
    let etc_base = profile.resolved_etc_dir();
    let apache_vhosts = etc_base.join("apache2").join("sites-enabled");
    let nginx_vhosts = etc_base.join("nginx").join("sites-enabled");
    fs::create_dir_all(&apache_vhosts).ok();
    fs::create_dir_all(&nginx_vhosts).ok();

    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    let ssl_dir = profile.resolved_ssl_dir();
    let (site_crt, site_key) = site_cert_paths(&ssl_dir);
    let has_cert = site_crt.is_file() && site_key.is_file();

    let ap_port = profile.services.get("apache").map(|s| s.port).unwrap_or(80);
    let ap_ssl = profile
        .services
        .get("apache")
        .and_then(|s| s.ssl_port)
        .unwrap_or(443);
    let ng_port = profile.services.get("nginx").map(|s| s.port).unwrap_or(8080);
    let ng_ssl = profile
        .services
        .get("nginx")
        .and_then(|s| s.ssl_port)
        .unwrap_or(8443);

    // Clean old auto.*.conf files in managed etc dir
    for dir in [&apache_vhosts, &nginx_vhosts] {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with("auto.") && n.ends_with(".conf") {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
    }

    // Archive stale migrated Laragon 00-default.conf so it cannot hijack *:80/*:443 with laragon.crt
    let stale_default = apache_vhosts.join("00-default.conf");
    if stale_default.is_file() {
        if let Ok(content) = fs::read_to_string(&stale_default) {
            if content.contains("<VirtualHost _default_:") && content.contains("laragon.crt") {
                let _ = fs::rename(&stale_default, apache_vhosts.join("00-default.conf.laragon.bak"));
            }
        }
    }

    let autoindex_script = crate::config::ensure_autoindex_script().ok();
    let nginx_index_line = if autoindex_script.is_some() {
        "index index.php index.html index.htm /__neo_dir__/index.php;"
    } else {
        "index index.php index.html index.htm;"
    };
    let nginx_autoindex_loc = autoindex_script
        .as_ref()
        .map(|s| {
            format!(
                "    location = /__neo_dir__/index.php {{\n\
                    internal;\n\
                    fastcgi_pass php_upstream;\n\
                    fastcgi_param SCRIPT_FILENAME \"{sp}\";\n\
                    fastcgi_param DOCUMENT_ROOT $document_root;\n\
                    fastcgi_param REQUEST_URI $request_uri;\n\
                    fastcgi_param QUERY_STRING $query_string;\n\
                    fastcgi_param REQUEST_METHOD $request_method;\n\
                    fastcgi_param HTTPS $https if_not_empty;\n\
                    fastcgi_param SERVER_PROTOCOL $server_protocol;\n\
                    fastcgi_param REMOTE_ADDR $remote_addr;\n\
                    fastcgi_param SERVER_ADDR $server_addr;\n\
                    fastcgi_param SERVER_PORT $server_port;\n\
                    fastcgi_param SERVER_NAME $server_name;\n\
                }}\n",
                sp = to_unix_slashes(s)
            )
        })
        .unwrap_or_default();

    let apache_dir_opt = disc.apache.first().map(|a| PathBuf::from(&a.path));

    for site in sites {
        let doc_unix = to_unix_slashes(Path::new(&site.doc_root));
        let mut php_override_block = String::new();
        if let Some(ref pv) = site.php_version {
            if let Some(php_rt) = disc.php.iter().find(|p| p.folder_name == *pv) {
                let cgi = Path::new(&php_rt.path).join("php-cgi.exe");
                let has_fcgid = apache_dir_opt
                    .as_ref()
                    .and_then(|ad| find_mod_fcgid(profile, ad))
                    .is_some();
                if cgi.is_file() && has_fcgid {
                    php_override_block = format!(
                        "    <IfModule fcgid_module>\n\
                             FcgidInitialEnv PHPRC \"{p}\"\n\
                             <Files ~ \"\\.php$\">\n\
                                 AddHandler fcgid-script .php\n\
                                 Options +ExecCGI\n\
                                 FcgidWrapper \"{c}\" .php\n\
                             </Files>\n\
                         </IfModule>\n",
                        p = to_unix_slashes(Path::new(&php_rt.path)),
                        c = to_unix_slashes(&cgi)
                    );
                }
            }
        }

        let mut ap_conf = format!(
            "define ROOT \"{doc_unix}\"\n\
            define SITE \"{domain}\"\n\n\
            <VirtualHost *:{ap_port}>\n\
                DocumentRoot \"${{ROOT}}\"\n\
                ServerName ${{SITE}}\n\
                ServerAlias *.${{SITE}}\n\
                <Directory \"${{ROOT}}\">\n\
                    AllowOverride All\n\
                    Require all granted\n\
                </Directory>\n\
            {php_override_block}</VirtualHost>\n",
            domain = site.domain
        );
        if site.ssl_enabled && has_cert {
            ap_conf.push_str(&format!(
                "\n<VirtualHost *:{ap_ssl}>\n\
                    DocumentRoot \"${{ROOT}}\"\n\
                    ServerName ${{SITE}}\n\
                    ServerAlias *.${{SITE}}\n\
                    <Directory \"${{ROOT}}\">\n\
                        AllowOverride All\n\
                        Require all granted\n\
                    </Directory>\n\
                    SSLEngine on\n\
                    SSLCertificateFile \"{crt}\"\n\
                    SSLCertificateKeyFile \"{key}\"\n\
                {php_override_block}</VirtualHost>\n",
                crt = to_unix_slashes(&site_crt),
                key = to_unix_slashes(&site_key)
            ));
        }
        atomic_write(
            &apache_vhosts.join(format!("auto.{}.conf", site.domain)),
            ap_conf.as_bytes(),
        )?;

        let ng_ssl_line = if site.ssl_enabled && has_cert {
            format!(
                "    listen {ng_ssl} ssl;\n    ssl_certificate \"{crt}\";\n    ssl_certificate_key \"{key}\";\n",
                crt = to_unix_slashes(&site_crt),
                key = to_unix_slashes(&site_key)
            )
        } else {
            String::new()
        };
        let ng_conf = format!(
            "server {{\n\
                listen {ng_port};\n\
            {ng_ssl_line}\
                server_name {domain} *.{domain};\n\
                root \"{doc_unix}\";\n\
                {nginx_index_line}\n\
            {nginx_autoindex_loc}\
                location / {{ try_files $uri $uri/ /index.php?$query_string; }}\n\
                location ~ \\.php$ {{\n\
                    fastcgi_pass php_upstream;\n\
                    fastcgi_index index.php;\n\
                    fastcgi_param SCRIPT_FILENAME $document_root$fastcgi_script_name;\n\
                    fastcgi_param HTTPS $https if_not_empty;\n\
                    fastcgi_param QUERY_STRING $query_string;\n\
                    fastcgi_param REQUEST_METHOD $request_method;\n\
                    fastcgi_param CONTENT_TYPE $content_type;\n\
                    fastcgi_param CONTENT_LENGTH $content_length;\n\
                    fastcgi_param REQUEST_URI $request_uri;\n\
                    fastcgi_param DOCUMENT_URI $document_uri;\n\
                    fastcgi_param DOCUMENT_ROOT $document_root;\n\
                    fastcgi_param SERVER_PROTOCOL $server_protocol;\n\
                    fastcgi_param REMOTE_ADDR $remote_addr;\n\
                    fastcgi_param REMOTE_PORT $remote_port;\n\
                    fastcgi_param SERVER_ADDR $server_addr;\n\
                    fastcgi_param SERVER_PORT $server_port;\n\
                    fastcgi_param SERVER_NAME $server_name;\n\
                }}\n\
            }}\n",
            domain = site.domain
        );
        atomic_write(
            &nginx_vhosts.join(format!("auto.{}.conf", site.domain)),
            ng_conf.as_bytes(),
        )?;
    }

    Ok(sites.len())
}

pub fn create_quick_app(
    profile: &Profile,
    name: &str,
    template: &str,
) -> Result<SiteInfo, String> {
    validate_safe_name(name)?;
    let site_dir = PathBuf::from(&profile.document_root).join(name);
    if site_dir.exists() {
        return Err(format!("Site folder '{name}' already exists."));
    }
    fs::create_dir_all(&site_dir)
        .map_err(|e| format!("Failed to create site directory: {e}"))?;

    match template {
        "blank_php" | "php" => {
            let domain = profile.domain_for_site(name);
            let php = format!(
                "<?php\n\
                declare(strict_types=1);\n\
                ?><!doctype html>\n\
                <html lang=\"en\"><head><meta charset=\"utf-8\"><title>{domain}</title>\n\
                <style>body{{font-family:system-ui;background:#09090b;color:#fafafa;display:grid;place-items:center;min-height:100vh;margin:0}}.card{{background:#111113;border:1px solid #27272a;border-radius:12px;padding:32px;max-width:480px}}code{{color:#3b82f6}}</style>\n\
                </head><body><div class=\"card\"><h1>{domain}</h1><p>Running on <strong>NeoLocalServer</strong> with PHP <code><?= PHP_VERSION ?></code>.</p></div></body></html>\n"
            );
            fs::write(site_dir.join("index.php"), php)
                .map_err(|e| format!("Failed to write index.php: {e}"))?;
        }
        "static" | "html" => {
            let domain = profile.domain_for_site(name);
            let html = format!(
                "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{domain}</title></head>\n<body><h1>{domain}</h1><p>Static site served by NeoLocalServer.</p></body></html>\n"
            );
            fs::write(site_dir.join("index.html"), html)
                .map_err(|e| format!("Failed to write index.html: {e}"))?;
        }
        "laravel" => {
            let composer = PathBuf::from(&profile.root_dir).join("bin/composer/composer.bat");
            let env_path = crate::config::build_effective_path(profile);
            if !composer.is_file() {
                return Err("Composer not found in bin/composer. Install Composer or choose Blank PHP.".into());
            }
            let out = silent_cmd(&composer)
                .args(["create-project", "laravel/laravel", name])
                .env("PATH", env_path)
                .current_dir(&profile.document_root)
                .output()
                .map_err(|e| format!("Failed to run composer: {e}"))?;
            if !out.status.success() {
                return Err(format!(
                    "Laravel scaffold failed: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ));
            }
        }
        _ => return Err(format!("Unknown quick app template: {template}")),
    }

    let sites = scan_sites(profile);
    let domains: Vec<String> = sites.iter().map(|s| s.domain.clone()).collect();
    let _ = crate::ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
    let _ = regenerate_vhosts(profile, &sites);

    sites
        .into_iter()
        .find(|s| s.name == name)
        .ok_or_else(|| "Created site could not be read back.".into())
}

pub fn delete_site(profile: &Profile, name: &str) -> Result<String, String> {
    validate_safe_name(name)?;
    let root = PathBuf::from(&profile.document_root);
    let target = root.join(name);
    if !target.exists() {
        return Err(format!("Site '{name}' does not exist."));
    }
    // Verify canonical path is strictly inside document_root
    let canon_root = root
        .canonicalize()
        .map_err(|e| format!("Invalid document root: {e}"))?;
    let canon_target = target
        .canonicalize()
        .map_err(|e| format!("Invalid site path: {e}"))?;
    if !canon_target.starts_with(&canon_root) || canon_target == canon_root {
        return Err("Refusing to delete path outside document root.".into());
    }
    fs::remove_dir_all(&canon_target)
        .map_err(|e| format!("Failed to delete site folder: {e}"))?;
    let sites = scan_sites(profile);
    let _ = regenerate_vhosts(profile, &sites);
    Ok(format!("Deleted site '{name}'."))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApacheConfigFile {
    pub name: String,
    pub path: String,
    pub kind: String, // "main" | "vhost"
    pub is_auto: bool,
    pub size_bytes: u64,
    pub editable: bool,
}

/// Lists httpd.conf and sites-enabled/*.conf for Laragon-style Apache inspection & editing.
pub fn list_apache_configs(profile: &Profile) -> Vec<ApacheConfigFile> {
    let managed = profile.resolved_etc_dir().join("apache2");
    let mut files = Vec::new();
    let httpd = managed.join("httpd.conf");
    if httpd.is_file() {
        files.push(ApacheConfigFile {
            name: "httpd.conf".into(),
            path: httpd.to_string_lossy().into_owned(),
            kind: "main".into(),
            is_auto: true,
            size_bytes: fs::metadata(&httpd).map(|m| m.len()).unwrap_or(0),
            editable: true,
        });
    }
    let sites_dir = managed.join("sites-enabled");
    let mut vhosts: Vec<ApacheConfigFile> = Vec::new();
    if let Ok(rd) = fs::read_dir(&sites_dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() && p.extension().and_then(|x| x.to_str()) == Some("conf") {
                let name = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string();
                vhosts.push(ApacheConfigFile {
                    is_auto: name.starts_with("auto."),
                    name,
                    path: p.to_string_lossy().into_owned(),
                    kind: "vhost".into(),
                    size_bytes: fs::metadata(&p).map(|m| m.len()).unwrap_or(0),
                    editable: true,
                });
            }
        }
    }
    // If linked to Laragon and managed sites-enabled is empty, show Laragon's vhosts read-only
    if vhosts.is_empty() && profile.linked_from.is_some() {
        let lar_dir = PathBuf::from(&profile.root_dir).join("etc/apache2/sites-enabled");
        if let Ok(rd) = fs::read_dir(&lar_dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file() && p.extension().and_then(|x| x.to_str()) == Some("conf") {
                    let name = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();
                    vhosts.push(ApacheConfigFile {
                        is_auto: name.starts_with("auto."),
                        name,
                        path: p.to_string_lossy().into_owned(),
                        kind: "vhost".into(),
                        size_bytes: fs::metadata(&p).map(|m| m.len()).unwrap_or(0),
                        editable: false,
                    });
                }
            }
        }
    }
    vhosts.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    files.extend(vhosts);
    files
}

/// Saves an Apache config file inside managed etc/apache2/, creating a .bak backup and testing syntax with httpd -t.
pub fn save_apache_config_file(
    profile: &Profile,
    path_str: &str,
    content: &str,
) -> Result<String, String> {
    let managed = profile.resolved_etc_dir().join("apache2");
    fs::create_dir_all(managed.join("sites-enabled")).ok();
    let target = PathBuf::from(path_str);
    let canon_root = managed
        .canonicalize()
        .map_err(|e| format!("Invalid Apache etc dir: {e}"))?;
    let canon_target = target
        .canonicalize()
        .map_err(|e| format!("Config file not found: {e}"))?;
    if !canon_target.starts_with(&canon_root) {
        return Err("Refusing to modify config outside NeoLocalServer managed etc/apache2.".into());
    }
    let bak = canon_target.with_extension("conf.bak");
    if !bak.exists() {
        let _ = fs::copy(&canon_target, &bak);
    }
    atomic_write(&canon_target, content.as_bytes())?;

    let disc = discover_all(Path::new(&profile.root_dir), &profile.active_versions);
    if let Some(ap) = crate::services::find_active_runtime(&disc.apache, &profile.active_versions.apache) {
        let httpd_conf = managed.join("httpd.conf");
        if httpd_conf.is_file() {
            match crate::services::test_apache_config(&ap.executable, &httpd_conf) {
                Ok(msg) => return Ok(format!("Saved & validated: {msg}")),
                Err(err) => return Err(format!("Saved, but httpd -t reported an issue:\n{err}")),
            }
        }
    }
    Ok("Saved Apache config file.".into())
}

pub fn reset_all_auto_vhosts(profile: &Profile) -> Result<usize, String> {
    let sites = scan_sites(profile);
    let domains: Vec<String> = sites.iter().map(|s| s.domain.clone()).collect();
    let _ = crate::ssl::generate_site_bundle_cert(&profile.resolved_ssl_dir(), &domains);
    regenerate_vhosts(profile, &sites)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_frameworks_and_git_branch() {
        let dir = std::env::temp_dir().join(format!("nls_sites_test_{}", uuid::Uuid::new_v4()));
        let lara = dir.join("my-laravel");
        fs::create_dir_all(lara.join("public")).unwrap();
        fs::create_dir_all(lara.join(".git")).unwrap();
        fs::write(lara.join("artisan"), "<?php").unwrap();
        fs::write(lara.join(".git/HEAD"), "ref: refs/heads/feature/auth\n").unwrap();

        let wp = dir.join("my-wp");
        fs::create_dir_all(wp.join("wp-includes")).unwrap();

        let mut p = Profile::default_standalone();
        p.document_root = dir.to_string_lossy().into_owned();
        let sites = scan_sites(&p);
        assert_eq!(sites.len(), 2);
        let l = sites.iter().find(|s| s.name == "my-laravel").unwrap();
        assert_eq!(l.framework, "Laravel");
        assert!(l.doc_root.ends_with("public"));
        assert_eq!(l.git_branch.as_deref(), Some("feature/auth"));
        assert_eq!(l.domain, "my-laravel.test");

        let w = sites.iter().find(|s| s.name == "my-wp").unwrap();
        assert_eq!(w.framework, "WordPress");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn archives_stale_laragon_default_vhost() {
        let dir = std::env::temp_dir().join(format!("nls_vhost_heal_{}", uuid::Uuid::new_v4()));
        let etc_dir = dir.join("etc");
        let ap_vhosts = etc_dir.join("apache2").join("sites-enabled");
        fs::create_dir_all(&ap_vhosts).unwrap();
        let stale = ap_vhosts.join("00-default.conf");
        fs::write(
            &stale,
            "<VirtualHost _default_:443>\nSSLCertificateFile C:/laragon/etc/ssl/laragon.crt\n</VirtualHost>",
        )
        .unwrap();

        let mut p = Profile::default_standalone();
        p.root_dir = dir.to_string_lossy().into_owned();
        p.document_root = dir.join("www").to_string_lossy().into_owned();
        p.etc_dir = Some(etc_dir.to_string_lossy().into_owned());

        let _ = regenerate_vhosts(&p, &[]).unwrap();
        assert!(!stale.exists(), "stale 00-default.conf should be renamed");
        assert!(ap_vhosts.join("00-default.conf.laragon.bak").is_file());
        let _ = fs::remove_dir_all(&dir);
    }
}
