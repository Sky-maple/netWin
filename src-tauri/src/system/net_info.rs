use serde::Serialize;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
pub struct NetworkAdapterInfo {
    pub index: u32,
    pub name: String,
    pub description: String,
    pub adapter_type: String,
    pub status: String,
    pub mac_address: String,
    pub ipv4_addresses: Vec<Ipv4Entry>,
    pub ipv6_addresses: Vec<String>,
    pub gateways: Vec<String>,
    pub dns_servers: Vec<String>,
    pub dhcp_enabled: bool,
    pub transmit_link_speed_bps: u64,
    pub receive_link_speed_bps: u64,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub is_loopback: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ipv4Entry {
    pub address: String,
    pub prefix_length: u8,
    pub subnet_mask: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RouteEntry {
    pub destination: String,
    pub netmask: String,
    pub gateway: String,
    pub interface_index: u32,
    pub metric: u32,
    pub route_type: String,
    pub protocol: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArpEntry {
    pub interface_index: u32,
    pub ip_address: String,
    pub mac_address: String,
    pub entry_type: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrafficSnapshot {
    pub timestamp_ms: u64,
    pub total_rx_bytes: u64,
    pub total_tx_bytes: u64,
    pub interfaces: Vec<InterfaceTrafficCounter>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InterfaceTrafficCounter {
    pub index: u32,
    pub alias: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub link_speed_bps: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkOverview {
    pub is_connected: bool,
    pub primary_adapter: Option<String>,
    pub primary_ipv4: Option<String>,
    pub primary_gateway: Option<String>,
    pub dns_servers: Vec<String>,
    pub active_adapter_count: usize,
    pub total_adapter_count: usize,
}

fn prefix_to_ipv4_mask(prefix: u8) -> String {
    let mask: u32 = if prefix == 0 {
        0
    } else if prefix >= 32 {
        u32::MAX
    } else {
        u32::MAX << (32 - prefix)
    };
    let octets = mask.to_be_bytes();
    format!("{}.{}.{}.{}", octets[0], octets[1], octets[2], octets[3])
}

#[cfg(windows)]
unsafe fn wide_ptr_to_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    while *ptr.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
}

#[cfg(windows)]
unsafe fn wide_array_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

#[cfg(windows)]
unsafe fn sockaddr_to_ip_string(
    sa: *const windows_sys::Win32::Networking::WinSock::SOCKADDR,
) -> Option<(u16, String)> {
    use std::net::{Ipv4Addr, Ipv6Addr};
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, SOCKADDR_IN, SOCKADDR_IN6};

    if sa.is_null() {
        return None;
    }
    let family = (*sa).sa_family;
    if family == AF_INET {
        let sin = &*(sa as *const SOCKADDR_IN);
        let addr_be = u32::from_be(sin.sin_addr.S_un.S_addr);
        let ip = Ipv4Addr::from(addr_be);
        Some((AF_INET, ip.to_string()))
    } else if family == AF_INET6 {
        let sin6 = &*(sa as *const SOCKADDR_IN6);
        let ip = Ipv6Addr::from(sin6.sin6_addr.u.Byte);
        Some((AF_INET6, ip.to_string()))
    } else {
        None
    }
}

#[cfg(windows)]
pub fn get_adapters() -> AppResult<Vec<NetworkAdapterInfo>> {
    use std::collections::HashMap;
    use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetAdaptersAddresses, GetIfTable2, GAA_FLAG_INCLUDE_GATEWAYS,
        GAA_FLAG_INCLUDE_PREFIX, IP_ADAPTER_ADDRESSES_LH, MIB_IF_TABLE2,
    };
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC};

    // 1. 读取接口实时字节计数表 (GetIfTable2)
    let mut counters: HashMap<u32, (u64, u64, u64, u64)> = HashMap::new();
    unsafe {
        let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table_ptr) == NO_ERROR && !table_ptr.is_null() {
            let num = (*table_ptr).NumEntries as usize;
            let rows = std::slice::from_raw_parts((*table_ptr).Table.as_ptr(), num);
            for row in rows {
                counters.insert(
                    row.InterfaceIndex,
                    (
                        row.InOctets,
                        row.OutOctets,
                        row.TransmitLinkSpeed,
                        row.ReceiveLinkSpeed,
                    ),
                );
            }
            FreeMibTable(table_ptr as *const _);
        }
    }

    // 2. 读取所有适配器地址及网关/DNS信息 (GetAdaptersAddresses)
    let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_INCLUDE_PREFIX;
    let mut buf_len: u32 = 32 * 1024;
    let mut buffer = vec![0u8; buf_len as usize];

    let ret = unsafe {
        let mut r = GetAdaptersAddresses(
            AF_UNSPEC as u32,
            flags,
            std::ptr::null_mut(),
            buffer.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
            &mut buf_len,
        );
        if r == ERROR_BUFFER_OVERFLOW {
            buffer.resize(buf_len as usize, 0);
            r = GetAdaptersAddresses(
                AF_UNSPEC as u32,
                flags,
                std::ptr::null_mut(),
                buffer.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
                &mut buf_len,
            );
        }
        r
    };

    if ret != NO_ERROR {
        return Err(AppError::SystemApi(format!(
            "GetAdaptersAddresses 返回错误码 {}",
            ret
        )));
    }

    let mut adapters = Vec::new();
    unsafe {
        let mut cur = buffer.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !cur.is_null() {
            let a = &*cur;
            let index = a.Anonymous1.Anonymous.IfIndex;
            let name = wide_ptr_to_string(a.FriendlyName);
            let description = wide_ptr_to_string(a.Description);

            let mac_len = (a.PhysicalAddressLength as usize).min(a.PhysicalAddress.len());
            let mac_address = if mac_len > 0 {
                a.PhysicalAddress[..mac_len]
                    .iter()
                    .map(|b| format!("{:02X}", b))
                    .collect::<Vec<_>>()
                    .join("-")
            } else {
                "-".to_string()
            };

            let status = match a.OperStatus {
                1 => "Up".to_string(),
                2 => "Down".to_string(),
                3 => "Testing".to_string(),
                4 => "Unknown".to_string(),
                5 => "Dormant".to_string(),
                6 => "NotPresent".to_string(),
                7 => "LowerLayerDown".to_string(),
                _ => format!("Other({})", a.OperStatus),
            };

            let (adapter_type, is_loopback) = match a.IfType {
                6 => ("Ethernet".to_string(), false),
                71 => ("Wi-Fi".to_string(), false),
                24 => ("Loopback".to_string(), true),
                131 => ("Tunnel".to_string(), false),
                23 => ("PPP".to_string(), false),
                _ => (format!("Type({})", a.IfType), false),
            };

            let mut ipv4_addresses = Vec::new();
            let mut ipv6_addresses = Vec::new();
            let mut unicast = a.FirstUnicastAddress;
            while !unicast.is_null() {
                let u = &*unicast;
                if let Some((family, ip)) = sockaddr_to_ip_string(u.Address.lpSockaddr) {
                    if family == AF_INET {
                        let prefix = u.OnLinkPrefixLength;
                        ipv4_addresses.push(Ipv4Entry {
                            address: ip,
                            prefix_length: prefix,
                            subnet_mask: prefix_to_ipv4_mask(prefix),
                        });
                    } else if family == AF_INET6 {
                        ipv6_addresses.push(format!("{}/{}", ip, u.OnLinkPrefixLength));
                    }
                }
                unicast = u.Next;
            }

            let mut gateways = Vec::new();
            let mut gw = a.FirstGatewayAddress;
            while !gw.is_null() {
                let g = &*gw;
                if let Some((_, ip)) = sockaddr_to_ip_string(g.Address.lpSockaddr) {
                    gateways.push(ip);
                }
                gw = g.Next;
            }

            let mut dns_servers = Vec::new();
            let mut dns = a.FirstDnsServerAddress;
            while !dns.is_null() {
                let d = &*dns;
                if let Some((_, ip)) = sockaddr_to_ip_string(d.Address.lpSockaddr) {
                    if !dns_servers.contains(&ip) {
                        dns_servers.push(ip);
                    }
                }
                dns = d.Next;
            }

            // IP_ADAPTER_DHCP_ENABLED = 0x00000004
            let dhcp_enabled = (a.Anonymous2.Flags & 0x0004) != 0;

            let (rx_bytes, tx_bytes, tx_speed, rx_speed) = counters
                .get(&index)
                .copied()
                .unwrap_or((0, 0, a.TransmitLinkSpeed, a.ReceiveLinkSpeed));

            adapters.push(NetworkAdapterInfo {
                index,
                name,
                description,
                adapter_type,
                status,
                mac_address,
                ipv4_addresses,
                ipv6_addresses,
                gateways,
                dns_servers,
                dhcp_enabled,
                transmit_link_speed_bps: tx_speed,
                receive_link_speed_bps: rx_speed,
                rx_bytes,
                tx_bytes,
                is_loopback,
            });

            cur = a.Next;
        }
    }

    // 活跃物理网卡排在前面
    adapters.sort_by(|a, b| {
        let a_score = (a.status == "Up", !a.is_loopback, !a.gateways.is_empty());
        let b_score = (b.status == "Up", !b.is_loopback, !b.gateways.is_empty());
        b_score.cmp(&a_score).then_with(|| a.index.cmp(&b.index))
    });

    Ok(adapters)
}

#[cfg(not(windows))]
pub fn get_adapters() -> AppResult<Vec<NetworkAdapterInfo>> {
    Err(AppError::SystemApi("当前非 Windows 平台，无法调用 Win32 IP Helper API".into()))
}

#[cfg(windows)]
pub fn get_route_table() -> AppResult<Vec<RouteEntry>> {
    use std::net::Ipv4Addr;
    use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{GetIpForwardTable, MIB_IPFORWARDTABLE};

    let mut size: u32 = 16 * 1024;
    let mut buf = vec![0u8; size as usize];

    let ret = unsafe {
        let mut r = GetIpForwardTable(buf.as_mut_ptr() as *mut MIB_IPFORWARDTABLE, &mut size, 1);
        if r == ERROR_INSUFFICIENT_BUFFER {
            buf.resize(size as usize, 0);
            r = GetIpForwardTable(buf.as_mut_ptr() as *mut MIB_IPFORWARDTABLE, &mut size, 1);
        }
        r
    };

    if ret != NO_ERROR {
        return Err(AppError::SystemApi(format!(
            "GetIpForwardTable 返回错误码 {}",
            ret
        )));
    }

    let mut routes = Vec::new();
    unsafe {
        let table = &*(buf.as_ptr() as *const MIB_IPFORWARDTABLE);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            let dest = Ipv4Addr::from(u32::from_be(row.dwForwardDest)).to_string();
            let mask = Ipv4Addr::from(u32::from_be(row.dwForwardMask)).to_string();
            let gw = Ipv4Addr::from(u32::from_be(row.dwForwardNextHop)).to_string();
            let rtype = match row.Anonymous1.dwForwardType {
                3 => "Local (直连)".to_string(),
                4 => "Remote (下一跳)".to_string(),
                2 => "Invalid".to_string(),
                _ => "Other".to_string(),
            };
            let proto = match row.Anonymous2.dwForwardProto {
                2 => "Local".to_string(),
                3 => "NetMgmt (静态)".to_string(),
                4 => "ICMP".to_string(),
                _ => format!("Proto({})", row.Anonymous2.dwForwardProto),
            };
            routes.push(RouteEntry {
                destination: dest,
                netmask: mask,
                gateway: gw,
                interface_index: row.dwForwardIfIndex,
                metric: row.dwForwardMetric1,
                route_type: rtype,
                protocol: proto,
            });
        }
    }

    Ok(routes)
}

#[cfg(not(windows))]
pub fn get_route_table() -> AppResult<Vec<RouteEntry>> {
    Err(AppError::SystemApi("仅支持 Windows 平台".into()))
}

#[cfg(windows)]
pub fn get_arp_cache() -> AppResult<Vec<ArpEntry>> {
    use std::net::Ipv4Addr;
    use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{GetIpNetTable, MIB_IPNETTABLE};

    let mut size: u32 = 16 * 1024;
    let mut buf = vec![0u8; size as usize];

    let ret = unsafe {
        let mut r = GetIpNetTable(buf.as_mut_ptr() as *mut MIB_IPNETTABLE, &mut size, 1);
        if r == ERROR_INSUFFICIENT_BUFFER {
            buf.resize(size as usize, 0);
            r = GetIpNetTable(buf.as_mut_ptr() as *mut MIB_IPNETTABLE, &mut size, 1);
        }
        r
    };

    if ret != NO_ERROR {
        return Err(AppError::SystemApi(format!(
            "GetIpNetTable 返回错误码 {}",
            ret
        )));
    }

    let mut entries = Vec::new();
    unsafe {
        let table = &*(buf.as_ptr() as *const MIB_IPNETTABLE);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            let ip = Ipv4Addr::from(u32::from_be(row.dwAddr)).to_string();
            let mac_len = (row.dwPhysAddrLen as usize).min(row.bPhysAddr.len());
            let mac = if mac_len > 0 {
                row.bPhysAddr[..mac_len]
                    .iter()
                    .map(|b| format!("{:02X}", b))
                    .collect::<Vec<_>>()
                    .join("-")
            } else {
                "-".to_string()
            };
            let entry_type = match row.Anonymous.dwType {
                3 => "Dynamic (动态)".to_string(),
                4 => "Static (静态)".to_string(),
                2 => "Invalid".to_string(),
                _ => "Other".to_string(),
            };
            entries.push(ArpEntry {
                interface_index: row.dwIndex,
                ip_address: ip,
                mac_address: mac,
                entry_type,
            });
        }
    }

    Ok(entries)
}

#[cfg(not(windows))]
pub fn get_arp_cache() -> AppResult<Vec<ArpEntry>> {
    Err(AppError::SystemApi("仅支持 Windows 平台".into()))
}

#[cfg(windows)]
pub fn get_traffic_snapshot() -> AppResult<TrafficSnapshot> {
    use std::time::{SystemTime, UNIX_EPOCH};
    use windows_sys::Win32::Foundation::NO_ERROR;
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetIfTable2, MIB_IF_TABLE2,
    };

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    let mut total_rx = 0u64;
    let mut total_tx = 0u64;
    let mut interfaces = Vec::new();

    unsafe {
        let mut table_ptr: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        let ret = GetIfTable2(&mut table_ptr);
        if ret != NO_ERROR || table_ptr.is_null() {
            return Err(AppError::SystemApi(format!(
                "GetIfTable2 返回错误码 {}",
                ret
            )));
        }

        let num = (*table_ptr).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table_ptr).Table.as_ptr(), num);
        for row in rows {
            // 仅统计拥有物理/链路层 MAC 地址且处于启用状态的非回环网卡，避免重复叠加虚拟过滤层流量
            let has_mac = row.PhysicalAddressLength > 0;
            let is_up = row.OperStatus == 1;
            let is_loopback = row.Type == 24;
            if is_up && !is_loopback && has_mac {
                total_rx = total_rx.saturating_add(row.InOctets);
                total_tx = total_tx.saturating_add(row.OutOctets);
                interfaces.push(InterfaceTrafficCounter {
                    index: row.InterfaceIndex,
                    alias: wide_array_to_string(&row.Alias),
                    rx_bytes: row.InOctets,
                    tx_bytes: row.OutOctets,
                    link_speed_bps: row.TransmitLinkSpeed.max(row.ReceiveLinkSpeed),
                });
            }
        }
        FreeMibTable(table_ptr as *const _);
    }

    Ok(TrafficSnapshot {
        timestamp_ms: now_ms,
        total_rx_bytes: total_rx,
        total_tx_bytes: total_tx,
        interfaces,
    })
}

#[cfg(not(windows))]
pub fn get_traffic_snapshot() -> AppResult<TrafficSnapshot> {
    Err(AppError::SystemApi("仅支持 Windows 平台".into()))
}

pub fn build_network_overview(adapters: &[NetworkAdapterInfo]) -> NetworkOverview {
    let active: Vec<&NetworkAdapterInfo> = adapters
        .iter()
        .filter(|a| a.status == "Up" && !a.is_loopback)
        .collect();

    let primary = active
        .iter()
        .find(|a| !a.gateways.is_empty() && !a.ipv4_addresses.is_empty())
        .or_else(|| active.first())
        .copied();

    let mut dns_servers = Vec::new();
    if let Some(p) = primary {
        dns_servers = p.dns_servers.clone();
    } else {
        for a in &active {
            for d in &a.dns_servers {
                if !dns_servers.contains(d) {
                    dns_servers.push(d.clone());
                }
            }
        }
    }

    NetworkOverview {
        is_connected: primary.is_some()
            && primary
                .map(|p| !p.ipv4_addresses.is_empty() || !p.ipv6_addresses.is_empty())
                .unwrap_or(false),
        primary_adapter: primary.map(|p| p.name.clone()),
        primary_ipv4: primary.and_then(|p| p.ipv4_addresses.first().map(|ip| ip.address.clone())),
        primary_gateway: primary.and_then(|p| p.gateways.first().cloned()),
        dns_servers,
        active_adapter_count: active.len(),
        total_adapter_count: adapters.len(),
    }
}
