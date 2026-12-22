use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct PrivilegeStatus {
    pub is_elevated: bool,
    pub os_platform: String,
    pub user_note: String,
}

#[cfg(windows)]
pub fn get_privilege_status() -> PrivilegeStatus {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    let mut elevated = false;
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) != 0 {
            let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut ret_len: u32 = 0;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                &mut elevation as *mut _ as *mut _,
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut ret_len,
            );
            if ok != 0 {
                elevated = elevation.TokenIsElevated != 0;
            }
            CloseHandle(token);
        }
    }

    PrivilegeStatus {
        is_elevated: elevated,
        os_platform: format!("Windows ({})", std::env::consts::ARCH),
        user_note: if elevated {
            "当前以管理员权限运行".to_string()
        } else {
            "当前以标准用户权限运行（默认最小权限，安全模式）".to_string()
        },
    }
}

#[cfg(not(windows))]
pub fn get_privilege_status() -> PrivilegeStatus {
    PrivilegeStatus {
        is_elevated: false,
        os_platform: std::env::consts::OS.to_string(),
        user_note: "非 Windows 环境".to_string(),
    }
}
