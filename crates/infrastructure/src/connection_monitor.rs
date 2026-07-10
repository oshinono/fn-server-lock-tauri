

#[cfg(windows)]
mod platform {
    use async_trait::async_trait;
    use domain::entities::ActiveConnection;
    use domain::repositories::MonitorError;
    use std::collections::HashSet;
    use std::net::Ipv4Addr;
    use windows::Win32::Foundation::*;
    use windows::Win32::NetworkManagement::IpHelper::*;
    use windows::Win32::System::Diagnostics::ToolHelp::*;
    use windows::Win32::System::Memory::*;
    use windows::Win32::System::Threading::*;

    pub struct WindowsConnectionMonitor;

    impl WindowsConnectionMonitor {
        pub fn new() -> Self {
            WindowsConnectionMonitor
        }
    }

    #[async_trait]
    impl domain::repositories::ConnectionMonitor for WindowsConnectionMonitor {
        async fn get_active_connections(
            &self,
            process_name: &str,
            ports: &[u16],
        ) -> Result<Vec<ActiveConnection>, MonitorError> {
            let pids = unsafe { find_fortnite_pids(process_name) };
            let port_set: HashSet<u16> = ports.iter().copied().collect();
            let rows = unsafe { get_udp_table() }
                .map_err(|e| MonitorError::QueryFailed(e))?;

            let mut connections = Vec::new();

            for row in &rows {
                if !pids.contains(&row.dwOwningPid) {
                    continue;
                }

                let local_port = u16::from_be(row.dwLocalPort as u16);
                if !port_set.contains(&local_port) {
                    continue;
                }

                let remote_ip_bytes = row.dwRemoteAddr.to_ne_bytes();
                if remote_ip_bytes == [0, 0, 0, 0] {
                    continue;
                }

                let remote_ip = Ipv4Addr::from(row.dwRemoteAddr);
                connections.push(ActiveConnection::new(remote_ip, 0, local_port));
            }

            Ok(connections)
        }
    }

    unsafe fn find_fortnite_pids(name: &str) -> HashSet<u32> {
        let mut pids = HashSet::new();
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot.is_err() {
            return pids;
        }
        let snapshot = snapshot.unwrap();

        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        if Process32FirstW(snapshot, &mut entry).is_err() {
            let _ = CloseHandle(snapshot);
            return pids;
        }

        let name_lower = name.to_lowercase();
        loop {
            let exe = String::from_utf16_lossy(&entry.szExeFile);
            let exe_lower = exe.to_lowercase();

            if exe_lower == name_lower
                || exe_lower == format!("{}.exe", name_lower)
            {
                pids.insert(entry.th32ProcessID);
            }

            if Process32NextW(snapshot, &mut entry).is_err() {
                break;
            }
        }

        let _ = CloseHandle(snapshot);
        pids
    }

    unsafe fn get_udp_table() -> Result<Vec<MIB_UDPROW_OWNER_PID>, String> {
        let mut buf_size: u32 = 0;
        let _ = GetExtendedUdpTable(
            None,
            &mut buf_size,
            false,
            AF_INET,
            UDP_TABLE_OWNER_PID,
            0,
        );

        let buf = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, buf_size as usize);
        if buf.is_null() {
            return Err("HeapAlloc failed".into());
        }

        let buf = buf as *mut MIB_UDPTABLE_OWNER_PID;
        let result = GetExtendedUdpTable(
            Some(buf as *mut _),
            &mut buf_size,
            false,
            AF_INET,
            UDP_TABLE_OWNER_PID,
            0,
        );

        let mut rows = Vec::new();
        if result.is_ok() {
            let count = (*buf).dwNumEntries as usize;
            rows.extend_from_slice(std::slice::from_raw_parts(
                &(*buf).table as *const MIB_UDPROW_OWNER_PID,
                count,
            ));
        }

        HeapFree(GetProcessHeap(), HEAP_ZERO_MEMORY, Some(buf as *mut _));

        if !result.is_ok() {
            return Err(format!("GetExtendedUdpTable failed: {}", result.0));
        }

        Ok(rows)
    }
}

#[cfg(not(windows))]
mod platform {
    use async_trait::async_trait;
    use domain::entities::ActiveConnection;
    use domain::repositories::MonitorError;

    pub struct WindowsConnectionMonitor;

    impl WindowsConnectionMonitor {
        pub fn new() -> Self {
            WindowsConnectionMonitor
        }
    }

    #[async_trait]
    impl domain::repositories::ConnectionMonitor for WindowsConnectionMonitor {
        async fn get_active_connections(
            &self,
            _process_name: &str,
            _ports: &[u16],
        ) -> Result<Vec<ActiveConnection>, MonitorError> {
            tracing::info!("ConnectionMonitor stub (non-Windows)");
            Ok(Vec::new())
        }
    }
}

pub use platform::WindowsConnectionMonitor;
