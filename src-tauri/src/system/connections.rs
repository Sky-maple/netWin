use std::collections::HashMap;

use serde::Serialize;
use sysinfo::{ProcessesToUpdate, System};

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize)]
pub struct ConnectionEntry {
    pub protocol: String,
    pub local_address: String,
    pub local_port: u16,
    pub remote_address: String,
    pub remote_port: u16,
    pub state: String,
    pub pid: u32,
    pub process_name: String,
}

fn load_process_map() -> HashMap<u32, String> {
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.processes()
        .iter()
        .map(|(pid, proc_info)| (pid.as_u32(), proc_info.name().to_string_lossy().to_string()))
        .collect()
}

fn tcp_state_label(state: u32) -> &'static str {
    match state {
        1 => "CLOSED",
        2 => "LISTEN",
        3 => "SYN_SENT",
        4 => "SYN_RCVD",
        5 => "ESTABLISHED",
        6 => "FIN_WAIT1",
        7 => "FIN_WAIT2",
        8 => "CLOSE_WAIT",
        9 => "CLOSING",
        10 => "LAST_ACK",
        11 => "TIME_WAIT",
        12 => "DELETE_TCB",
        _ => "UNKNOWN",
    }
}

#[cfg(windows)]
pub fn list_active_connections() -> AppResult<Vec<ConnectionEntry>> {
    use std::net::Ipv4Addr;
    use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, NO_ERROR};
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCPTABLE_OWNER_PID, MIB_UDPTABLE_OWNER_PID,
        TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
    };
    use windows_sys::Win32::Networking::WinSock::AF_INET;

    let proc_map = load_process_map();
    let mut list = Vec::new();

    // 1. IPv4 TCP 连接 (GetExtendedTcpTable)
    let mut tcp_size: u32 = 32 * 1024;
    let mut tcp_buf = vec![0u8; tcp_size as usize];
    let tcp_ret = unsafe {
        let mut r = GetExtendedTcpTable(
            tcp_buf.as_mut_ptr() as *mut _,
            &mut tcp_size,
            1,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        );
        if r == ERROR_INSUFFICIENT_BUFFER {
            tcp_buf.resize(tcp_size as usize, 0);
            r = GetExtendedTcpTable(
                tcp_buf.as_mut_ptr() as *mut _,
                &mut tcp_size,
                1,
                AF_INET as u32,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            );
        }
        r
    };

    if tcp_ret != NO_ERROR {
        return Err(AppError::SystemApi(format!(
            "GetExtendedTcpTable 返回错误码 {}",
            tcp_ret
        )));
    }

    unsafe {
        let table = &*(tcp_buf.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
        let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
        for row in rows {
            let local_ip = Ipv4Addr::from(u32::from_be(row.dwLocalAddr)).to_string();
            let remote_ip = Ipv4Addr::from(u32::from_be(row.dwRemoteAddr)).to_string();
            let local_port = u16::from_be(row.dwLocalPort as u16);
            let remote_port = if row.dwState == 2 {
                0
            } else {
                u16::from_be(row.dwRemotePort as u16)
            };
            let pid = row.dwOwningPid;
            let process_name = proc_map
                .get(&pid)
                .cloned()
                .unwrap_or_else(|| if pid == 0 { "System Idle".into() } else { format!("PID:{}", pid) });

            list.push(ConnectionEntry {
                protocol: "TCP".to_string(),
                local_address: local_ip,
                local_port,
                remote_address: remote_ip,
                remote_port,
                state: tcp_state_label(row.dwState).to_string(),
                pid,
                process_name,
            });
        }
    }

    // 2. IPv4 UDP 端点 (GetExtendedUdpTable)
    let mut udp_size: u32 = 16 * 1024;
    let mut udp_buf = vec![0u8; udp_size as usize];
    let udp_ret = unsafe {
        let mut r = GetExtendedUdpTable(
            udp_buf.as_mut_ptr() as *mut _,
            &mut udp_size,
            1,
            AF_INET as u32,
            UDP_TABLE_OWNER_PID,
            0,
        );
        if r == ERROR_INSUFFICIENT_BUFFER {
            udp_buf.resize(udp_size as usize, 0);
            r = GetExtendedUdpTable(
                udp_buf.as_mut_ptr() as *mut _,
                &mut udp_size,
                1,
                AF_INET as u32,
                UDP_TABLE_OWNER_PID,
                0,
            );
        }
        r
    };

    if udp_ret == NO_ERROR {
        unsafe {
            let table = &*(udp_buf.as_ptr() as *const MIB_UDPTABLE_OWNER_PID);
            let rows = std::slice::from_raw_parts(table.table.as_ptr(), table.dwNumEntries as usize);
            for row in rows {
                let local_ip = Ipv4Addr::from(u32::from_be(row.dwLocalAddr)).to_string();
                let local_port = u16::from_be(row.dwLocalPort as u16);
                let pid = row.dwOwningPid;
                let process_name = proc_map
                    .get(&pid)
                    .cloned()
                    .unwrap_or_else(|| if pid == 0 { "System Idle".into() } else { format!("PID:{}", pid) });

                list.push(ConnectionEntry {
                    protocol: "UDP".to_string(),
                    local_address: local_ip,
                    local_port,
                    remote_address: "*".to_string(),
                    remote_port: 0,
                    state: "BOUND".to_string(),
                    pid,
                    process_name,
                });
            }
        }
    }

    Ok(list)
}

#[cfg(not(windows))]
pub fn list_active_connections() -> AppResult<Vec<ConnectionEntry>> {
    Err(AppError::SystemApi("仅支持 Windows 平台".into()))
}
