use crate::config::Profile;
use crate::util::silent_cmd;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use sysinfo::{Disks, Pid, System};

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
    local_ip_address::local_ip()
        .map(|ip| ip.to_string())
        .unwrap_or_else(|_| "127.0.0.1".into())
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

pub fn get_listening_port_map() -> HashMap<u16, (u32, String)> {
    let mut map = HashMap::new();
    #[cfg(windows)]
    {
        if let Ok(out) = silent_cmd("netstat").args(["-ano", "-p", "tcp"]).output() {
            let text = String::from_utf8_lossy(&out.stdout);
            for (addr, port, pid, _) in parse_netstat_listening(&text) {
                map.entry(port).or_insert((pid, addr));
            }
        }
    }
    map
}

/// Returns all distinct (port, pid) pairs listening on any of `ports` (catches multi-worker Nginx/Apache).
pub fn get_listening_pids_for_ports(ports: &[u16]) -> Vec<(u16, u32)> {
    let mut out = Vec::new();
    #[cfg(windows)]
    {
        if let Ok(out_cmd) = silent_cmd("netstat").args(["-ano", "-p", "tcp"]).output() {
            let text = String::from_utf8_lossy(&out_cmd.stdout);
            for (_, port, pid, _) in parse_netstat_listening(&text) {
                if ports.contains(&port) && pid > 4 {
                    out.push((port, pid));
                }
            }
        }
    }
    out
}

pub fn get_active_ports(sys: &mut System, profile: &Profile) -> Vec<ActivePort> {
    sys.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing(),
    );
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
    #[cfg(windows)]
    {
        if let Ok(out) = silent_cmd("netstat").args(["-ano", "-p", "tcp"]).output() {
            let text = String::from_utf8_lossy(&out.stdout);
            for (addr, port, pid, state) in parse_netstat_listening(&text) {
                let pname = sys
                    .process(Pid::from_u32(pid))
                    .map(|p| p.name().to_string_lossy().into_owned())
                    .unwrap_or_else(|| "Unknown".into());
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
        }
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

    // Match disk containing profile root_dir
    let root_upper = profile.root_dir.to_ascii_uppercase();
    let disks = Disks::new_with_refreshed_list();
    let mut disk_used_gb = 0.0;
    let mut disk_total_gb = 0.0;
    let mut disk_label = "C:\\".to_string();
    for d in disks.list() {
        let mount = d.mount_point().to_string_lossy().to_ascii_uppercase();
        if root_upper.starts_with(&mount) || (disk_total_gb == 0.0) {
            let total = d.total_space() as f64 / 1_073_741_824.0;
            let avail = d.available_space() as f64 / 1_073_741_824.0;
            disk_total_gb = total;
            disk_used_gb = (total - avail).max(0.0);
            disk_label = d.mount_point().to_string_lossy().into_owned();
            if root_upper.starts_with(&mount) {
                break;
            }
        }
    }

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
        hostname: System::host_name().unwrap_or_else(|| "localhost".into()),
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
}
