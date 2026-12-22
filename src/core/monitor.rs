use crate::config::Profile;
use crate::util::silent_cmd;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use sysinfo::{Disks, Pid, System};

static CACHED_LAN_IP: OnceLock<String> = OnceLock::new();
static CACHED_HOSTNAME: OnceLock<String> = OnceLock::new();
static CACHED_DISK: OnceLock<Mutex<Option<(Instant, String, f64, f64, String)>>> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivePort {
    pub protocol: String,
    pub local_address: String,
    pub port: u16,
    pub pid: u32,
    pub process_name: String,
    pub state: String,
    pub conflict_service: Option<String>,
    #[serde(default)]
    pub owner_service: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceMetric {
    pub id: String,
    pub pid: Option<u32>,
    pub cpu_percent: f32,
    pub memory_mb: f64,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_percent: f32,
    pub cpu_count: usize,
    pub memory_used_mb: f64,
    pub memory_total_mb: f64,
    pub memory_percent: f32,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub disk_label: String,
    pub lan_ip: String,
    pub hostname: String,
    pub service_metrics: Vec<ServiceMetric>,
    pub app_memory_mb: f64,
}

pub fn get_lan_ip() -> String {
    CACHED_LAN_IP
        .get_or_init(|| {
            local_ip_address::local_ip()
                .map(|ip| ip.to_string())
                .unwrap_or_else(|_| "127.0.0.1".into())
        })
        .clone()
}

/// Parses `netstat -ano -p tcp` output into listening TCP sockets.
pub fn parse_netstat_listening(raw: &str) -> Vec<(String, u16, u32, String)> {
    let mut out = Vec::new();
    let mut seen: HashSet<(u16, u32)> = HashSet::new();
    for line in raw.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 5 || !parts[0].eq_ignore_ascii_case("TCP") {
            continue;
        }
        let state = parts[3];
        if !state.eq_ignore_ascii_case("LISTENING") {
            continue;
        }
        let local = parts[1];
        let Some(colon) = local.rfind(':') else {
            continue;
        };
        let Ok(port) = local[colon + 1..].parse::<u16>() else {
            continue;
        };
        let Ok(pid) = parts[4].parse::<u32>() else {
            continue;
        };
        if seen.insert((port, pid)) {
            out.push((local.to_string(), port, pid, state.to_string()));
        }
    }
    out.sort_by_key(|x| x.1);
    out
}

/// Queries listening IPv4 & IPv6 TCP sockets directly from Windows `iphlpapi.dll`
/// (`GetExtendedTcpTable`, ~0.15ms, zero subprocess spawn). Falls back to `netstat` on error.
#[cfg(windows)]
fn get_listening_tcp_native() -> Option<Vec<(String, u16, u32, String)>> {
    const AF_INET: u32 = 2;
    const AF_INET6: u32 = 23;
    const TCP_TABLE_OWNER_PID_LISTENER: u32 = 3;
    const NO_ERROR: u32 = 0;
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibTcpRowOwnerPid {
        dw_state: u32,
        dw_local_addr: u32,
        dw_local_port: u32,
        dw_remote_addr: u32,
        dw_remote_port: u32,
        dw_owning_pid: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MibTcp6RowOwnerPid {
        uc_local_addr: [u8; 16],
        dw_local_scope_id: u32,
        dw_local_port: u32,
        uc_remote_addr: [u8; 16],
        dw_remote_scope_id: u32,
        dw_remote_port: u32,
        dw_state: u32,
        dw_owning_pid: u32,
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetExtendedTcpTable(
            p_tcp_table: *mut u8,
            pdw_size: *mut u32,
            b_order: i32,
            ul_af: u32,
            table_class: u32,
            reserved: u32,
        ) -> u32;
    }

    fn fetch_table(af: u32) -> Option<Vec<u8>> {
        let mut size: u32 = 0;
        let rc = unsafe {
            GetExtendedTcpTable(
                std::ptr::null_mut(),
                &mut size,
                0,
                af,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            )
        };
        if rc != ERROR_INSUFFICIENT_BUFFER && rc != NO_ERROR {
            return None;
        }
        if size < 4 {
            return Some(Vec::new());
        }
        let mut buf = vec![0u8; (size as usize) + 512];
        let mut cap = buf.len() as u32;
        let rc2 = unsafe {
            GetExtendedTcpTable(
                buf.as_mut_ptr(),
                &mut cap,
                0,
                af,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            )
        };
        if rc2 == NO_ERROR {
            buf.truncate(cap as usize);
            Some(buf)
        } else {
            None
        }
    }

    let mut out = Vec::new();
    let mut seen: HashSet<(u16, u32)> = HashSet::new();
    let mut any_ok = false;

    if let Some(buf) = fetch_table(AF_INET) {
        any_ok = true;
        if buf.len() >= 4 {
            let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
            let row_sz = std::mem::size_of::<MibTcpRowOwnerPid>();
            let max_rows = (buf.len() - 4) / row_sz;
            for i in 0..count.min(max_rows) {
                let row = unsafe {
                    std::ptr::read_unaligned(
                        buf.as_ptr().add(4 + i * row_sz) as *const MibTcpRowOwnerPid
                    )
                };
                let port = u16::from_be((row.dw_local_port & 0xFFFF) as u16);
                let pid = row.dw_owning_pid;
                if port > 0 && seen.insert((port, pid)) {
                    let ip = Ipv4Addr::from(row.dw_local_addr.to_ne_bytes());
                    out.push((format!("{ip}:{port}"), port, pid, "LISTENING".into()));
                }
            }
        }
    }

    if let Some(buf) = fetch_table(AF_INET6) {
        any_ok = true;
        if buf.len() >= 4 {
            let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
            let row_sz = std::mem::size_of::<MibTcp6RowOwnerPid>();
            let max_rows = (buf.len() - 4) / row_sz;
            for i in 0..count.min(max_rows) {
                let row = unsafe {
                    std::ptr::read_unaligned(
                        buf.as_ptr().add(4 + i * row_sz) as *const MibTcp6RowOwnerPid
                    )
                };
                let port = u16::from_be((row.dw_local_port & 0xFFFF) as u16);
                let pid = row.dw_owning_pid;
                if port > 0 && seen.insert((port, pid)) {
                    let ip = Ipv6Addr::from(row.uc_local_addr);
                    out.push((format!("[{ip}]:{port}"), port, pid, "LISTENING".into()));
                }
            }
        }
    }

    if !any_ok {
        return None;
    }
    out.sort_by_key(|x| x.1);
    Some(out)
}

fn get_listening_tcp_entries() -> Vec<(String, u16, u32, String)> {
    #[cfg(windows)]
    {
        if let Some(rows) = get_listening_tcp_native() {
            return rows;
        }
        if let Ok(out) = silent_cmd("netstat").args(["-ano", "-p", "tcp"]).output() {
            let text = String::from_utf8_lossy(&out.stdout);
            return parse_netstat_listening(&text);
        }
    }
    Vec::new()
}

pub fn get_listening_port_map() -> HashMap<u16, (u32, String)> {
    let mut map = HashMap::new();
    for (addr, port, pid, _) in get_listening_tcp_entries() {
        map.entry(port).or_insert((pid, addr));
    }
    map
}

/// Returns all distinct (port, pid) pairs listening on any of `ports` (catches multi-worker Nginx/Apache).
pub fn get_listening_pids_for_ports(ports: &[u16]) -> Vec<(u16, u32)> {
    let mut out = Vec::new();
    for (_, port, pid, _) in get_listening_tcp_entries() {
        if ports.contains(&port) && pid > 4 {
            out.push((port, pid));
        }
    }
    out
}

#[cfg(windows)]
pub fn resolve_process_exe_path(pid: u32) -> Option<String> {
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut std::ffi::c_void;
        fn QueryFullProcessImageNameW(
            h_process: *mut std::ffi::c_void,
            flags: u32,
            exe_name: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn CloseHandle(h: *mut std::ffi::c_void) -> i32;
    }
    if pid <= 4 {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 || len == 0 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

#[cfg(not(windows))]
pub fn resolve_process_exe_path(_pid: u32) -> Option<String> {
    None
}

#[cfg(windows)]
fn resolve_process_name_native(pid: u32) -> Option<String> {
    let full = resolve_process_exe_path(pid)?;
    std::path::Path::new(&full)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
}

pub fn process_name_for_pid(sys: &System, pid: u32) -> String {
    if let Some(name) = sys
        .process(Pid::from_u32(pid))
        .map(|p| p.name().to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
    {
        return name;
    }
    #[cfg(windows)]
    if let Some(name) = resolve_process_name_native(pid) {
        return name;
    }
    "Unknown".into()
}

pub fn get_active_ports(sys: &mut System, profile: &Profile) -> Vec<ActivePort> {
    let entries = get_listening_tcp_entries();
    let pids: Vec<Pid> = entries.iter().map(|(_, _, pid, _)| Pid::from_u32(*pid)).collect();
    if !pids.is_empty() {
        sys.refresh_processes_specifics(
            sysinfo::ProcessesToUpdate::Some(&pids),
            true,
            sysinfo::ProcessRefreshKind::nothing().with_exe(sysinfo::UpdateKind::OnlyIfNotSet),
        );
    }
    let mut configured: HashMap<u16, Vec<(String, String)>> = HashMap::new();
    for (svc_id, cfg) in &profile.services {
        configured
            .entry(cfg.port)
            .or_default()
            .push((svc_id.clone(), svc_id.clone()));
        if let Some(sp) = cfg.ssl_port {
            if cfg.ssl_enabled {
                configured
                    .entry(sp)
                    .or_default()
                    .push((svc_id.clone(), format!("{svc_id} (SSL)")));
            }
        }
        if let Some(up) = cfg.ui_port {
            configured
                .entry(up)
                .or_default()
                .push((svc_id.clone(), format!("{svc_id} (UI)")));
        }
    }

    let mut result = Vec::new();
    for (addr, port, pid, state) in entries {
        let pname = process_name_for_pid(sys, pid);
        let (owner_service, conflict_service) = if let Some(svcs) = configured.get(&port) {
            if let Some((_, label)) = svcs.iter().find(|(id, _)| {
                crate::services::external_process_matches_service(id, &pname)
            }) {
                (Some(label.clone()), None)
            } else {
                let label = svcs
                    .iter()
                    .find(|(id, _)| {
                        profile
                            .services
                            .get(id)
                            .map(|c| c.enabled)
                            .unwrap_or(false)
                    })
                    .or_else(|| svcs.first())
                    .map(|(_, l)| l.clone());
                (None, label)
            }
        } else {
            (None, None)
        };
        result.push(ActivePort {
            protocol: "TCP".into(),
            local_address: addr,
            port,
            pid,
            process_name: pname,
            state,
            conflict_service,
            owner_service,
        });
    }
    result
}

pub fn collect_system_metrics(
    sys: &mut System,
    profile: &Profile,
    tracked_pids: &[(String, Option<u32>, u64)],
) -> SystemMetrics {
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    let own_pid = std::process::id();
    let mut pids: Vec<Pid> = tracked_pids
        .iter()
        .filter_map(|(_, p, _)| p.map(Pid::from_u32))
        .collect();
    pids.push(Pid::from_u32(own_pid));
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::Some(&pids),
        true,
        sysinfo::ProcessRefreshKind::nothing()
            .with_memory()
            .with_cpu(),
    );

    let cpu_percent = sys.global_cpu_usage();
    let cpu_count = sys.cpus().len();
    let mem_used_mb = sys.used_memory() as f64 / (1024.0 * 1024.0);
    let mem_total_mb = sys.total_memory() as f64 / (1024.0 * 1024.0);
    let mem_percent = if mem_total_mb > 0.0 {
        ((mem_used_mb / mem_total_mb) * 100.0) as f32
    } else {
        0.0
    };

    // Match disk containing profile root_dir (cached for 15s to avoid per-tick volume enumeration)
    let root_upper = profile.root_dir.to_ascii_uppercase();
    let disk_cache = CACHED_DISK.get_or_init(|| Mutex::new(None));
    let (disk_used_gb, disk_total_gb, disk_label) = {
        let cached = disk_cache.lock().ok().and_then(|g| {
            g.as_ref().and_then(|(at, r, u, t, l)| {
                if at.elapsed() < Duration::from_secs(15) && *r == root_upper {
                    Some((*u, *t, l.clone()))
                } else {
                    None
                }
            })
        });
        if let Some(hit) = cached {
            hit
        } else {
            let disks = Disks::new_with_refreshed_list();
            let mut used = 0.0;
            let mut total_gb = 0.0;
            let mut label = "C:\\".to_string();
            for d in disks.list() {
                let mount = d.mount_point().to_string_lossy().to_ascii_uppercase();
                if root_upper.starts_with(&mount) || (total_gb == 0.0) {
                    let total = d.total_space() as f64 / 1_073_741_824.0;
                    let avail = d.available_space() as f64 / 1_073_741_824.0;
                    total_gb = total;
                    used = (total - avail).max(0.0);
                    label = d.mount_point().to_string_lossy().into_owned();
                    if root_upper.starts_with(&mount) {
                        break;
                    }
                }
            }
            if let Ok(mut g) = disk_cache.lock() {
                *g = Some((Instant::now(), root_upper, used, total_gb, label.clone()));
            }
            (used, total_gb, label)
        }
    };

    let app_memory_mb = sys
        .process(Pid::from_u32(own_pid))
        .map(|p| p.memory() as f64 / (1024.0 * 1024.0))
        .unwrap_or(0.0);

    let service_metrics = tracked_pids
        .iter()
        .map(|(id, pid_opt, uptime)| {
            if let Some(pid) = pid_opt {
                if let Some(proc_info) = sys.process(Pid::from_u32(*pid)) {
                    return ServiceMetric {
                        id: id.clone(),
                        pid: Some(*pid),
                        cpu_percent: proc_info.cpu_usage(),
                        memory_mb: proc_info.memory() as f64 / (1024.0 * 1024.0),
                        uptime_secs: *uptime,
                    };
                }
            }
            ServiceMetric {
                id: id.clone(),
                pid: *pid_opt,
                cpu_percent: 0.0,
                memory_mb: 0.0,
                uptime_secs: 0,
            }
        })
        .collect();

    SystemMetrics {
        cpu_percent,
        cpu_count,
        memory_used_mb: mem_used_mb,
        memory_total_mb: mem_total_mb,
        memory_percent: mem_percent,
        disk_used_gb,
        disk_total_gb,
        disk_label,
        lan_ip: get_lan_ip(),
        hostname: CACHED_HOSTNAME
            .get_or_init(|| System::host_name().unwrap_or_else(|| "localhost".into()))
            .clone(),
        service_metrics,
        app_memory_mb,
    }
}

pub fn kill_pid_safely(pid: u32) -> Result<String, String> {
    if pid <= 4 {
        return Err("Refusing to terminate system process (PID <= 4).".into());
    }
    if pid == std::process::id() {
        return Err("Refusing to terminate NeoLocalServer itself.".into());
    }
    #[cfg(windows)]
    {
        let out = silent_cmd("taskkill")
            .args(["/PID", &pid.to_string(), "/F", "/T"])
            .output()
            .map_err(|e| format!("Failed to invoke taskkill: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
        }
        Ok(format!("Terminated process PID {pid}."))
    }
    #[cfg(not(windows))]
    {
        Err("Process termination is only implemented on Windows.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_netstat_listening_lines() {
        let sample = "\
Active Connections

  Proto  Local Address          Foreign Address        State           PID
  TCP    0.0.0.0:80             0.0.0.0:0              LISTENING       4512
  TCP    127.0.0.1:3306         0.0.0.0:0              LISTENING       8820
  TCP    127.0.0.1:50000        127.0.0.1:3306         ESTABLISHED     1234
  TCP    [::]:443               [::]:0                 LISTENING       4512
";
        let rows = parse_netstat_listening(sample);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].1, 80);
        assert_eq!(rows[0].2, 4512);
        assert_eq!(rows[1].1, 443);
        assert_eq!(rows[2].1, 3306);
    }

    #[cfg(windows)]
    #[test]
    fn native_windows_tcp_listener_query_finds_bound_socket() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let t0 = Instant::now();
        let map = get_listening_port_map();
        let elapsed_ms = t0.elapsed().as_millis();
        let hit = map.get(&port).expect("native GetExtendedTcpTable must find bound listener");
        assert_eq!(hit.0, std::process::id());
        assert!(hit.1.ends_with(&format!(":{port}")));
        assert!(elapsed_ms < 250, "native TCP query took {elapsed_ms}ms");
        drop(listener);
    }

    #[cfg(windows)]
    #[test]
    fn active_ports_resolves_real_process_name() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut sys = System::new();
        let prof = Profile::default_standalone();
        let ports = get_active_ports(&mut sys, &prof);
        let hit = ports
            .iter()
            .find(|p| p.port == port && p.pid == std::process::id())
            .expect("must find bound test socket in get_active_ports");
        assert_ne!(hit.process_name, "Unknown");
        assert!(!hit.process_name.is_empty());
        drop(listener);
    }
}
