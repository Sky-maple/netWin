use std::net::IpAddr;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IpconfigMode {
    Summary,
    All,
    DisplayDns,
    FlushDns,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArpMode {
    ListAll,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteMode {
    PrintAll,
    PrintIpv4,
    PrintIpv6,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetstatProto {
    All,
    Tcp,
    Udp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum DnsRecordType {
    A,
    Aaaa,
    Cname,
    Mx,
    Ns,
    Txt,
    Ptr,
    Soa,
    Any,
}

impl DnsRecordType {
    pub fn as_str(&self) -> &'static str {
        match self {
            DnsRecordType::A => "A",
            DnsRecordType::Aaaa => "AAAA",
            DnsRecordType::Cname => "CNAME",
            DnsRecordType::Mx => "MX",
            DnsRecordType::Ns => "NS",
            DnsRecordType::Txt => "TXT",
            DnsRecordType::Ptr => "PTR",
            DnsRecordType::Soa => "SOA",
            DnsRecordType::Any => "ANY",
        }
    }
}

/// 白名单诊断请求模型（严格禁止前端直接传入任意 Shell 命令字符串）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case")]
pub enum DiagnosticRequest {
    Ping {
        target: String,
        #[serde(default = "default_ping_count")]
        count: u8,
        #[serde(default = "default_ping_timeout")]
        timeout_ms: u32,
        #[serde(default)]
        ipv4_only: bool,
        #[serde(default)]
        ipv6_only: bool,
        packet_size: Option<u16>,
    },
    Tracert {
        target: String,
        #[serde(default = "default_max_hops")]
        max_hops: u8,
        #[serde(default = "default_true")]
        resolve_names: bool,
        #[serde(default = "default_tracert_timeout")]
        timeout_ms: u32,
    },
    Pathping {
        target: String,
        #[serde(default = "default_max_hops")]
        max_hops: u8,
        #[serde(default)]
        resolve_names: bool,
        #[serde(default = "default_pathping_queries")]
        queries: u8,
    },
    Nslookup {
        domain: String,
        dns_server: Option<String>,
        #[serde(default = "default_dns_type")]
        record_type: DnsRecordType,
    },
    Ipconfig {
        #[serde(default = "default_ipconfig_mode")]
        mode: IpconfigMode,
        #[serde(default)]
        confirmed: bool,
    },
    Arp {
        #[serde(default = "default_arp_mode")]
        mode: ArpMode,
    },
    Route {
        #[serde(default = "default_route_mode")]
        mode: RouteMode,
    },
    Netstat {
        #[serde(default = "default_netstat_proto")]
        proto: NetstatProto,
        #[serde(default = "default_true")]
        show_pid: bool,
        #[serde(default = "default_true")]
        numeric: bool,
    },
    TestNetConnection {
        target: String,
        port: Option<u16>,
        #[serde(default)]
        diagnose_routing: bool,
    },
    GetNetTcpConnection {
        state_filter: Option<String>,
        local_port: Option<u16>,
    },
    GetNetIpConfiguration,
}

fn default_ping_count() -> u8 {
    4
}
fn default_ping_timeout() -> u32 {
    2000
}
fn default_max_hops() -> u8 {
    30
}
fn default_tracert_timeout() -> u32 {
    3000
}
fn default_pathping_queries() -> u8 {
    20
}
fn default_true() -> bool {
    true
}
fn default_dns_type() -> DnsRecordType {
    DnsRecordType::A
}
fn default_ipconfig_mode() -> IpconfigMode {
    IpconfigMode::All
}
fn default_arp_mode() -> ArpMode {
    ArpMode::ListAll
}
fn default_route_mode() -> RouteMode {
    RouteMode::PrintAll
}
fn default_netstat_proto() -> NetstatProto {
    NetstatProto::All
}

#[derive(Debug, Clone)]
pub struct ValidatedCommand {
    pub tool_id: &'static str,
    pub program: &'static str,
    pub args: Vec<String>,
    pub display_command: String,
    pub target_summary: String,
    pub timeout_secs: u64,
    pub max_stdout_bytes: usize,
    pub max_stderr_bytes: usize,
    pub is_powershell: bool,
}

/// 严格校验主机名或 IP 地址，彻底阻断 Shell 元字符、空白、引号及路径穿越字符
pub fn validate_host_or_ip(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("目标主机或 IP 不能为空".into()));
    }
    if trimmed.len() > 253 {
        return Err(AppError::Validation("目标主机名长度不能超过 253 个字符".into()));
    }

    // 显式禁止任何非标准主机字符
    const FORBIDDEN: &[char] = &[
        ' ', '\t', '\r', '\n', ';', '&', '|', '>', '<', '`', '$', '(', ')', '{', '}', '[', ']',
        '"', '\'', '\\', '/', '*', '?', '!', '=', '~', '^', '%', '#', '@',
    ];
    if trimmed.chars().any(|c| c.is_control() || FORBIDDEN.contains(&c)) {
        return Err(AppError::Validation(
            "目标参数包含非法字符，已拒绝执行以防止命令注入".into(),
        ));
    }

    // 尝试按 IPv4 / IPv6 解析
    if IpAddr::from_str(trimmed).is_ok() {
        return Ok(trimmed.to_string());
    }

    // 校验 RFC-1123 主机名（允许下划线以兼容内网主机名，但不允许以 '-' 开头避免被 CLI 当作选项）
    if trimmed.starts_with('-') || trimmed.ends_with('.') && trimmed.len() == 1 {
        return Err(AppError::Validation("主机名不能以 '-' 开头或仅包含 '.'".into()));
    }

    let labels: Vec<&str> = trimmed.trim_end_matches('.').split('.').collect();
    if labels.is_empty()
        || labels.iter().any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
    {
        return Err(AppError::Validation(format!(
            "无效的主机名或 IP 地址: {}",
            trimmed
        )));
    }

    Ok(trimmed.to_string())
}

pub fn validate_ip_only(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if IpAddr::from_str(trimmed).is_ok() {
        Ok(trimmed.to_string())
    } else {
        Err(AppError::Validation(format!(
            "DNS 服务器参数必须是合法的 IPv4/IPv6 地址: {}",
            trimmed
        )))
    }
}

pub fn validate_port(port: u16) -> AppResult<u16> {
    if port == 0 {
        return Err(AppError::Validation("端口号必须在 1 到 65535 之间".into()));
    }
    Ok(port)
}

fn validate_tcp_state(raw: &str) -> AppResult<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "listen" => Ok("Listen"),
        "established" => Ok("Established"),
        "timewait" | "time_wait" => Ok("TimeWait"),
        "closewait" | "close_wait" => Ok("CloseWait"),
        "synsent" | "syn_sent" => Ok("SynSent"),
        "synreceived" | "syn_received" => Ok("SynReceived"),
        "finwait1" | "fin_wait1" => Ok("FinWait1"),
        "finwait2" | "fin_wait2" => Ok("FinWait2"),
        "bound" => Ok("Bound"),
        _ => Err(AppError::Validation(format!("不支持的 TCP 状态过滤值: {}", raw))),
    }
}

pub fn build_validated_command(req: &DiagnosticRequest) -> AppResult<ValidatedCommand> {
    const MAX_STDOUT: usize = 512 * 1024;
    const MAX_STDERR: usize = 128 * 1024;

    match req {
        DiagnosticRequest::Ping {
            target,
            count,
            timeout_ms,
            ipv4_only,
            ipv6_only,
            packet_size,
        } => {
            let host = validate_host_or_ip(target)?;
            if *ipv4_only && *ipv6_only {
                return Err(AppError::Validation("不能同时指定仅 IPv4 和仅 IPv6".into()));
            }
            if !(1..=20).contains(count) {
                return Err(AppError::Validation("Ping 次数必须限制在 1~20 次之间".into()));
            }
            if !(200..=10_000).contains(timeout_ms) {
                return Err(AppError::Validation("超时时间必须在 200~10000 毫秒之间".into()));
            }

            let mut args = vec![
                "-n".to_string(),
                count.to_string(),
                "-w".to_string(),
                timeout_ms.to_string(),
            ];
            if *ipv4_only {
                args.push("-4".to_string());
            } else if *ipv6_only {
                args.push("-6".to_string());
            }
            if let Some(size) = packet_size {
                if !(8..=1472).contains(size) {
                    return Err(AppError::Validation("Ping 负载大小必须在 8~1472 字节之间".into()));
                }
                args.push("-l".to_string());
                args.push(size.to_string());
            }
            args.push(host.clone());

            let display = format!("ping {}", args.join(" "));
            Ok(ValidatedCommand {
                tool_id: "ping",
                program: "ping.exe",
                args,
                display_command: display,
                target_summary: host,
                timeout_secs: 35,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::Tracert {
            target,
            max_hops,
            resolve_names,
            timeout_ms,
        } => {
            let host = validate_host_or_ip(target)?;
            if !(1..=64).contains(max_hops) {
                return Err(AppError::Validation("最大跃点数必须在 1~64 之间".into()));
            }
            if !(500..=10_000).contains(timeout_ms) {
                return Err(AppError::Validation("单跳超时必须在 500~10000 毫秒之间".into()));
            }

            let mut args = Vec::new();
            if !*resolve_names {
                args.push("-d".to_string());
            }
            args.push("-h".to_string());
            args.push(max_hops.to_string());
            args.push("-w".to_string());
            args.push(timeout_ms.to_string());
            args.push(host.clone());

            let display = format!("tracert {}", args.join(" "));
            Ok(ValidatedCommand {
                tool_id: "tracert",
                program: "tracert.exe",
                args,
                display_command: display,
                target_summary: host,
                timeout_secs: 60,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::Pathping {
            target,
            max_hops,
            resolve_names,
            queries,
        } => {
            let host = validate_host_or_ip(target)?;
            if !(1..=64).contains(max_hops) {
                return Err(AppError::Validation("最大跃点数必须在 1~64 之间".into()));
            }
            if !(5..=100).contains(queries) {
                return Err(AppError::Validation("每跳探测次数必须在 5~100 之间".into()));
            }
            let mut args = Vec::new();
            if !*resolve_names {
                args.push("-n".to_string());
            }
            args.push("-h".to_string());
            args.push(max_hops.to_string());
            args.push("-q".to_string());
            args.push(queries.to_string());
            args.push("-p".to_string());
            args.push("250".to_string());
            args.push(host.clone());

            let display = format!("pathping {}", args.join(" "));
            Ok(ValidatedCommand {
                tool_id: "pathping",
                program: "pathping.exe",
                args,
                display_command: display,
                target_summary: host,
                timeout_secs: 90,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::Nslookup {
            domain,
            dns_server,
            record_type,
        } => {
            let host = validate_host_or_ip(domain)?;
            let mut args = vec![format!("-type={}", record_type.as_str()), host.clone()];
            let mut target_summary = host;
            if let Some(server) = dns_server {
                let s = server.trim();
                if !s.is_empty() {
                    let valid_dns = validate_ip_only(s)?;
                    args.push(valid_dns.clone());
                    target_summary = format!("{} @{}", target_summary, valid_dns);
                }
            }
            let display = format!("nslookup {}", args.join(" "));
            Ok(ValidatedCommand {
                tool_id: "nslookup",
                program: "nslookup.exe",
                args,
                display_command: display,
                target_summary,
                timeout_secs: 15,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::Ipconfig { mode, confirmed } => {
            let args = match mode {
                IpconfigMode::Summary => vec![],
                IpconfigMode::All => vec!["/all".to_string()],
                IpconfigMode::DisplayDns => vec!["/displaydns".to_string()],
                IpconfigMode::FlushDns => {
                    if !*confirmed {
                        return Err(AppError::ConfirmationRequired(
                            "清空本机 DNS 缓存 (ipconfig /flushdns) 会移除当前解析缓存，确认继续吗？"
                                .into(),
                        ));
                    }
                    vec!["/flushdns".to_string()]
                }
            };
            let display = if args.is_empty() {
                "ipconfig".to_string()
            } else {
                format!("ipconfig {}", args.join(" "))
            };
            Ok(ValidatedCommand {
                tool_id: "ipconfig",
                program: "ipconfig.exe",
                args,
                display_command: display,
                target_summary: "本机网络配置".to_string(),
                timeout_secs: 15,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::Arp { mode } => {
            let args = match mode {
                ArpMode::ListAll => vec!["-a".to_string()],
            };
            let display = format!("arp {}", args.join(" "));
            Ok(ValidatedCommand {
                tool_id: "arp",
                program: "arp.exe",
                args,
                display_command: display,
                target_summary: "ARP 缓存表".to_string(),
                timeout_secs: 15,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::Route { mode } => {
            let args = match mode {
                RouteMode::PrintAll => vec!["print".to_string()],
                RouteMode::PrintIpv4 => vec!["print".to_string(), "-4".to_string()],
                RouteMode::PrintIpv6 => vec!["print".to_string(), "-6".to_string()],
            };
            let display = format!("route {}", args.join(" "));
            Ok(ValidatedCommand {
                tool_id: "route",
                program: "route.exe",
                args,
                display_command: display,
                target_summary: "本机路由表".to_string(),
                timeout_secs: 15,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::Netstat {
            proto,
            show_pid,
            numeric,
        } => {
            let mut flags = String::from("-a");
            if *numeric {
                flags.push('n');
            }
            if *show_pid {
                flags.push('o');
            }
            let mut args = vec![flags];
            match proto {
                NetstatProto::All => {}
                NetstatProto::Tcp => {
                    args.push("-p".to_string());
                    args.push("TCP".to_string());
                }
                NetstatProto::Udp => {
                    args.push("-p".to_string());
                    args.push("UDP".to_string());
                }
            }
            let display = format!("netstat {}", args.join(" "));
            Ok(ValidatedCommand {
                tool_id: "netstat",
                program: "netstat.exe",
                args,
                display_command: display,
                target_summary: "本机活动连接与端口".to_string(),
                timeout_secs: 20,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: false,
            })
        }

        DiagnosticRequest::TestNetConnection {
            target,
            port,
            diagnose_routing,
        } => {
            if port.is_some() && *diagnose_routing {
                return Err(AppError::Validation(
                    "PowerShell Test-NetConnection 中 -Port 与 -DiagnoseRouting 属于互斥参数集，请分开使用（带端口时默认附带 -InformationLevel Detailed 查看源 IP 与下一跳）".into(),
                ));
            }
            let host = validate_host_or_ip(target)?;
            let mut ps_parts = vec![
                "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8".to_string(),
                format!("Test-NetConnection -ComputerName '{}'", host),
            ];
            let mut display_cmd = format!("Test-NetConnection -ComputerName {}", host);
            let mut target_summary = host.clone();

            if let Some(p) = port {
                let valid_port = validate_port(*p)?;
                ps_parts[1].push_str(&format!(" -Port {}", valid_port));
                display_cmd.push_str(&format!(" -Port {}", valid_port));
                target_summary = format!("{}:{}", host, valid_port);
            }
            if *diagnose_routing {
                ps_parts[1].push_str(" -DiagnoseRouting");
                display_cmd.push_str(" -DiagnoseRouting");
            }
            ps_parts[1].push_str(" -InformationLevel Detailed | Format-List");
            display_cmd.push_str(" -InformationLevel Detailed");

            let script = ps_parts.join("; ");
            Ok(ValidatedCommand {
                tool_id: "test_net_connection",
                program: "powershell.exe",
                args: vec![
                    "-NoProfile".to_string(),
                    "-NonInteractive".to_string(),
                    "-ExecutionPolicy".to_string(),
                    "Bypass".to_string(),
                    "-Command".to_string(),
                    script,
                ],
                display_command: display_cmd,
                target_summary,
                timeout_secs: 30,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: true,
            })
        }

        DiagnosticRequest::GetNetTcpConnection {
            state_filter,
            local_port,
        } => {
            let mut filters = Vec::new();
            let mut display = String::from("Get-NetTCPConnection");
            if let Some(st) = state_filter {
                let trimmed = st.trim();
                if !trimmed.is_empty() && trimmed.to_ascii_lowercase() != "all" {
                    let valid_state = validate_tcp_state(trimmed)?;
                    filters.push(format!("-State {}", valid_state));
                    display.push_str(&format!(" -State {}", valid_state));
                }
            }
            if let Some(p) = local_port {
                let valid_port = validate_port(*p)?;
                filters.push(format!("-LocalPort {}", valid_port));
                display.push_str(&format!(" -LocalPort {}", valid_port));
            }
            let cmd = format!(
                "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Get-NetTCPConnection {} -ErrorAction SilentlyContinue | Select-Object LocalAddress,LocalPort,RemoteAddress,RemotePort,State,OwningProcess | Sort-Object LocalPort | Format-Table -AutoSize",
                filters.join(" ")
            );
            Ok(ValidatedCommand {
                tool_id: "get_net_tcp_connection",
                program: "powershell.exe",
                args: vec![
                    "-NoProfile".to_string(),
                    "-NonInteractive".to_string(),
                    "-ExecutionPolicy".to_string(),
                    "Bypass".to_string(),
                    "-Command".to_string(),
                    cmd,
                ],
                display_command: display,
                target_summary: "PowerShell TCP 连接表".to_string(),
                timeout_secs: 20,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: true,
            })
        }

        DiagnosticRequest::GetNetIpConfiguration => {
            let cmd = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Get-NetIPConfiguration -Detailed | Format-List";
            Ok(ValidatedCommand {
                tool_id: "get_net_ip_configuration",
                program: "powershell.exe",
                args: vec![
                    "-NoProfile".to_string(),
                    "-NonInteractive".to_string(),
                    "-ExecutionPolicy".to_string(),
                    "Bypass".to_string(),
                    "-Command".to_string(),
                    cmd.to_string(),
                ],
                display_command: "Get-NetIPConfiguration -Detailed".to_string(),
                target_summary: "PowerShell 详细 IP 配置".to_string(),
                timeout_secs: 20,
                max_stdout_bytes: MAX_STDOUT,
                max_stderr_bytes: MAX_STDERR,
                is_powershell: true,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_ipv4_ipv6_and_domains() {
        assert_eq!(validate_host_or_ip("8.8.8.8").unwrap(), "8.8.8.8");
        assert_eq!(validate_host_or_ip("2400:3200::1").unwrap(), "2400:3200::1");
        assert_eq!(validate_host_or_ip("www.baidu.com").unwrap(), "www.baidu.com");
        assert_eq!(validate_host_or_ip("localhost").unwrap(), "localhost");
    }

    #[test]
    fn blocks_command_injection_payloads() {
        assert!(validate_host_or_ip("8.8.8.8 && calc.exe").is_err());
        assert!(validate_host_or_ip("127.0.0.1; whoami").is_err());
        assert!(validate_host_or_ip("127.0.0.1 | dir").is_err());
        assert!(validate_host_or_ip("$(whoami)").is_err());
        assert!(validate_host_or_ip("example.com' -Port 80").is_err());
        assert!(validate_host_or_ip("-t").is_err());
        assert!(validate_host_or_ip("").is_err());
    }

    #[test]
    fn requires_confirmation_for_flushdns() {
        let req = DiagnosticRequest::Ipconfig {
            mode: IpconfigMode::FlushDns,
            confirmed: false,
        };
        assert!(matches!(
            build_validated_command(&req),
            Err(AppError::ConfirmationRequired(_))
        ));
    }

    #[test]
    fn rejects_mutually_exclusive_tnc_port_and_diagnose_routing() {
        let req = DiagnosticRequest::TestNetConnection {
            target: "10.6.104.64".into(),
            port: Some(8090),
            diagnose_routing: true,
        };
        assert!(matches!(
            build_validated_command(&req),
            Err(AppError::Validation(_))
        ));
    }
}
