//! 本机已安装浏览器的探测与「用指定浏览器打开链接」。
//!
//! Windows 把已注册的浏览器登记在 `Clients\StartMenuInternet` 下，每个子键的
//! 默认值是可读名称，`shell\open\command` 的默认值是启动命令行。用户级安装
//! （Chrome / Firefox 的个人安装）只写 HKCU，所以两个根都要扫。

use std::sync::OnceLock;

use windows::{
    Win32::{
        System::Registry::{
            HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_EXPAND_SZ,
            RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
        },
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{HSTRING, PWSTR},
};

const START_MENU_INTERNET: &str = r"SOFTWARE\Clients\StartMenuInternet";

/// 注册表里登记的一款浏览器。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Browser {
    /// 菜单里显示的名称，通常是注册表子键默认值（如 `Google Chrome`）。
    pub name: String,
    /// 启动用的可执行文件路径。
    pub exe: String,
}

/// 枚举本机浏览器；结果只读一次注册表并缓存，按名称排序。
pub fn installed() -> &'static [Browser] {
    static BROWSERS: OnceLock<Vec<Browser>> = OnceLock::new();
    BROWSERS.get_or_init(|| {
        let mut browsers = Vec::new();
        collect(HKEY_CURRENT_USER, &mut browsers);
        collect(HKEY_LOCAL_MACHINE, &mut browsers);
        browsers.sort_by_key(|browser| browser.name.to_lowercase());
        browsers
    })
}

/// 用指定浏览器打开链接；`exe` 取自 [`installed`]，由 ShellExecute 拉起。
pub fn open_url_in(exe: &str, url: &str) {
    let operation = HSTRING::from("open");
    let exe = HSTRING::from(exe);
    let url = HSTRING::from(url);
    unsafe {
        ShellExecuteW(None, &operation, &exe, &url, None, SW_SHOWNORMAL);
    }
}

fn collect(root: HKEY, browsers: &mut Vec<Browser>) {
    let mut key = HKEY::default();
    if unsafe {
        RegOpenKeyExW(
            root,
            &HSTRING::from(START_MENU_INTERNET),
            None,
            KEY_READ,
            &mut key,
        )
    }
    .is_err()
    {
        return;
    }
    let mut index = 0;
    loop {
        let mut buffer = [0u16; 256];
        let mut length = buffer.len() as u32;
        let status = unsafe {
            RegEnumKeyExW(
                key,
                index,
                Some(PWSTR(buffer.as_mut_ptr())),
                &mut length,
                None,
                None,
                None,
                None,
            )
        };
        if status.is_err() {
            break;
        }
        index += 1;
        let id = String::from_utf16_lossy(&buffer[..length as usize]);
        let base = format!(r"{START_MENU_INTERNET}\{id}");
        let name = string_value(root, &base, "")
            .filter(|name| !name.is_empty())
            .or_else(|| string_value(root, &format!(r"{base}\Capabilities"), "ApplicationName"))
            .unwrap_or_else(|| id.clone());
        let Some(command) = string_value(root, &format!(r"{base}\shell\open\command"), "") else {
            continue;
        };
        let Some(exe) = exe_from_command(&command) else {
            continue;
        };
        // 有的浏览器在 HKCU 与 HKLM 各登记一份，按可执行文件路径去重。
        if browsers
            .iter()
            .any(|browser| browser.exe.eq_ignore_ascii_case(&exe))
        {
            continue;
        }
        browsers.push(Browser { name, exe });
    }
    unsafe {
        let _ = RegCloseKey(key);
    }
}

fn string_value(root: HKEY, subkey: &str, value: &str) -> Option<String> {
    let subkey = HSTRING::from(subkey);
    let value = HSTRING::from(value);
    let flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    let mut size = 0u32;
    let status = unsafe { RegGetValueW(root, &subkey, &value, flags, None, None, Some(&mut size)) };
    if status.is_err() || size == 0 {
        return None;
    }
    // 已读取的类型可能是 EXPAND_SZ；未展开的环境变量（如 %ProgramFiles%）按原样返回。
    let mut buffer = vec![0u16; size.div_ceil(2) as usize];
    let status = unsafe {
        RegGetValueW(
            root,
            &subkey,
            &value,
            flags,
            None,
            Some(buffer.as_mut_ptr() as *mut core::ffi::c_void),
            Some(&mut size),
        )
    };
    if status.is_err() {
        return None;
    }
    let length = buffer
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..length]))
}

/// 从 `"...\browser.exe" --flag` 这类命令行里取出可执行文件路径。
fn exe_from_command(command: &str) -> Option<String> {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"') {
        return rest.find('"').map(|end| rest[..end].to_owned());
    }
    // 未加引号的命令行（多为老式 IE 注册项）截到 `.exe` 结尾，避免把参数算进路径。
    let lower = command.to_ascii_lowercase();
    lower
        .find(".exe")
        .map(|end| command[..end + ".exe".len()].to_owned())
}

#[cfg(test)]
mod tests {
    use super::exe_from_command;

    #[test]
    fn strips_quotes_and_arguments() {
        assert_eq!(
            exe_from_command(r#""C:\Program Files\Google\Chrome\Application\chrome.exe""#)
                .as_deref(),
            Some(r"C:\Program Files\Google\Chrome\Application\chrome.exe")
        );
        assert_eq!(
            exe_from_command(r#""C:\Firefox\firefox.exe" --new-window"#).as_deref(),
            Some(r"C:\Firefox\firefox.exe")
        );
    }

    #[test]
    fn cuts_bare_command_at_exe_suffix() {
        assert_eq!(
            exe_from_command(r"C:\Program Files\Internet Explorer\iexplore.exe").as_deref(),
            Some(r"C:\Program Files\Internet Explorer\iexplore.exe")
        );
        assert_eq!(exe_from_command(""), None);
    }
}
