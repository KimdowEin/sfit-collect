use std::ffi::{CStr, c_int};

use crate::ffi::{ctp_get_data_collect_api_version, ctp_get_system_info};

bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct SystemInfoError: c_int {
        /// 终端类型未采集到
        const TERMINAL_TYPE = 1 << 0;
        /// 信息采集时间获取异常
        const COLLECT_TIME = 1 << 1;
        /// IP 获取失败
        const IP = 1 << 2;
        /// MAC 获取失败
        const MAC = 1 << 3;
        /// 设备名获取失败
        const DEVICE_NAME = 1 << 4;
        /// 操作系统版本获取失败
        const OS_VERSION = 1 << 5;
        /// 硬盘序列号获取失败
        const DISK_SERIAL = 1 << 6;
        /// CPU 序列号获取失败
        const CPU_SERIAL = 1 << 7;
        /// BIOS 获取失败
        const BIOS = 1 << 8;
        /// 系统盘分区信息获取失败 (仅 Windows)
        #[cfg(windows)]
        const SYSTEM_DISK_PARTITION = 1 << 9;
    }
}

pub const SYSTEM_INFO_MIN_LEN: usize = 270;

/// 获取 AES + RSA 加密后的终端信息
///
/// 返回 `(buf, error)`：
/// - `buf` 为底层 SDK 写入的原始字节，长度由 SDK 通过 `nLen` 出参回写
/// - `error` 为按位表示的采集失败子项，`is_empty()` 时表示全部成功
pub fn get_system_info() -> (Vec<u8>, SystemInfoError) {
    let mut buf = vec![0u8; SYSTEM_INFO_MIN_LEN];
    let mut len: c_int = buf.len() as c_int;
    let ret = unsafe { ctp_get_system_info(buf.as_mut_ptr() as *mut std::ffi::c_char, &mut len) };

    buf.truncate(len as usize);

    let error = SystemInfoError::from_bits_retain(ret);

    (buf, error)
}

/// 获取 API 版本号
pub fn get_version() -> String {
    let version = unsafe { CStr::from_ptr(ctp_get_data_collect_api_version()) };
    version.to_string_lossy().to_string()
}

mod ffi {
    use std::ffi::{c_char, c_int};

    unsafe extern "C" {
        pub fn ctp_get_system_info(sys_info: *mut c_char, len: *mut c_int) -> c_int;

        pub fn ctp_get_data_collect_api_version() -> *const c_char;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        let v = get_version();
        eprintln!("version = {v}");
        assert!(!v.is_empty());
    }

    #[test]
    fn collect_system_info() {
        let (info, error) = get_system_info();
        eprintln!("error = {error:?}, info_len = {}", info.len());
        assert!(!info.is_empty());
    }
}
