use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ParsedSummary {
    pub headline: String,
    pub metrics: Vec<MetricItem>,
    pub error_hints: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MetricItem {
    pub label: String,
    pub value: String,
}

pub fn analyze_output(
    tool_id: &str,
    stdout: &str,
    stderr: &str,
    exit_code: Option<i32>,
    timed_out: bool,
) -> ParsedSummary {
    if timed_out {
        return ParsedSummary {
            headline: "命令执行超时被安全中止".to_string(),
            metrics: vec![],
            error_hints: vec![
                "命令超过预设安全超时阈值。请检查目标网络是否丢包、防火墙是否丢弃响应包，或适当减少探测跳数/次数。".into(),
            ],
        };
    }

    match tool_id {
        "ping" => parse_ping(stdout, stderr, exit_code),
        "tracert" => parse_tracert(stdout, stderr, exit_code),
        "nslookup" => parse_nslookup(stdout, stderr),
        "netstat" => parse_netstat(stdout, stderr),
        "ipconfig" => parse_ipconfig(stdout, stderr),
        "test_net_connection" => parse_test_net_connection(stdout, stderr),
        _ => ParsedSummary {
            headline: if exit_code == Some(0) {
                "命令执行完成".to_string()
            } else {
                format!("命令返回非零状态 ({:?})", exit_code)
            },
            metrics: vec![MetricItem {
                label: "输出行数".into(),
                value: stdout.lines().count().to_string(),
            }],
            error_hints: collect_common_errors(stdout, stderr),
        },
    }
}

fn parse_ping(stdout: &str, stderr: &str, exit_code: Option<i32>) -> ParsedSummary {
    let mut metrics = Vec::new();
    let mut hints = Vec::new();

    // 匹配丢包率 (中英文兼容: "丢失 = 0 (0% 丢失)" / "Lost = 0 (0% loss)")
    let mut loss_pct: Option<String> = None;
    for line in stdout.lines() {
        if let Some(idx) = line.find('%') {
            let prefix = &line[..idx];
            if let Some(start) = prefix.rfind(|c: char| !c.is_ascii_digit()) {
                let num = &prefix[start + 1..];
                if !num.is_empty() {
                    loss_pct = Some(format!("{}%", num));
                }
            }
        }
    }
    if let Some(loss) = &loss_pct {
        metrics.push(MetricItem {
            label: "丢包率".into(),
            value: loss.clone(),
        });
    }

    // 解析最小/最大/平均延迟
    for line in stdout.lines() {
        let lower = line.to_lowercase();
        if (lower.contains("average") || line.contains("平均")) && line.contains("ms") {
            metrics.push(MetricItem {
                label: "延迟统计".into(),
                value: line.trim().to_string(),
            });
            break;
        }
    }

    let combined = format!("{}\n{}", stdout, stderr).to_lowercase();
    if combined.contains("could not find host") || stdout.contains("找不到主机") {
        hints.push("域名解析失败：请先使用 nslookup 检查 DNS 服务器配置与域名拼写。".into());
    }
    if combined.contains("request timed out") || stdout.contains("请求超时") {
        hints.push("部分或全部请求超时：目标主机可能禁用了 ICMP 回显（Windows 防火墙默认阻止入站 Ping），或中间路由不可达。".into());
    }
    if combined.contains("destination host unreachable") || stdout.contains("无法访问目标主机") {
        hints.push("目标主机不可达：通常是本地网关未收到 ARP 响应，请检查子网掩码、同网段 ARP 表或网关状态。".into());
    }
    if combined.contains("transmit failed") || stdout.contains("传输失败") {
        hints.push("本地发送失败：请检查物理网卡连接、默认路由表或 IPv4/IPv6 协议栈是否启用。".into());
    }

    let headline = if exit_code == Some(0) && loss_pct.as_deref() == Some("0%") {
        "ICMP 连通性正常 (0% 丢包)".to_string()
    } else if exit_code == Some(0) {
        format!("Ping 完成 (丢包率 {})", loss_pct.unwrap_or_else(|| "未知".into()))
    } else {
        "Ping 探测失败或存在超时".to_string()
    };

    ParsedSummary {
        headline,
        metrics,
        error_hints: hints,
    }
}

fn parse_tracert(stdout: &str, stderr: &str, exit_code: Option<i32>) -> ParsedSummary {
    let hop_lines: Vec<&str> = stdout
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            t.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
                && (t.contains("ms") || t.contains('*'))
        })
        .collect();

    let timeout_hops = hop_lines.iter().filter(|l| l.contains("* * *")).count();
    let mut hints = Vec::new();
    if timeout_hops > 0 {
        hints.push(format!(
            "共有 {} 跳返回 * * * 超时：部分骨干路由器会限制 ICMP TTL 超时回包；若后续跳数恢复响应则属正常现象，若从某跳起持续超时则说明路径在该节点后中断或被拦截。",
            timeout_hops
        ));
    }
    if !stderr.trim().is_empty() || stdout.contains("无法解析目标系统名称") {
        hints.push("无法解析目标主机名：请排查 DNS 解析是否正常。".into());
    }

    ParsedSummary {
        headline: if exit_code == Some(0) {
            format!("路由追踪完成，共记录 {} 跳", hop_lines.len())
        } else {
            "路由追踪未完整到达目标".to_string()
        },
        metrics: vec![
            MetricItem {
                label: "总跳数".into(),
                value: hop_lines.len().to_string(),
            },
            MetricItem {
                label: "超时跳数".into(),
                value: timeout_hops.to_string(),
            },
        ],
        error_hints: hints,
    }
}

fn parse_nslookup(stdout: &str, stderr: &str) -> ParsedSummary {
    let mut hints = Vec::new();
    let combined = format!("{}\n{}", stdout, stderr);
    let lower = combined.to_lowercase();

    if lower.contains("non-existent domain") || combined.contains("找不到") {
        hints.push("DNS 返回 NXDOMAIN（域名不存在）：请核对域名拼写，或切换至公共 DNS (223.5.5.5 / 8.8.8.8) 对比验证。".into());
    }
    if lower.contains("timed out") || combined.contains("超时") {
        hints.push("DNS 查询超时：本机可能无法访问配置的 DNS 服务器（UDP/TCP 53 端口被防火墙阻断或 VPN/代理 DNS 异常）。".into());
    }

    let addr_count = stdout
        .lines()
        .filter(|l| l.contains("Address") || l.contains("Addresses") || l.contains("名称") || l.contains("地址"))
        .count();

    ParsedSummary {
        headline: if hints.is_empty() {
            "DNS 解析查询完成".to_string()
        } else {
            "DNS 解析出现异常或超时".to_string()
        },
        metrics: vec![MetricItem {
            label: "记录相关行".into(),
            value: addr_count.to_string(),
        }],
        error_hints: hints,
    }
}

fn parse_netstat(stdout: &str, stderr: &str) -> ParsedSummary {
    let total_rows = stdout
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            t.starts_with("TCP") || t.starts_with("UDP")
        })
        .count();
    let listening = stdout.lines().filter(|l| l.contains("LISTENING")).count();
    let established = stdout.lines().filter(|l| l.contains("ESTABLISHED")).count();

    ParsedSummary {
        headline: format!("共采集 {} 条连接/端口记录", total_rows),
        metrics: vec![
            MetricItem {
                label: "总条目".into(),
                value: total_rows.to_string(),
            },
            MetricItem {
                label: "LISTENING".into(),
                value: listening.to_string(),
            },
            MetricItem {
                label: "ESTABLISHED".into(),
                value: established.to_string(),
            },
        ],
        error_hints: collect_common_errors(stdout, stderr),
    }
}

fn parse_ipconfig(stdout: &str, stderr: &str) -> ParsedSummary {
    let ipv4_count = stdout
        .lines()
        .filter(|l| l.contains("IPv4") || l.contains("IP Address"))
        .count();
    let mut hints = collect_common_errors(stdout, stderr);
    if stdout.contains("169.254.") {
        hints.push("检测到 169.254.x.x (APIPA) 地址：说明网卡开启了 DHCP 但未能从路由器/DHCP 服务器获取有效 IP。".into());
    }

    ParsedSummary {
        headline: format!("本机 IP 配置读取完成（检测到 {} 个 IPv4 条目）", ipv4_count),
        metrics: vec![MetricItem {
            label: "IPv4 条目".into(),
            value: ipv4_count.to_string(),
        }],
        error_hints: hints,
    }
}

fn parse_test_net_connection(stdout: &str, stderr: &str) -> ParsedSummary {
    let mut hints = collect_common_errors(stdout, stderr);
    let tcp_ok = stdout.contains("TcpTestSucceeded") && stdout.contains("True");
    let ping_ok = stdout.contains("PingSucceeded") && stdout.contains("True");

    if stdout.contains("TcpTestSucceeded") && !tcp_ok {
        hints.push("TCP 端口握手失败 (TcpTestSucceeded = False)：目标服务未启动监听、端口被本机/目标防火墙拦截，或安全组未放行。".into());
    }

    ParsedSummary {
        headline: if tcp_ok {
            "TCP 端口连通性测试通过".to_string()
        } else if ping_ok {
            "ICMP 连通正常".to_string()
        } else {
            "连通性检测未通过".to_string()
        },
        metrics: vec![
            MetricItem {
                label: "PingSucceeded".into(),
                value: if stdout.contains("PingSucceeded") {
                    if ping_ok { "True" } else { "False" }.into()
                } else {
                    "-".into()
                },
            },
            MetricItem {
                label: "TcpTestSucceeded".into(),
                value: if stdout.contains("TcpTestSucceeded") {
                    if tcp_ok { "True" } else { "False" }.into()
                } else {
                    "-".into()
                },
            },
        ],
        error_hints: hints,
    }
}

fn collect_common_errors(stdout: &str, stderr: &str) -> Vec<String> {
    let mut hints = Vec::new();
    if !stderr.trim().is_empty() {
        hints.push(format!("标准错误输出非空：{}", stderr.trim().lines().next().unwrap_or("")));
    }
    if stdout.contains("请求的操作需要提升") || stderr.contains("Access is denied") {
        hints.push("权限不足：此操作需要管理员权限才能完整执行。".into());
    }
    hints
}
