use encoding_rs::{Encoding, GBK, UTF_8, WINDOWS_1252};

#[cfg(windows)]
fn active_oem_codepage() -> u32 {
    unsafe {
        let console_cp = windows_sys::Win32::System::Console::GetConsoleOutputCP();
        if console_cp != 0 {
            console_cp
        } else {
            windows_sys::Win32::Globalization::GetOEMCP()
        }
    }
}

#[cfg(not(windows))]
fn active_oem_codepage() -> u32 {
    65001
}

/// 将 Windows 控制台命令行字节流智能解码为 UTF-8（解决中文 Windows CP936/GBK 乱码）
pub fn decode_windows_output(bytes: &[u8], prefer_utf8: bool) -> String {
    if bytes.is_empty() {
        return String::new();
    }

    // 优先检查是否为合法 UTF-8
    if prefer_utf8 || std::str::from_utf8(bytes).is_ok() {
        if let Ok(s) = std::str::from_utf8(bytes) {
            return s.to_string();
        }
    }

    let cp = active_oem_codepage();
    let enc: &'static Encoding = match cp {
        65001 => UTF_8,
        936 | 54936 => GBK,
        950 => encoding_rs::BIG5,
        932 => encoding_rs::SHIFT_JIS,
        949 => encoding_rs::EUC_KR,
        437 | 850 | 1252 => WINDOWS_1252,
        _ => GBK,
    };

    let (cow, _, _) = enc.decode(bytes);
    cow.into_owned()
}
